#![no_std]
#![no_main]
use libobsidian::sys;
#[no_mangle] pub extern "C" fn _start() -> ! { let _ = sys::mkdir(b"/tmp/userland"); let _ = sys::exit(0); loop { core::hint::spin_loop(); } }
#[panic_handler] fn panic(_: &core::panic::PanicInfo) -> ! { loop { core::hint::spin_loop(); } }
