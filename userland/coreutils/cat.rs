#![no_std]
#![no_main]
use libobsidian::sys;
#[no_mangle] pub extern "C" fn _start() -> ! { let _ = sys::write(1, b"(cat userland scaffold)\n"); let _ = sys::exit(0); loop { core::hint::spin_loop(); } }
#[panic_handler] fn panic(_: &core::panic::PanicInfo) -> ! { loop { core::hint::spin_loop(); } }
