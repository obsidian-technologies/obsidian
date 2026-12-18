use core::ptr;

use crate::framebuffer::{self, Color};
use crate::drivers::serial;

/// Minimal 8x16 bitmap font for ASCII 0x20..0x7E.
static FONT_8X16: [[u8; 16]; 95] = include!("font8x16.inc");

struct ConsoleState {
    x: u32,
    y: u32,
    cols: u32,
    rows: u32,
    fg: u32,
    bg: u32,
    ready: bool,
    use_vga: bool,
    serial: bool,
}

static mut CONSOLE: ConsoleState = ConsoleState {
    x: 0, y: 0, cols: 0, rows: 0,
    fg: 0x00E6EDF3, bg: 0x000B0F14,
    ready: false, use_vga: false, serial: false,
};

const CHAR_W: u32 = 8;
const CHAR_H: u32 = 16;
const PADDING_X: u32 = 16;
const PADDING_Y: u32 = 16;

pub fn init() {
    unsafe {
        framebuffer::init();
        CONSOLE.serial = serial::init();
        if let Some(fb) = framebuffer::info() {
            CONSOLE.cols = (fb.width.saturating_sub(PADDING_X * 2)) / CHAR_W;
            CONSOLE.rows = (fb.height.saturating_sub(PADDING_Y * 2)) / CHAR_H;
            CONSOLE.ready = true;
            CONSOLE.use_vga = false;
            CONSOLE.x = 0;
            CONSOLE.y = 0;
        } else {
            // Fallback to VGA text mode 80x25
            CONSOLE.cols = 80;
            CONSOLE.rows = 25;
            CONSOLE.ready = true;
            CONSOLE.use_vga = true;
            CONSOLE.x = 0;
            CONSOLE.y = 0;
        }
    }
}

pub fn serial_enabled() -> bool { unsafe { CONSOLE.serial } }
pub fn dimensions() -> (u32, u32) { unsafe { (CONSOLE.cols, CONSOLE.rows) } }

pub fn clear() {
    unsafe {
        if !CONSOLE.ready { init(); }
        if CONSOLE.use_vga { clear_vga(); } else { framebuffer::clear(Color(CONSOLE.bg)); }
        CONSOLE.x = 0;
        CONSOLE.y = 0;
    }
}

pub fn set_color(fg: u32, bg: u32) {
    unsafe { CONSOLE.fg = fg; CONSOLE.bg = bg; }
}

pub fn print(s: &str) {
    for b in s.bytes() { putc(b); }
}

pub fn print_line(s: &str) {
    print(s);
    putc(b'\n');
}

pub fn putc(c: u8) {
    unsafe {
        if !CONSOLE.ready { init(); }
        // Mirror to serial for debug capture (qemu -serial stdio)
        if CONSOLE.serial {
            match c {
                8 => { serial::write_byte(8); serial::write_byte(b' '); serial::write_byte(8); }
                b'\n' => { serial::write_byte(b'\r'); serial::write_byte(b'\n'); }
                _ => serial::write_byte(c),
            }
        }
        match c {
            b'\n' => newline(),
            b'\r' => { CONSOLE.x = 0; }
            0x08 => backspace(),
            b'\t' => { for _ in 0..4 { draw_char(b' '); advance(); } }
            0x20..=0x7E => { draw_char(c); advance(); }
            _ => { draw_char(b'?'); advance(); }
        }
    }
}

unsafe fn advance() {
    CONSOLE.x += 1;
    if CONSOLE.x >= CONSOLE.cols { newline(); }
}

unsafe fn backspace() {
    if CONSOLE.x > 0 {
        CONSOLE.x -= 1;
        draw_char(b' ');
    }
}

unsafe fn newline() {
    CONSOLE.x = 0;
    CONSOLE.y += 1;
    if CONSOLE.y >= CONSOLE.rows {
        scroll();
        if CONSOLE.rows > 0 { CONSOLE.y = CONSOLE.rows - 1; }
    }
}

unsafe fn scroll() {
    if CONSOLE.use_vga { scroll_vga(); return; }
    let Some(fb) = framebuffer::info() else { return };
    let line_bytes = (CHAR_H as usize) * (fb.pitch as usize);
    let total_bytes = (fb.height as usize) * (fb.pitch as usize);
    let base = fb.addr as *mut u8;
    if line_bytes < total_bytes {
        ptr::copy(base.add(line_bytes), base, total_bytes - line_bytes);
        let start_row_px = PADDING_Y + (CONSOLE.rows.saturating_sub(1)) * CHAR_H;
        let end_row_px = if fb.height > PADDING_Y { fb.height - PADDING_Y } else { fb.height };
        for y in start_row_px..end_row_px {
            for x in 0..fb.width { framebuffer::put_pixel(x, y, Color(CONSOLE.bg)); }
        }
    }
}

unsafe fn draw_char(c: u8) {
    if CONSOLE.use_vga { draw_vga_char(c); return; }
    if framebuffer::info().is_none() { return; }
    let idx = (c - 0x20) as usize;
    let glyph = &FONT_8X16[idx];
    let px = PADDING_X + CONSOLE.x * CHAR_W;
    let py = PADDING_Y + CONSOLE.y * CHAR_H;

    for (row, bits) in glyph.iter().enumerate() {
        for col in 0..8u32 {
            let on = (bits & (0x80 >> col)) != 0;
            let color = if on { CONSOLE.fg } else { CONSOLE.bg };
            framebuffer::put_pixel(px + col, py + row as u32, Color(color));
        }
    }
}

unsafe fn clear_vga() {
    let vga = 0xB8000 as *mut u16;
    let attr: u16 = 0x0F00;
    for i in 0..(80 * 25) { ptr::write_volatile(vga.add(i), attr | b' ' as u16); }
}
unsafe fn draw_vga_char(c: u8) {
    let vga = 0xB8000 as *mut u16;
    let pos = (CONSOLE.y * 80 + CONSOLE.x) as usize;
    if pos < 80 * 25 { ptr::write_volatile(vga.add(pos), 0x0F00 | c as u16); }
}
unsafe fn scroll_vga() {
    let vga = 0xB8000 as *mut u16;
    for i in 0..(80 * 24) { let val = ptr::read_volatile(vga.add(i + 80)); ptr::write_volatile(vga.add(i), val); }
    for i in (80 * 24)..(80 * 25) { ptr::write_volatile(vga.add(i), 0x0F00 | b' ' as u16); }
}

/// C ABI export used by kernel C helpers.
#[no_mangle]
pub extern "C" fn obsidian_console_putc(c: i8) {
    putc(c as u8);
}

