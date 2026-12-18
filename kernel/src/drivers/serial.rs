use core::arch::asm;

const COM1: u16 = 0x3F8;

pub fn init() -> bool {
    unsafe {
        outb(COM1 + 1, 0x00); // Disable interrupts
        outb(COM1 + 3, 0x80); // Enable DLAB
        outb(COM1 + 0, 0x03); // Divisor low (38400 baud)
        outb(COM1 + 1, 0x00); // Divisor high
        outb(COM1 + 3, 0x03); // 8 bits, no parity, one stop bit
        outb(COM1 + 2, 0xC7); // Enable FIFO, clear, 14-byte threshold
        outb(COM1 + 4, 0x0B); // IRQs enabled, RTS/DSR set
        // Loopback test
        outb(COM1 + 4, 0x1E);
        outb(COM1 + 0, 0xAE);
        if inb(COM1 + 0) != 0xAE {
            return false;
        }
        outb(COM1 + 4, 0x0F); // Normal operation
    }
    true
}

pub fn write_byte(b: u8) {
    unsafe {
        while (inb(COM1 + 5) & 0x20) == 0 {}
        outb(COM1 + 0, b);
    }
}

pub fn try_read_byte() -> Option<u8> {
    unsafe {
        if (inb(COM1 + 5) & 0x01) == 0 {
            return None;
        }
        Some(inb(COM1 + 0))
    }
}

pub fn write_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' { write_byte(b'\r'); }
        write_byte(b);
    }
}

#[allow(dead_code)]
pub fn write_hex_u64(v: u64) {
    let hex = b"0123456789ABCDEF";
    write_str("0x");
    let mut i = 60i32;
    let mut started = false;
    while i >= 0 {
        let nib = ((v >> i) & 0xF) as usize;
        if nib != 0 || started || i == 0 { started = true; write_byte(hex[nib]); }
        i -= 4;
    }
}

unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}
unsafe fn inb(port: u16) -> u8 {
    let mut val: u8;
    asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack, preserves_flags));
    val
}
