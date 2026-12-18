#![no_std]
#![no_main]

// Obsidian userland shell (M3 scaffold).
// This will be built as a freestanding ELF once the userland toolchain + loader are wired.
// For now it documents the intended syscall-based structure.

use libobsidian::{sys, SYS_WRITE};

fn write_str(s: &str) {
    let _ = sys::write(1, s.as_bytes());
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    write_str("obsidian-sh (userland scaffold)\n");
    write_str("Type 'help' (kernel bootstrap shell currently active).\n");
    loop {
        // TODO: read input via syscall, parse, exec commands from /bin
        let _ = sys::yield_cpu();
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop { core::hint::spin_loop(); }
}
