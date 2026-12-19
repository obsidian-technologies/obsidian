use core::arch::naked_asm;

use crate::arch::x86_64::{inb, outb};
use crate::console;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptFrame {
    pub r15: u64, pub r14: u64, pub r13: u64, pub r12: u64,
    pub r11: u64, pub r10: u64, pub r9: u64,  pub r8: u64,
    pub rdi: u64, pub rsi: u64, pub rbp: u64, pub rbx: u64,
    pub rdx: u64, pub rcx: u64, pub rax: u64,
    pub vector: u64,
    pub error_code: u64,
    pub rip: u64, pub cs: u64, pub rflags: u64, pub rsp: u64, pub ss: u64,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtPtr { limit: u16, base: u64 }

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16, selector: u16, ist: u8, type_attr: u8,
    offset_mid: u16, offset_high: u32, zero: u32,
}
impl IdtEntry {
    const fn missing() -> Self { Self { offset_low:0, selector:0, ist:0, type_attr:0, offset_mid:0, offset_high:0, zero:0 } }
    fn set_handler(&mut self, handler: usize, type_attr: u8) {
        self.offset_low = (handler & 0xFFFF) as u16;
        self.selector = 0x08;
        self.ist = 0;
        self.type_attr = type_attr; // present, DPL, gate
        self.offset_mid = ((handler >> 16) & 0xFFFF) as u16;
        self.offset_high = ((handler >> 32) & 0xFFFF_FFFF) as u32;
        self.zero = 0;
    }
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];
static mut TICKS: u64 = 0;
pub fn ticks() -> u64 { unsafe { TICKS } }

pub fn init() -> bool {
    unsafe {
        set_gate(0, isr0 as usize);  set_gate(1, isr1 as usize);  set_gate(2, isr2 as usize);  set_gate(3, isr3 as usize);
        set_gate(4, isr4 as usize);  set_gate(5, isr5 as usize);  set_gate(6, isr6 as usize);  set_gate(7, isr7 as usize);
        set_gate(8, isr8 as usize);  set_gate(9, isr9 as usize);  set_gate(10, isr10 as usize); set_gate(11, isr11 as usize);
        set_gate(12, isr12 as usize); set_gate(13, isr13 as usize); set_gate(14, isr14 as usize); set_gate(15, isr15 as usize);
        set_gate(16, isr16 as usize); set_gate(17, isr17 as usize); set_gate(18, isr18 as usize); set_gate(19, isr19 as usize);
        set_gate(20, isr20 as usize); set_gate(21, isr21 as usize); set_gate(22, isr22 as usize); set_gate(23, isr23 as usize);
        set_gate(24, isr24 as usize); set_gate(25, isr25 as usize); set_gate(26, isr26 as usize); set_gate(27, isr27 as usize);
        set_gate(28, isr28 as usize); set_gate(29, isr29 as usize); set_gate(30, isr30 as usize); set_gate(31, isr31 as usize);
        // IRQs 32-47
        set_gate(32, irq0 as usize);  set_gate(33, irq1 as usize);  set_gate(34, irq2 as usize);  set_gate(35, irq3 as usize);
        set_gate(36, irq4 as usize);  set_gate(37, irq5 as usize);  set_gate(38, irq6 as usize);  set_gate(39, irq7 as usize);
        set_gate(40, irq8 as usize);  set_gate(41, irq9 as usize);  set_gate(42, irq10 as usize); set_gate(43, irq11 as usize);
        set_gate(44, irq12 as usize); set_gate(45, irq13 as usize); set_gate(46, irq14 as usize); set_gate(47, irq15 as usize);
        // Syscall vector 0x80 (present, ring3 callable, interrupt gate)
        set_gate_attr(0x80, isr128 as usize, 0xEE);

        let ptr = IdtPtr { limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16, base: core::ptr::addr_of!(IDT) as u64 };
        core::arch::asm!("lidt [{}]", in(reg) &ptr, options(readonly, nostack, preserves_flags));
    }
    true
}

