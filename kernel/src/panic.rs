use core::panic::PanicInfo;

use crate::console;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    console::set_color(0xFFFF6B6B, 0x000B0F14);
    console::print_line("");
    console::print_line("KERNEL PANIC");
    // Avoid formatting machinery that may bloat; print location if available.
    if let Some(loc) = info.location() {
        console::print("  at: ");
        console::print(loc.file());
        console::print(":");
        // line/col are u32; print via simple decimal
        print_u32(loc.line());
        console::print(":");
        print_u32(loc.column());
        console::print_line("");
    }
    console::print_line("System halted.");
    loop {
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags)); }
    }
}

fn print_u32(mut v: u32) {
    let mut buf = [0u8; 10];
    let mut i = 10;
    if v == 0 {
        console::putc(b'0');
        return;
    }
    while v > 0 && i > 0 {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    for b in &buf[i..10] {
        console::putc(*b);
    }
}
