//! M4 framebuffer window manager / desktop environment.
//!
//! This is a kernel-resident compositor bootstrap: one linear framebuffer,
//! software-drawn panels/windows/cursor, mouse + raw-keyboard input. It is a
//! real UI on the Multiboot2 framebuffer, not a GPU-accelerated compositor.

use crate::arch::x86_64::halt;
use crate::console;
use crate::drivers::{keyboard, mouse, net, pci, serial};
use crate::framebuffer::{self, Color};
use crate::interrupts::idt;

const FONT_8X16: [[u8; 16]; 95] = include!("../../kernel/src/font8x16.inc");

const CHAR_W: i32 = 8;
const CHAR_H: i32 = 16;
const PANEL_H: i32 = 36;
const DOCK_X: i32 = 12;
const DOCK_Y: i32 = PANEL_H + 16;
const DOCK_BTN: i32 = 56;
const DOCK_GAP: i32 = 12;
const TITLE_H: i32 = 28;
const CLOSE_BTN: i32 = 18;

#[derive(Clone, Copy)]
struct Theme {
    name: &'static str,
    bg: Color,
    panel: Color,
    window: Color,
    border: Color,
    accent: Color,
    text: Color,
    muted: Color,
    good: Color,
}

const THEMES: &[Theme] = &[
    Theme {
        name: "Obsidian Dark",
        bg: Color(0x000B0F14),
        panel: Color(0x00131A22),
        window: Color(0x001A2430),
        border: Color(0x0034485C),
        accent: Color(0x007DD3FC),
        text: Color(0x00E6EDF3),
        muted: Color(0x0094A3B8),
        good: Color(0xFF34D399),
    },
    Theme {
        name: "Obsidian Light",
        bg: Color(0x00E8EEF5),
        panel: Color(0x00D3DEEA),
        window: Color(0x00F7FAFD),
        border: Color(0x0090A4B8),
        accent: Color(0x001D4ED8),
        text: Color(0x00121B26),
        muted: Color(0x004A5D72),
        good: Color(0x0008965A),
    },
];

static mut THEME_INDEX: usize = 0;

#[derive(Clone, Copy)]
struct Window {
    title: &'static str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: u8,
    body: &'static [&'static str],
    open: bool,
    focused: bool,
}

const fn window(
    title: &'static str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    kind: u8,
    body: &'static [&'static str],
    open: bool,
    focused: bool,
) -> Window {
    Window { title, x, y, w, h, kind, body, open, focused }
}

const WELCOME_BODY: &[&str] = &[
    "ObsidianOS Desktop 0.4",
    "",
    "Mouse: move + drag title bars",
    "Dock:  W Welcome  S System  P Ports",
    "F2/F3: open windows   F4: theme",
    "Esc/F1: return to shell",
];

const PORTS_BODY: &[&str] = &[
    "zlib 1.3.1      upstream core [OK]",
    "fastfetch 2.0.0 native frontend",
    "openssl 3.3.1   bootstrap probe",
    "curl 8.9.1      bootstrap probe",
    "git 2.46.0      git-lite",
    "",
    "Only zlib is real upstream code.",
    "Network clone/TLS: not yet.",
];

static mut WINDOWS: [Window; 3] = [
    window("Welcome", 150, 90, 460, 250, 0, WELCOME_BODY, true, true),
    window("System", 300, 180, 440, 260, 1, &[], true, false),
    window("Ports", 210, 130, 470, 250, 2, PORTS_BODY, false, false),
];

