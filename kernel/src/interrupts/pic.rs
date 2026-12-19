use crate::arch::x86_64::{outb, io_wait, inb};

const PIC1_CMD: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const ICW1_INIT: u8 = 0x10;
const ICW1_ICW4: u8 = 0x01;
const ICW4_8086: u8 = 0x01;

pub fn init() -> bool {
    unsafe {
        // Save masks (not used, but good practice)
        let _mask1 = inb(PIC1_DATA);
        let _mask2 = inb(PIC2_DATA);

        // Start init sequence
        outb(PIC1_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC2_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();

        // Remap offsets: master -> 32, slave -> 40
        outb(PIC1_DATA, 32);
        io_wait();
        outb(PIC2_DATA, 40);
        io_wait();

        // Tell master/slave about each other
        outb(PIC1_DATA, 4); // slave on IRQ2
        io_wait();
        outb(PIC2_DATA, 2); // cascade identity
        io_wait();

        // 8086 mode
        outb(PIC1_DATA, ICW4_8086);
        io_wait();
        outb(PIC2_DATA, ICW4_8086);
        io_wait();

        // Masks: unmask IRQ0 (timer) and IRQ1 (keyboard), mask rest.
        outb(PIC1_DATA, 0b1111_1100);
        outb(PIC2_DATA, 0b1111_1111);
    }
    true
}

/// Unmask a single PIC IRQ without disturbing the others.
pub fn unmask(irq: u8) {
    unsafe {
        if irq < 8 {
            let mask = inb(PIC1_DATA) & !(1 << irq);
            outb(PIC1_DATA, mask);
        } else if irq < 16 {
            let mask = inb(PIC2_DATA) & !(1 << (irq - 8));
            outb(PIC2_DATA, mask);
            // Ensure the master cascade (IRQ2) is not masked.
            let master = inb(PIC1_DATA) & !(1 << 2);
            outb(PIC1_DATA, master);
        }
    }
}

#[allow(dead_code)]
pub fn end_of_interrupt(irq: u8) {
    unsafe {
        if irq >= 8 {
            outb(PIC2_CMD, 0x20);
        }
        outb(PIC1_CMD, 0x20);
    }
}
