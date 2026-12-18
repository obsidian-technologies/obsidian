// PS/2 mouse driver stub (M4 input path).
// Next: enable AUX device, IRQ12 handler, packet decoder, cursor events.

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub buttons: u8,
}

pub fn init() -> bool {
    // Stub: not enabled yet.
    true
}