unsafe fn set_gate(vec: usize, handler: usize) { IDT[vec].set_handler(handler, 0x8E); }
unsafe fn set_gate_attr(vec: usize, handler: usize, attr: u8) { IDT[vec].set_handler(handler, attr); }

#[no_mangle]
pub extern "C" fn obsidian_exception_handler(frame: &mut InterruptFrame) {
    let vec = frame.vector;

    // Syscall (int 0x80)
    if vec == 0x80 {
        let ret = crate::syscall::dispatch(frame.rax, frame.rdi, frame.rsi, frame.rdx, frame.r10, frame.r8);
        frame.rax = ret as u64;
        if crate::process::exit_pending() {
            crate::process::finish_exit();
        }
        return;
    }

    // IRQ handling
    if vec >= 32 && vec < 48 {
        if vec == 39 { // spurious IRQ7
            unsafe { outb(0x20, 0x0B); let isr = inb(0x20); if (isr & 0x80) == 0 { return; } }
        }
        if vec == 47 { // spurious IRQ15
            unsafe { outb(0xA0, 0x0B); let isr = inb(0xA0); if (isr & 0x80) == 0 { outb(0x20, 0x20); return; } }
        }
        match vec {
            32 => {
                unsafe { TICKS = TICKS.wrapping_add(1); }
                crate::sched::on_timer_tick();
            }
            33 => {
                let sc = unsafe { inb(0x60) };
                crate::drivers::keyboard::push_scancode(sc);
            }
            44 => {
                let b = unsafe { inb(0x60) };
                crate::drivers::mouse::push_byte(b);
            }
            _ => {}
        }
        unsafe {
            if vec >= 40 { outb(0xA0, 0x20); }
            outb(0x20, 0x20);
        }
        return;
    }

    // CPU exception: print diagnostic and halt (IDT is installed, so no triple fault)
    console::set_color(0xFFF87171, 0x000B0F14);
    console::print_line("");
    console::print_line("=== CPU EXCEPTION ===");
    console::print("Vector: "); print_dec(vec);
    console::print("  Error: 0x"); print_hex(frame.error_code);
    console::print("  ("); console::print(exception_name(vec)); console::print_line(")");
    console::print("RIP: 0x"); print_hex(frame.rip);
    console::print("  CS: 0x"); print_hex(frame.cs);
    console::print("  RFLAGS: 0x"); print_hex(frame.rflags);
    console::print_line("");
    console::print("RSP: 0x"); print_hex(frame.rsp);
    console::print("  SS: 0x"); print_hex(frame.ss);
    console::print_line("");
    console::print("RAX:0x"); print_hex(frame.rax); console::print(" RBX:0x"); print_hex(frame.rbx);
    console::print(" RCX:0x"); print_hex(frame.rcx); console::print(" RDX:0x"); print_hex(frame.rdx); console::print_line("");
    console::print("RSI:0x"); print_hex(frame.rsi); console::print(" RDI:0x"); print_hex(frame.rdi);
    console::print(" RBP:0x"); print_hex(frame.rbp); console::print(" R8: 0x"); print_hex(frame.r8); console::print_line("");
    console::print("CR2: 0x"); print_hex(read_cr2()); console::print("  CR3: 0x"); print_hex(read_cr3()); console::print_line("");
    console::set_color(0xFFFBBF24, 0x000B0F14);
    console::print_line("System halted (IDT active; no triple fault).");
    loop { unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags)); } }
}

fn exception_name(v: u64) -> &'static str {
    match v {
        0 => "#DE Divide Error", 1 => "#DB Debug", 2 => "NMI", 3 => "#BP Breakpoint",
        4 => "#OF Overflow", 5 => "#BR Bound Range", 6 => "#UD Invalid Opcode", 7 => "#NM Device Not Available",
        8 => "#DF Double Fault", 10 => "#TS Invalid TSS", 11 => "#NP Segment Not Present",
        12 => "#SS Stack-Segment Fault", 13 => "#GP General Protection", 14 => "#PF Page Fault",
        16 => "#MF x87 FP", 17 => "#AC Alignment Check", 18 => "#MC Machine Check", 19 => "#XM SIMD FP",
        _ => "Unknown",
    }
}

