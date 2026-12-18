use core::ptr;

use crate::multiboot2::{self, FramebufferInfo};

#[derive(Clone, Copy)]
pub struct Color(pub u32);

pub const COLOR_BG: Color = Color(0x000B0F14);
pub const COLOR_PANEL: Color = Color(0x00131A22);
pub const COLOR_ACCENT: Color = Color(0x007DD3FC);
pub const COLOR_ACCENT2: Color = Color(0xFFA78BFA);
pub const COLOR_TEXT: Color = Color(0x00E6EDF3);
pub const COLOR_MUTED: Color = Color(0x0094A3B8);
pub const COLOR_GREEN: Color = Color(0xFF34D399);

static mut FB: Option<FramebufferInfo> = None;

pub fn init() {
    unsafe {
        FB = multiboot2::framebuffer();
    }
}

pub fn info() -> Option<FramebufferInfo> {
    unsafe { FB }
}

#[inline]
pub unsafe fn put_pixel(x: u32, y: u32, color: Color) {
    let Some(fb) = FB else { return };
    if x >= fb.width || y >= fb.height || fb.bpp != 32 {
        return;
    }
    let offset = (y as usize) * (fb.pitch as usize) + (x as usize) * 4;
    let ptr = (fb.addr as usize + offset) as *mut u32;
    // Framebuffer type 1 = RGB, type 2 = palette; assume direct color.
    // For common GRUB linear FB this is BGRA/XRGB in memory; writing 0x00RRGGBB works on QEMU/most GOP.
    ptr::write_volatile(ptr, color.0);
}

pub fn fill_rect(x: u32, y: u32, w: u32, h: u32, color: Color) {
    let Some(fb) = (unsafe { FB }) else { return };
    let max_w = if x >= fb.width { 0 } else { core::cmp::min(w, fb.width - x) };
    let max_h = if y >= fb.height { 0 } else { core::cmp::min(h, fb.height - y) };
    for yy in 0..max_h {
        for xx in 0..max_w {
            unsafe { put_pixel(x + xx, y + yy, color) };
        }
    }
}

pub fn clear(color: Color) {
    let Some(fb) = (unsafe { FB }) else { return };
    // Fast-ish row fill
    for y in 0..fb.height {
        for x in 0..fb.width {
            unsafe { put_pixel(x, y, color) };
        }
    }
}

pub fn draw_rect(x: u32, y: u32, w: u32, h: u32, color: Color) {
    if w == 0 || h == 0 { return; }
    fill_rect(x, y, w, 1, color);
    fill_rect(x, y + h - 1, w, 1, color);
    fill_rect(x, y, 1, h, color);
    fill_rect(x + w - 1, y, 1, h, color);
}

pub fn draw_boot_banner() {
    let Some(fb) = (unsafe { FB }) else { return };
    // Simple decorative panel/banner to prove drawing works.
    let panel_w = core::cmp::min(fb.width.saturating_sub(80), 760);
    let panel_h = 120;
    let x = 40;
    let y = fb.height.saturating_sub(panel_h + 40);
    fill_rect(x, y, panel_w, panel_h, COLOR_PANEL);
    draw_rect(x, y, panel_w, panel_h, COLOR_ACCENT);
    fill_rect(x + 16, y + 20, 220, 10, COLOR_ACCENT);
    fill_rect(x + 16, y + 40, 320, 10, COLOR_ACCENT2);
    fill_rect(x + 16, y + 60, 180, 10, COLOR_GREEN);
    // Corner accents
    fill_rect(x + panel_w - 36, y + 12, 20, 2, COLOR_ACCENT);
    fill_rect(x + panel_w - 18, y + 12, 2, 20, COLOR_ACCENT);
    fill_rect(x + 12, y + panel_h - 14, 20, 2, COLOR_ACCENT2);
    fill_rect(x + 12, y + panel_h - 32, 2, 20, COLOR_ACCENT2);
}
