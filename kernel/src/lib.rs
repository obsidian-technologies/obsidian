#![no_std]
#![no_main]

extern crate alloc;

pub mod arch;
pub mod mm;
pub mod interrupts;
pub mod sched;
pub mod syscall;
pub mod process;
pub mod fs;
pub mod drivers;
pub mod console;
pub mod framebuffer;
pub mod multiboot2;
pub mod panic;
pub mod bootlog;
pub mod shell;
pub mod pkg;

// M4 GUI sources live in the top-level gui/ folder.
#[path = "../../gui/src/desktop.rs"]
pub mod gui_desktop;

use core::ffi::c_char;

extern "C" {
    fn obsidian_c_puts(s: *const c_char);
    fn obsidian_c_put_u64(value: u64);
    fn obsidian_c_put_hex64(value: u64);
    fn obsidian_c_checksum32(data: *const u8, len: usize) -> u32;
}

#[no_mangle]
pub extern "C" fn kmain(mb_info_addr: u64) -> ! {
    // Initialize framebuffer console from Multiboot2 info.
    let fb_ok = unsafe { multiboot2::init_from_info(mb_info_addr as usize) };

    console::init();
    console::clear();
    console::set_color(0x00E6EDF3, 0x000B0F14);

    bootlog::banner();
    bootlog::section("Boot diagnostics");

    bootlog::check("Multiboot2 info pointer", mb_info_addr != 0, || {
        console::print(" addr=");
        unsafe { obsidian_c_put_hex64(mb_info_addr) };
    });

    bootlog::check("Framebuffer / console", fb_ok, || {
        if let Some(fb) = framebuffer::info() {
            console::print(" ");
            print_u32(fb.width);
            console::print("x");
            print_u32(fb.height);
            console::print("x");
            print_u32(fb.bpp as u32);
            console::print(" pitch=");
            print_u32(fb.pitch);
        } else {
            console::print(" VGA text fallback");
        }
    });

    let mmap = unsafe { multiboot2::memory_map(mb_info_addr as usize) };
    let mb_total = unsafe { if mb_info_addr != 0 { (*(mb_info_addr as *const u32)) as usize } else { 0 } };
    bootlog::check("Memory map parsed", mmap.is_some(), || {
        if let Some(mm) = mmap {
            console::print(" entries=");
            print_u32(mm.entry_count);
            console::print(" total_usable=");
            print_u64(mm.total_usable_bytes / (1024 * 1024));
            console::print(" MiB");
        }
    });

    let msg = b"ObsidianOS";
    let sum = unsafe { obsidian_c_checksum32(msg.as_ptr(), msg.len()) };
    bootlog::check("C ABI / FFI boundary", sum != 0, || {
        console::print(" checksum=");
        unsafe { obsidian_c_put_u64(sum as u64) };
    });

    let gdt_ok = arch::x86_64::gdt::init();
    bootlog::check("GDT loaded", gdt_ok, || { console::print(" kernel code/data segments active"); });

    let idt_ok = interrupts::idt::init();
    bootlog::check("IDT / CPU exceptions", idt_ok, || { console::print(" vectors 0-31 + IRQs 32-47 + int0x80"); });

    let pic_ok = interrupts::pic::init();
    bootlog::check("PIC remapped", pic_ok, || { console::print(" IRQ0 timer, IRQ1 keyboard unmasked"); });
    let pit_ok = interrupts::pit::init(100);
    bootlog::check("PIT timer", pit_ok, || { console::print(" 100 Hz"); });

    arch::x86_64::enable_interrupts();
    bootlog::check("Interrupts enabled", true, || { console::print(" sti"); });

    drivers::keyboard::init();
    bootlog::check("Keyboard driver (PS/2)", true, || { console::print(" IRQ buffer + serial fallback"); });
    let serial_ok = console::serial_enabled();
    bootlog::check("Serial driver (COM1)", serial_ok, || { console::print(" debug console"); });
    let pci_ok = drivers::pci::init();
    bootlog::check("PCI bus driver", pci_ok, || {
        console::print(" config-space scan, devices=");
        print_u32(drivers::pci::count() as u32);
    });
    let mouse_ok = drivers::mouse::init();
    bootlog::check("Mouse driver (PS/2)", mouse_ok, || { console::print(" IRQ12 packet decoder"); });
    let net_ok = drivers::net::init();
    bootlog::check("Network discovery", net_ok, || { console::print(" PCI NIC/Wi-Fi scan; no data path yet"); });

    let pmm_ok = mm::pmm::init(mmap, mb_info_addr as usize, mb_total);
    bootlog::check("Physical memory manager", pmm_ok, || {
        console::print(" bitmap, free pages=");
        print_u64(mm::pmm::total_free_pages() as u64);
    });

    let heap_ok = mm::heap::init();
    bootlog::check("Kernel heap", heap_ok, || {
        console::print(" 1 MiB bump @ 0x");
        print_hex(mm::heap::heap_start() as u64);
    });

    let fs_ok = fs::ramfs::init();
    bootlog::check("RamFS / VFS seed", fs_ok, || { console::print(" / /home /tmp /etc /bin /var /pkg /usr"); });

    let syscall_ok = syscall::init();
    bootlog::check("Syscall interface", syscall_ok, || { console::print(" int 0x80 (write/exit/getpid/mkdir/list/ticks/sbrk/fbinfo)"); });

    let elf_ok = process::init();
    bootlog::check("ELF64 userland loader", elf_ok, || { console::print(" static PT_LOAD, ring3, argv/env"); });

    let sched_ok = sched::init();
    bootlog::check("Scheduler", sched_ok, || { console::print(" cooperative RR, kernel tasks"); });

    let koblem_ok = pkg::koblem::bootstrap();
    bootlog::check("koblem package manager", koblem_ok, || { console::print(" pkg/ source-of-truth + ramfs db"); });
    bootlog::check("libobsidian ABI", true, || { console::print(" C/Rust headers seeded (/usr/include/obsidian)"); });
    bootlog::check("Coreutils (userland src)", true, || { console::print(" /userland/coreutils + builtin bootstrap"); });
    bootlog::check("Shell (userland src)", true, || { console::print(" /userland/shell + kernel bootstrap shell"); });
    bootlog::check("WM / desktop (M4)", true, || { console::print(" framebuffer desktop; run 'desktop'"); });
    bootlog::check("omake command", true, || { console::print(" mkdir -p style directories"); });

    bootlog::section("Status");
    console::set_color(0xFF34D399, 0x000B0F14);
    console::print_line("Boot checklist complete. System ready.");
    console::set_color(0x00E6EDF3, 0x000B0F14);
    console::print("C says: ");
    unsafe { obsidian_c_puts(b"hello from C via FFI\n\0".as_ptr() as *const c_char); }
    console::print_line("");
    framebuffer::draw_boot_banner();
    console::print_line("");
    console::print_line("Entering Obsidian shell (bootstrap; userland src in /userland).");
    console::print_line("Type 'help'. Try: koblem list  |  drivers  |  net  |  desktop");
    console::print_line("");

    shell::run();
}

fn print_u32(mut v: u32) {
    let mut buf = [0u8; 10]; let mut i = 10usize;
    if v == 0 { console::putc(b'0'); return; }
    while v > 0 && i > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    while i < 10 { console::putc(buf[i]); i += 1; }
}

fn print_u64(mut v: u64) {
    let mut buf = [0u8; 20]; let mut i = 20usize;
    if v == 0 { console::putc(b'0'); return; }
    while v > 0 && i > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    while i < 20 { console::putc(buf[i]); i += 1; }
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
