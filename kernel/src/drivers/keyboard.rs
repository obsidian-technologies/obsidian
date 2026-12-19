// PS/2 keyboard driver (M2): IRQ-fed ring buffer + scancode->ASCII decode.
// Shell reads from the buffer; this avoids IRQ/poll races.

use core::ptr::{read_volatile, write_volatile};

const BUF_SIZE: usize = 256;
const RAW_BUF_SIZE: usize = 64;

static mut BUF: [u8; BUF_SIZE] = [0; BUF_SIZE];
static mut HEAD: usize = 0;
static mut TAIL: usize = 0;
static mut RAW_BUF: [u8; RAW_BUF_SIZE] = [0; RAW_BUF_SIZE];
static mut RAW_HEAD: usize = 0;
static mut RAW_TAIL: usize = 0;
static mut SHIFT: bool = false;
static mut CAPS: bool = false;
static mut EXTENDED: bool = false;

pub fn init() {
    // Best-effort: drain any stale scancode from the controller so IRQs start clean.
    unsafe {
        for _ in 0..16 {
            let status = crate::arch::x86_64::inb(0x64);
            if (status & 0x01) == 0 { break; }
            let _ = crate::arch::x86_64::inb(0x60);
        }
    }
}

pub fn push_scancode(sc: u8) {
    // Called from IRQ handler; keep it simple and non-blocking.
    unsafe {
        // Keep raw make codes for UI shortcuts (Esc, F-keys). ASCII consumers
        // use the separate decoded ring below.
        if sc & 0x80 == 0 { push_raw(sc); }
        if sc == 0xE0 { EXTENDED = true; return; }
        if EXTENDED { EXTENDED = false; /* ignore for ASCII; raw queue keeps it */ return; }

        match sc {
            0x2A | 0x36 => { SHIFT = true; return; }
            0xAA | 0xB6 => { SHIFT = false; return; }
            0x3A => { CAPS = !CAPS; return; } // caps lock
            _ => {}
        }
        if sc & 0x80 != 0 { return; } // release

        if let Some(ch) = scancode_to_ascii(sc, SHIFT ^ CAPS) {
            let head = read_volatile(&HEAD);
            let tail = read_volatile(&TAIL);
            let next = (head + 1) % BUF_SIZE;
            if next != tail { // not full
                write_volatile(&mut BUF[head], ch);
                write_volatile(&mut HEAD, next);
            }
        }
    }
}

pub fn pop_char() -> Option<u8> {
    crate::arch::x86_64::without_interrupts(|| unsafe {
        let head = read_volatile(&HEAD);
        let tail = read_volatile(&TAIL);
        if head == tail { return None; }
        let c = read_volatile(&BUF[tail]);
        write_volatile(&mut TAIL, (tail + 1) % BUF_SIZE);
        Some(c)
    })
}

pub fn has_char() -> bool {
    crate::arch::x86_64::without_interrupts(|| unsafe { read_volatile(&HEAD) != read_volatile(&TAIL) })
}

unsafe fn push_raw(sc: u8) {
    let head_ptr = core::ptr::addr_of!(RAW_HEAD);
    let tail_ptr = core::ptr::addr_of!(RAW_TAIL);
    let head = read_volatile(head_ptr);
    let tail = read_volatile(tail_ptr);
    let next = (head + 1) % RAW_BUF_SIZE;
    if next != tail {
        let buf_ptr = core::ptr::addr_of_mut!(RAW_BUF);
        write_volatile((*buf_ptr).as_mut_ptr().add(head), sc);
        write_volatile(core::ptr::addr_of_mut!(RAW_HEAD), next);
    }
}

/// Inject a raw make code (used by serial-driven UI tests).
pub fn inject_raw(sc: u8) {
    unsafe { push_raw(sc) }
}

/// Raw PS/2 make-code queue for window-manager shortcuts.
pub fn pop_raw_scancode() -> Option<u8> {
    crate::arch::x86_64::without_interrupts(|| unsafe {
        let head_ptr = core::ptr::addr_of!(RAW_HEAD);
        let tail_ptr = core::ptr::addr_of!(RAW_TAIL);
        let head = read_volatile(head_ptr);
        let tail = read_volatile(tail_ptr);
        if head == tail { return None; }
        let buf_ptr = core::ptr::addr_of!(RAW_BUF);
        let sc = read_volatile((*buf_ptr).as_ptr().add(tail));
        write_volatile(core::ptr::addr_of_mut!(RAW_TAIL), (tail + 1) % RAW_BUF_SIZE);
        Some(sc)
    })
}

fn scancode_to_ascii(sc: u8, upper: bool) -> Option<u8> {
    let c = match sc {
        0x02 => if upper { b'!' } else { b'1' },
        0x03 => if upper { b'@' } else { b'2' },
        0x04 => if upper { b'#' } else { b'3' },
        0x05 => if upper { b'$' } else { b'4' },
        0x06 => if upper { b'%' } else { b'5' },
        0x07 => if upper { b'^' } else { b'6' },
        0x08 => if upper { b'&' } else { b'7' },
        0x09 => if upper { b'*' } else { b'8' },
        0x0A => if upper { b'(' } else { b'9' },
        0x0B => if upper { b')' } else { b'0' },
        0x0C => if upper { b'_' } else { b'-' },
        0x0D => if upper { b'+' } else { b'=' },
        0x0E => 8,
        0x0F => b'\t',
        0x10 => if upper { b'Q' } else { b'q' },
        0x11 => if upper { b'W' } else { b'w' },
        0x12 => if upper { b'E' } else { b'e' },
        0x13 => if upper { b'R' } else { b'r' },
        0x14 => if upper { b'T' } else { b't' },
        0x15 => if upper { b'Y' } else { b'y' },
        0x16 => if upper { b'U' } else { b'u' },
        0x17 => if upper { b'I' } else { b'i' },
        0x18 => if upper { b'O' } else { b'o' },
        0x19 => if upper { b'P' } else { b'p' },
        0x1A => if upper { b'{' } else { b'[' },
        0x1B => if upper { b'}' } else { b']' },
        0x1C => b'\n',
        0x1E => if upper { b'A' } else { b'a' },
        0x1F => if upper { b'S' } else { b's' },
        0x20 => if upper { b'D' } else { b'd' },
        0x21 => if upper { b'F' } else { b'f' },
        0x22 => if upper { b'G' } else { b'g' },
        0x23 => if upper { b'H' } else { b'h' },
        0x24 => if upper { b'J' } else { b'j' },
        0x25 => if upper { b'K' } else { b'k' },
        0x26 => if upper { b'L' } else { b'l' },
        0x27 => if upper { b':' } else { b';' },
        0x28 => if upper { b'"' } else { b'\'' },
        0x29 => if upper { b'~' } else { b'`' },
        0x2B => if upper { b'|' } else { b'\\' },
        0x2C => if upper { b'Z' } else { b'z' },
        0x2D => if upper { b'X' } else { b'x' },
        0x2E => if upper { b'C' } else { b'c' },
        0x2F => if upper { b'V' } else { b'v' },
        0x30 => if upper { b'B' } else { b'b' },
        0x31 => if upper { b'N' } else { b'n' },
        0x32 => if upper { b'M' } else { b'm' },
        0x33 => if upper { b'<' } else { b',' },
        0x34 => if upper { b'>' } else { b'.' },
        0x35 => if upper { b'?' } else { b'/' },
        0x39 => b' ',
        _ => return None,
    };
    Some(c)
}