/// Enter the desktop. Returns when Esc/F1 is pressed.
pub fn run() {
    if framebuffer::info().is_none() {
        console::print_line("desktop: no linear framebuffer available");
        return;
    }

    let mut dirty = true;
    let mut last_second = idt::ticks() / 100;
    let mut prev_left = false;
    let mut dragging: Option<usize> = None;
    let mut drag_dx = 0i32;
    let mut drag_dy = 0i32;

    loop {
        let mut exit = false;
        while let Some(sc) = keyboard::pop_raw_scancode() {
            match sc {
                0x01 | 0x3B => exit = true, // Esc / F1
                0x3C => unsafe { open_window(1) }, // F2
                0x3D => unsafe { open_window(2) }, // F3
                0x3E => unsafe { THEME_INDEX = (THEME_INDEX + 1) % THEMES.len() }, // F4
                _ => {}
            }
            dirty = true;
        }
        // Serial input is the scripted-test path; PS/2 Esc/F1 is the normal path.
        while let Some(b) = serial::try_read_byte() {
            if b == 0x1B || b == b'q' || b == b'Q' { exit = true; }
        }
        if exit {
            console::clear();
            return;
        }

        let ms = mouse::state();
        let left = ms.buttons & 1 != 0;
        let just_pressed = left && !prev_left;
        let just_released = !left && prev_left;

        if just_pressed {
            if let Some(i) = hit_dock(ms.x, ms.y) {
                unsafe { toggle_dock(i) };
                dirty = true;
            } else if let Some(i) = hit_close(ms.x, ms.y) {
                unsafe { WINDOWS[i].open = false };
                dirty = true;
            } else if let Some(i) = hit_title(ms.x, ms.y) {
                unsafe { focus_window(i) };
                drag_dx = ms.x - unsafe { WINDOWS[i].x };
                drag_dy = ms.y - unsafe { WINDOWS[i].y };
                dragging = Some(i);
                dirty = true;
            } else if let Some(i) = hit_window(ms.x, ms.y) {
                unsafe { focus_window(i) };
                dirty = true;
            }
        }

        if just_released {
            dragging = None;
        }

        if let Some(i) = dragging {
            if ms.moved {
                let nx = ms.x - drag_dx;
                let ny = ms.y - drag_dy;
                unsafe {
                    WINDOWS[i].x = nx.clamp(PANEL_H, 800);
                    WINDOWS[i].y = ny.clamp(PANEL_H + 4, 520);
                }
                dirty = true;
            }
        }

        prev_left = left;
        if mouse::take_moved() { dirty = true; }

        let second = idt::ticks() / 100;
        if second != last_second {
            last_second = second;
            dirty = true;
        }

        if dirty {
            render();
            dirty = false;
        } else {
            halt();
        }
    }
}

unsafe fn focus_window(index: usize) {
    let windows_ptr = core::ptr::addr_of_mut!(WINDOWS);
    for w in (*windows_ptr).iter_mut() { w.focused = false; }
    (*windows_ptr)[index].focused = true;
}

unsafe fn open_window(index: usize) {
    WINDOWS[index].open = true;
    focus_window(index);
}

unsafe fn toggle_dock(index: usize) {
    if WINDOWS[index].open && WINDOWS[index].focused {
        WINDOWS[index].open = false;
    } else {
        open_window(index);
    }
}

fn hit_dock(x: i32, y: i32) -> Option<usize> {
    for i in 0..3 {
        let by = DOCK_Y + (i as i32) * (DOCK_BTN + DOCK_GAP);
        if x >= DOCK_X && x < DOCK_X + DOCK_BTN && y >= by && y < by + DOCK_BTN {
            return Some(i);
        }
    }
    None
}

fn hit_close(x: i32, y: i32) -> Option<usize> {
    let windows = unsafe { WINDOWS };
    for i in (0..windows.len()).rev() {
        let w = windows[i];
        if !w.open { continue; }
        let cx = w.x + w.w - CLOSE_BTN - 6;
        if x >= cx && x < cx + CLOSE_BTN && y >= w.y + 5 && y < w.y + 5 + CLOSE_BTN {
            return Some(i);
        }
    }
    // Also check focus-last order for overlapping windows.
    if let Some(i) = windows.iter().position(|w| w.open && w.focused) {
        let w = windows[i];
        let cx = w.x + w.w - CLOSE_BTN - 6;
        if x >= cx && x < cx + CLOSE_BTN && y >= w.y + 5 && y < w.y + 5 + CLOSE_BTN {
            return Some(i);
        }
    }
    None
}

fn hit_title(x: i32, y: i32) -> Option<usize> {
    let windows = unsafe { WINDOWS };
    let mut result = None;
    for i in 0..windows.len() {
        let w = windows[i];
        if !w.open { continue; }
        if x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + TITLE_H {
            result = Some(i);
        }
    }
    if let Some(i) = windows.iter().position(|w| w.open && w.focused) {
        let w = windows[i];
        if x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + TITLE_H {
            result = Some(i);
        }
    }
    result
}

fn hit_window(x: i32, y: i32) -> Option<usize> {
    let windows = unsafe { WINDOWS };
    let mut result = None;
    for i in 0..windows.len() {
        let w = windows[i];
        if w.open && x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + w.h {
            result = Some(i);
        }
    }
    if let Some(i) = windows.iter().position(|w| w.open && w.focused) {
        let w = windows[i];
        if x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + w.h {
            result = Some(i);
        }
    }
    result
}

fn render() {
    let Some(fb) = framebuffer::info() else { return };
    let theme = THEMES[unsafe { THEME_INDEX }];
    let (w, h) = (fb.width as i32, fb.height as i32);
    let windows = unsafe { WINDOWS };
    let ms = mouse::state();

    draw_wallpaper(w, h, theme);
    draw_panel(w, theme);
    draw_dock(theme, &windows);

    for pass in 0..2 {
        for i in 0..windows.len() {
            let win = windows[i];
            if !win.open || win.focused != (pass == 1) { continue; }
            draw_window(win, theme, pass == 1);
        }
    }

    draw_cursor(ms.x, ms.y, theme);
}

