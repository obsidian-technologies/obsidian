// x86_64 GDT: kernel segments, ring3 segments, and a TSS for privilege transitions.
// The bootstrap maps are identity/flat, so the TSS rsp0 is the only kernel stack
// used when a user task enters via int 0x80.

use core::mem::size_of;

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct GdtPtr {
    limit: u16,
    base: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Descriptor(u64);

// Flat 4 GiB descriptors in long mode:
//   access 0x9a/0x92 = kernel code/data, 0xfa/0xf2 = ring3 code/data
//   flags  0xa = L+G, 0xc = D/B+G
const KERNEL_CODE: u64 = 0x00AF9A000000FFFF;
const KERNEL_DATA: u64 = 0x00CF92000000FFFF;
const USER_CODE: u64 = 0x00AFFA000000FFFF;
const USER_DATA: u64 = 0x00CFF2000000FFFF;

#[repr(C, packed)]
struct Tss {
    reserved0: u32,
    rsp0: u64,
    rsp1: u64,
    rsp2: u64,
    reserved1: u32,
    ist: [u64; 7],
    reserved2: u32,
    reserved3: u32,
}

impl Tss {
    const fn empty() -> Self {
        Self {
            reserved0: 0,
            rsp0: 0,
            rsp1: 0,
            rsp2: 0,
            reserved1: 0,
            ist: [0; 7],
            reserved2: 0,
            reserved3: 0,
        }
    }
}

// Index layout:
// 0 null, 1 kernel code, 2 kernel data, 3 user code, 4 user data, 5-6 TSS.
#[repr(C, align(16))]
struct Gdt([Descriptor; 7]);

static mut GDT: Gdt = Gdt([
    Descriptor(0),
    Descriptor(KERNEL_CODE),
    Descriptor(KERNEL_DATA),
    Descriptor(USER_CODE),
    Descriptor(USER_DATA),
    Descriptor(0),
    Descriptor(0),
]);

static mut TSS: Tss = Tss::empty();

extern "C" {
    fn obsidian_reload_cs();
}

pub const KERNEL_CS: u16 = 0x08;
pub const KERNEL_DS: u16 = 0x10;
pub const USER_CS: u16 = 0x18 | 3; // 0x1b
pub const USER_DS: u16 = 0x20 | 3; // 0x23
pub const TSS_SELECTOR: u16 = 0x28;

pub fn init() -> bool {
    unsafe {
        let tss_addr = core::ptr::addr_of_mut!(TSS) as u64;
        let limit = (size_of::<Tss>() - 1) as u64;
        let access: u64 = 0x89; // present, system, available 64-bit TSS
        GDT.0[5] = Descriptor(
            (limit & 0xFFFF)
                | ((tss_addr & 0xFFFF) << 16)
                | (((tss_addr >> 16) & 0xFF) << 32)
                | (access << 40)
                | (((limit >> 16) & 0xF) << 48)
                | (((tss_addr >> 32) & 0xFF) << 56),
        );
        GDT.0[6] = Descriptor((tss_addr >> 32) & 0xFFFF_FFFF);

        let ptr = GdtPtr {
            limit: (size_of::<Gdt>() - 1) as u16,
            base: core::ptr::addr_of!(GDT) as u64,
        };
        core::arch::asm!(
            "lgdt [{0}]",
            in(reg) &ptr,
            options(readonly, nostack, preserves_flags)
        );

        // Load each data segment explicitly; hidden descriptor caches must be
        // refreshed after LGDT before any user transition.
        core::arch::asm!("mov ds, {0:x}", in(reg) KERNEL_DS, options(nostack, preserves_flags));
        core::arch::asm!("mov es, {0:x}", in(reg) KERNEL_DS, options(nostack, preserves_flags));
        core::arch::asm!("mov ss, {0:x}", in(reg) KERNEL_DS, options(nostack, preserves_flags));
        core::arch::asm!("mov fs, {0:x}", in(reg) KERNEL_DS, options(nostack, preserves_flags));
        core::arch::asm!("mov gs, {0:x}", in(reg) KERNEL_DS, options(nostack, preserves_flags));

        obsidian_reload_cs();

        core::arch::asm!(
            "ltr {0:x}",
            in(reg) TSS_SELECTOR,
            options(nostack, preserves_flags)
        );
    }
    true
}

pub fn set_rsp0(addr: u64) {
    unsafe { TSS.rsp0 = addr; }
}

// CS reload is implemented in switch.asm so the far-return frame is explicitly 64-bit.