fn read_cr2() -> u64 { let v: u64; unsafe { core::arch::asm!("mov {}, cr2", out(reg) v, options(nomem, nostack, preserves_flags)); } v }
fn read_cr3() -> u64 { let v: u64; unsafe { core::arch::asm!("mov {}, cr3", out(reg) v, options(nomem, nostack, preserves_flags)); } v }

fn print_dec(mut v: u64) {
    let mut buf = [0u8; 20]; let mut i = 20usize;
    if v == 0 { console::putc(b'0'); return; }
    while v > 0 && i > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    for b in &buf[i..20] { console::putc(*b); }
}
fn print_hex(v: u64) {
    let hex = b"0123456789ABCDEF";
    let mut started = false;
    let mut i = 60i32;
    while i >= 0 {
        let nib = ((v >> i) & 0xF) as usize;
        if nib != 0 || started || i == 0 { started = true; console::putc(hex[nib]); }
        i -= 4;
    }
}

macro_rules! isr_noerr { ($name:ident, $vec:expr) => {
    #[unsafe(naked)] unsafe extern "C" fn $name() { naked_asm!("push 0", "push {v}", "jmp {c}", v = const $vec as i64, c = sym isr_common); }
};}
macro_rules! isr_err { ($name:ident, $vec:expr) => {
    #[unsafe(naked)] unsafe extern "C" fn $name() { naked_asm!("push {v}", "jmp {c}", v = const $vec as i64, c = sym isr_common); }
};}

isr_noerr!(isr0, 0);   isr_noerr!(isr1, 1);   isr_noerr!(isr2, 2);   isr_noerr!(isr3, 3);
isr_noerr!(isr4, 4);   isr_noerr!(isr5, 5);   isr_noerr!(isr6, 6);   isr_noerr!(isr7, 7);
isr_err!(isr8, 8);     isr_noerr!(isr9, 9);   isr_err!(isr10, 10);   isr_err!(isr11, 11);
isr_err!(isr12, 12);   isr_err!(isr13, 13);   isr_err!(isr14, 14);   isr_noerr!(isr15, 15);
isr_noerr!(isr16, 16); isr_err!(isr17, 17);   isr_noerr!(isr18, 18); isr_noerr!(isr19, 19);
isr_noerr!(isr20, 20); isr_err!(isr21, 21);   isr_noerr!(isr22, 22); isr_noerr!(isr23, 23);
isr_noerr!(isr24, 24); isr_noerr!(isr25, 25); isr_noerr!(isr26, 26); isr_noerr!(isr27, 27);
isr_noerr!(isr28, 28); isr_noerr!(isr29, 29); isr_err!(isr30, 30);   isr_noerr!(isr31, 31);

isr_noerr!(irq0, 32); isr_noerr!(irq1, 33); isr_noerr!(irq2, 34); isr_noerr!(irq3, 35);
isr_noerr!(irq4, 36); isr_noerr!(irq5, 37); isr_noerr!(irq6, 38); isr_noerr!(irq7, 39);
isr_noerr!(irq8, 40); isr_noerr!(irq9, 41); isr_noerr!(irq10, 42); isr_noerr!(irq11, 43);
isr_noerr!(irq12, 44); isr_noerr!(irq13, 45); isr_noerr!(irq14, 46); isr_noerr!(irq15, 47);
isr_noerr!(isr128, 0x80);

#[unsafe(naked)]
unsafe extern "C" fn isr_common() {
    naked_asm!(
        "push rax","push rcx","push rdx","push rbx","push rbp","push rsi","push rdi",
        "push r8","push r9","push r10","push r11","push r12","push r13","push r14","push r15",
        "mov rdi, rsp",
        "call {handler}",
        "pop r15","pop r14","pop r13","pop r12","pop r11","pop r10","pop r9","pop r8",
        "pop rdi","pop rsi","pop rbp","pop rbx","pop rdx","pop rcx","pop rax",
        "add rsp, 16",
        "iretq",
        handler = sym obsidian_exception_handler,
    );
}