fn draw_wallpaper(w: i32, h: i32, theme: Theme) {
    framebuffer::clear(theme.bg);
    let mut y = PANEL_H;
    while y < h {
        let shade = ((y - PANEL_H) * 6 / h.max(1)).clamp(0, 6) as u32;
        let band = Color(theme.bg.0 + shade * 0x0001_0101);
        framebuffer::fill_rect(0, y as u32, w as u32, 1, band);
        y += 1;
    }
    let mut x = 96;
    while x < w {
        framebuffer::fill_rect(x as u32, PANEL_H as u32, 1, (h - PANEL_H) as u32, theme.panel);
        x += 96;
    }
    let mut gy = PANEL_H + 64;
    while gy < h {
        framebuffer::fill_rect(96, gy as u32, (w - 96) as u32, 1, theme.panel);
        gy += 64;
    }
}

fn draw_panel(w: i32, theme: Theme) {
    framebuffer::fill_rect(0, 0, w as u32, PANEL_H as u32, theme.panel);
    framebuffer::fill_rect(0, (PANEL_H - 2) as u32, w as u32, 2, theme.accent);
    draw_text(12, 10, "ObsidianOS", theme.text);
    draw_text(108, 10, "Desktop 0.4", theme.muted);

    let mut buf = [0u8; 48];
    let clock = prefix_num("ticks ", idt::ticks(), &mut buf);
    let clock_x = (w - (clock.len() as i32 * CHAR_W) - 16).max(200);
    draw_text(clock_x, 10, clock, theme.good);

    let mut hint = [0u8; 64];
    let theme_line = prefix_str("theme: ", theme.name, &mut hint);
    draw_text(250, 10, theme_line, theme.muted);
}

fn draw_dock(theme: Theme, windows: &[Window; 3]) {
    let labels = ["W", "S", "P"];
    for i in 0..3 {
        let by = DOCK_Y + (i as i32) * (DOCK_BTN + DOCK_GAP);
        let win = windows[i];
        framebuffer::fill_rect(DOCK_X as u32, by as u32, DOCK_BTN as u32, DOCK_BTN as u32, theme.window);
        framebuffer::draw_rect(DOCK_X as u32, by as u32, DOCK_BTN as u32, DOCK_BTN as u32,
            if win.focused && win.open { theme.accent } else { theme.border });
        let tx = DOCK_X + (DOCK_BTN - (labels[i].len() as i32 * CHAR_W)) / 2;
        let ty = by + (DOCK_BTN - CHAR_H) / 2;
        draw_text(tx, ty, labels[i], if win.open { theme.good } else { theme.muted });
    }
}

fn draw_window(win: Window, theme: Theme, focused: bool) {
    let border = if focused { theme.accent } else { theme.border };
    framebuffer::fill_rect(win.x as u32, win.y as u32, win.w as u32, win.h as u32, theme.window);
    framebuffer::draw_rect(win.x as u32, win.y as u32, win.w as u32, win.h as u32, border);
    framebuffer::fill_rect((win.x + 1) as u32, (win.y + TITLE_H - 2) as u32,
        (win.w - 2) as u32, 2, border);

    draw_text(win.x + 10, win.y + 6, win.title, if focused { theme.good } else { theme.muted });

    let cx = win.x + win.w - CLOSE_BTN - 6;
    framebuffer::fill_rect(cx as u32, (win.y + 5) as u32, CLOSE_BTN as u32, CLOSE_BTN as u32, theme.panel);
    framebuffer::draw_rect(cx as u32, (win.y + 5) as u32, CLOSE_BTN as u32, CLOSE_BTN as u32, border);
    draw_text(cx + 4, win.y + 7, "X", theme.muted);

    if win.kind == 1 {
        draw_system_body(win, theme);
        return;
    }
    for (row, line) in win.body.iter().enumerate() {
        draw_text(win.x + 14, win.y + TITLE_H + 12 + (row as i32) * 20, line,
            if row == 0 { theme.accent } else { theme.text });
    }
}

fn draw_system_body(win: Window, theme: Theme) {
    let mut count_buf = [0u8; 64];
    let mut eth_buf = [0u8; 96];
    let mut wifi_buf = [0u8; 96];
    let lines: [&str; 8] = [
        "System monitor",
        "Kernel: ObsidianOS 0.4-m4 x86_64",
        "Runtime: ring0 kernel + ring3 ELF",
        prefix_num("PCI devices: ", pci::count() as u64, &mut count_buf),
        device_line("Ethernet: ", net::ethernet(), &mut eth_buf),
        device_line("Wi-Fi:    ", net::wireless(), &mut wifi_buf),
        "Network: discovery only, no TCP/IP",
        "Esc/F1: back to shell",
    ];
    for (row, line) in lines.iter().enumerate() {
        draw_text(win.x + 14, win.y + TITLE_H + 12 + (row as i32) * 24, line,
            if row == 0 { theme.accent } else { theme.text });
    }
}

