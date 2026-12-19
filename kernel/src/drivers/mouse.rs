// PS/2 mouse driver (M4 input path).
// Enables the AUX device, unmasks IRQ12, and decodes standard 3-byte packets.

use crate::arch::x86_64::{inb, io_wait, outb};
use crate::framebuffer;
use crate::interrupts::pic;

const PS2_STATUS: u16 = 0x64;
const PS2_COMMAND: u16 = 0x64;
const PS2_DATA: u16 = 0x60;

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub buttons: u8,
    pub moved: bool,
}

static mut STATE: MouseState = MouseState { x: 0, y: 0, buttons: 0, moved: false };
static mut PACKET: [u8; 3] = [0; 3];
static mut PACKET_INDEX: usize = 0;
static mut ENABLED: bool = false;

unsafe fn wait_write() {
    for _ in 0..100_000 {
        if inb(PS2_STATUS) & 0x02 == 0 { return; }
        io_wait();
    }
}

unsafe fn wait_read() {
    for _ in 0..100_000 {
        if inb(PS2_STATUS) & 0x01 != 0 { return; }
        io_wait();
    }
}

unsafe fn write_command(cmd: u8) {
    wait_write();
    outb(PS2_COMMAND, cmd);
    io_wait();
}

unsafe fn write_data(data: u8) {
    wait_write();
    outb(PS2_DATA, data);
    io_wait();
}

unsafe fn read_data() -> u8 {
    wait_read();
    inb(PS2_DATA)
}

pub fn init() -> bool {
    unsafe {
        // Enable AUX (mouse) clock.
        write_command(0xA8);
        let _ = read_data();

        // Enable IRQ12 in the keyboard controller configuration byte.
        write_command(0x20);
        let config = read_data();
        write_command(0x60);
        write_data(config | 0x02);

        // Select the mouse and enable packet streaming.
        write_command(0xD4);
        write_data(0xF4);
        let _ = read_data(); // ACK (0xFA) or error.

        PACKET_INDEX = 0;
        ENABLED = true;
        let (w, h) = framebuffer::info().map_or((1024, 768), |fb| (fb.width, fb.height));
        STATE.x = (w / 2) as i32;
        STATE.y = (h / 2) as i32;
        pic::unmask(12);
    }
    true
}

pub fn enabled() -> bool { unsafe { ENABLED } }

/// Called from IRQ12 with the byte read from the PS/2 data port.
pub fn push_byte(b: u8) {
    unsafe {
        if !ENABLED { return; }
        // The first byte must have bit 3 set; resync if it does not.
        if PACKET_INDEX == 0 && (b & 0x08) == 0 { return; }
        PACKET[PACKET_INDEX] = b;
        PACKET_INDEX += 1;
        if PACKET_INDEX == 3 {
            decode_packet();
            PACKET_INDEX = 0;
        }
    }
}

unsafe fn decode_packet() {
    let flags = PACKET[0];
    let dx = if flags & 0x10 != 0 { PACKET[1] as i8 as i32 } else { PACKET[1] as i32 };
    let dy = if flags & 0x20 != 0 { PACKET[2] as i8 as i32 } else { PACKET[2] as i32 };

    let buttons = flags & 0x07;
    let (w, h) = framebuffer::info().map_or((1024, 768), |fb| (fb.width, fb.height));
    STATE.x = (STATE.x + dx).clamp(0, w as i32 - 1);
    STATE.y = (STATE.y - dy).clamp(0, h as i32 - 1);
    STATE.buttons = buttons;
    STATE.moved = dx != 0 || dy != 0;
}

pub fn state() -> MouseState { unsafe { STATE } }

/// Return and clear the moved flag.
pub fn take_moved() -> bool {
    unsafe {
        let moved = STATE.moved;
        STATE.moved = false;
        moved
    }
}

pub fn set_position(x: i32, y: i32) {
    unsafe {
        let (w, h) = framebuffer::info().map_or((1024, 768), |fb| (fb.width, fb.height));
        STATE.x = x.clamp(0, w as i32 - 1);
        STATE.y = y.clamp(0, h as i32 - 1);
        STATE.moved = true;
    }
}
