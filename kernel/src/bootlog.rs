use crate::console;

pub fn banner() {
    console::set_color(0x007DD3FC, 0x000B0F14);
    console::print_line("   ____  _           _     _ _               ___  ____  ");
    console::print_line("  / __ \\| |__  ___  (_) __| (_) __ _ _ __   / _ \\/ ___| ");
    console::print_line(" | |  | | '_ \\/ __| | |/ _` | |/ _` | '_ \\ | | | \\___ \\ ");
    console::print_line(" | |__| | |_) \\__ \\ | | (_| | | (_| | | | || |_| |___) |");
    console::print_line("  \\____/|_.__/|___/ |_|\\__,_|_|\\__,_|_| |_| \\___/|____/ ");
    console::set_color(0x0094A3B8, 0x000B0F14);
    console::print_line("  Obsidian OS  |  Milestone 2 (early)  |  x86_64  |  Rust + C");
    console::print_line("");
}

pub fn section(title: &str) {
    console::set_color(0xFFA78BFA, 0x000B0F14);
    console::print("== ");
    console::print(title);
    console::print_line(" ==");
    console::set_color(0x00E6EDF3, 0x000B0F14);
}

/// Print a boot checklist item. Runs `detail()` for the detail message.
pub fn check<F: FnOnce()>(name: &str, ok: bool, detail: F) {
    // Visible delay so the checklist scrolls (useful for debug capture/video).
    busy_delay(2_500_000);

    console::set_color(0x0094A3B8, 0x000B0F14);
    console::print("[");
    if ok {
        console::set_color(0xFF34D399, 0x000B0F14);
        console::print("  OK  ");
    } else {
        console::set_color(0xFFF87171, 0x000B0F14);
        console::print(" FAIL ");
    }
    console::set_color(0x0094A3B8, 0x000B0F14);
    console::print("] ");
    console::set_color(0x00E6EDF3, 0x000B0F14);
    console::print(name);
    console::set_color(0x0094A3B8, 0x000B0F14);
    console::print(" - ");
    detail();
    console::print_line("");
    console::set_color(0x00E6EDF3, 0x000B0F14);
}

fn busy_delay(iterations: u32) {
    let mut i = 0u32;
    while i < iterations {
        unsafe {
            core::arch::asm!("nop", options(nomem, nostack, preserves_flags));
        }
        i = i.wrapping_add(1);
    }
}