fn draw_cursor(x: i32, y: i32, theme: Theme) {
    framebuffer::fill_rect((x - 9) as u32, y as u32, 19, 2, theme.accent);
    framebuffer::fill_rect(x as u32, (y - 9) as u32, 2, 19, theme.accent);
    framebuffer::fill_rect((x - 2) as u32, (y - 2) as u32, 5, 5, theme.text);
}

fn draw_text(x: i32, y: i32, s: &str, color: Color) {
    for (i, ch) in s.bytes().enumerate() {
        draw_char(x + (i as i32) * CHAR_W, y, ch, color);
    }
}

fn draw_char(x: i32, y: i32, ch: u8, color: Color) {
    let idx = if ch < 0x20 || ch > 0x7E { 0 } else { (ch - 0x20) as usize };
    let glyph = FONT_8X16[idx];
    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..8u32 {
            if bits & (0x80 >> col) != 0 {
                unsafe { framebuffer::put_pixel((x + col as i32) as u32, (y + row as i32) as u32, color) };
            }
        }
    }
}

fn prefix_str<'a>(prefix: &str, value: &str, buf: &'a mut [u8]) -> &'a str {
    let mut n = prefix.len().min(buf.len());
    buf[..n].copy_from_slice(&prefix.as_bytes()[..n]);
    if n < buf.len() {
        let take = value.len().min(buf.len() - n);
        buf[n..n + take].copy_from_slice(&value.as_bytes()[..take]);
        n += take;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn prefix_num<'a>(prefix: &str, value: u64, buf: &'a mut [u8]) -> &'a str {
    let mut n = prefix.len().min(buf.len());
    buf[..n].copy_from_slice(&prefix.as_bytes()[..n]);
    let mut digits = [0u8; 20];
    let mut dlen = 0usize;
    let mut v = value;
    if v == 0 {
        digits[0] = b'0';
        dlen = 1;
    } else {
        while v > 0 && dlen < digits.len() {
            digits[dlen] = b'0' + (v % 10) as u8;
            dlen += 1;
            v /= 10;
        }
    }
    for i in 0..dlen {
        if n >= buf.len() { break; }
        buf[n] = digits[dlen - 1 - i];
        n += 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn device_line<'a>(prefix: &str, device: Option<pci::PciDevice>, buf: &'a mut [u8]) -> &'a str {
    let mut n = prefix.len().min(buf.len());
    buf[..n].copy_from_slice(&prefix.as_bytes()[..n]);
    let text: &[u8] = match device {
        None => b"none",
        Some(d) => {
            // bus:slot.func 0xVVVV:0xDDDD
            let mut tmp = [0u8; 32];
            let mut t = 0usize;
            push_dec(&mut tmp, &mut t, d.bus as u64);
            tmp[t] = b':'; t += 1;
            push_dec(&mut tmp, &mut t, d.slot as u64);
            tmp[t] = b'.'; t += 1;
            push_dec(&mut tmp, &mut t, d.func as u64);
            tmp[t] = b' '; t += 1;
            tmp[t] = b'0'; t += 1; tmp[t] = b'x'; t += 1;
            push_hex16(&mut tmp, &mut t, d.vendor_id);
            tmp[t] = b':'; t += 1;
            tmp[t] = b'0'; t += 1; tmp[t] = b'x'; t += 1;
            push_hex16(&mut tmp, &mut t, d.device_id);
            // Copy into the caller buffer and return its slice.
            let take = t.min(buf.len().saturating_sub(n));
            buf[n..n + take].copy_from_slice(&tmp[..take]);
            n += take;
            return core::str::from_utf8(&buf[..n]).unwrap_or("");
        }
    };
    let take = text.len().min(buf.len().saturating_sub(n));
    buf[n..n + take].copy_from_slice(&text[..take]);
    n += take;
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn push_dec(buf: &mut [u8], n: &mut usize, mut v: u64) {
    let mut digits = [0u8; 20];
    let mut dlen = 0usize;
    if v == 0 { digits[0] = b'0'; dlen = 1; }
    while v > 0 && dlen < digits.len() {
        digits[dlen] = b'0' + (v % 10) as u8;
        dlen += 1;
        v /= 10;
    }
    for i in 0..dlen {
        if *n >= buf.len() { break; }
        buf[*n] = digits[dlen - 1 - i];
        *n += 1;
    }
}

fn push_hex16(buf: &mut [u8], n: &mut usize, v: u16) {
    let hex = b"0123456789ABCDEF";
    for shift in [12i32, 8, 4, 0] {
        if *n >= buf.len() { break; }
        buf[*n] = hex[((v >> shift) & 0xF) as usize];
        *n += 1;
    }
}
