#![no_std]
#![no_main]

use libobsidian::sys;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let _ = sys::write(1, b"koblem (userland scaffold)\n");
    let _ = sys::write(1, b"Use kernel bootstrap: koblem help\n");
    let _ = sys::exit(0);
    loop { core::hint::spin_loop(); }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! { loop { core::hint::spin_loop(); } }
