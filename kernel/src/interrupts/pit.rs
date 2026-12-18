use crate::arch::x86_64::outb;

pub fn init(hz: u32) -> bool {
    if hz == 0 { return false; }
    let divisor: u16 = (1193182u32 / hz) as u16;
    unsafe {
        // Channel 0, lobyte/hibyte, mode 3 (square wave), binary
        outb(0x43, 0x36);
        outb(0x40, (divisor & 0xFF) as u8);
        outb(0x40, ((divisor >> 8) & 0xFF) as u8);
    }
    true
}
