#![no_std]
#![no_main]

use libobsidian::sys;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // TODO: parse argv; for now print a placeholder.
    let _ = sys::write(1, b"\n");
    let _ = sys::exit(0);
    loop { core::hint::spin_loop(); }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! { loop { core::hint::spin_loop(); } }
