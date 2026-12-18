//! Minimal ring3 process execution for M3 ports.
//! Single active user task, identity-mapped physical memory, int 0x80 syscalls.
//! This is a bootstrap loader: no per-process address spaces or fork yet.

use crate::arch::x86_64::gdt;

const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];
const ET_EXEC: u16 = 2;
const ET_DYN: u16 = 3;
const EM_X86_64: u16 = 62;
const PT_LOAD: u32 = 1;

pub const USER_BASE: usize = 0x1000_0000;
pub const USER_SIZE: usize = 2 * 1024 * 1024;
const USER_STACK_SIZE: usize = 64 * 1024;
const MAX_ARGS: usize = 16;

#[repr(C)]
struct Elf64Ehdr {
    ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_entry: u64,
    e_phoff: u64,
    e_shoff: u64,
    e_flags: u32,
    e_ehsize: u16,
    e_phentsize: u16,
    e_phnum: u16,
    e_shentsize: u16,
    e_shnum: u16,
    e_shstrndx: u16,
}

#[repr(C)]
struct Elf64Phdr {
    p_type: u32,
    p_flags: u32,
    p_offset: u64,
    p_vaddr: u64,
    p_paddr: u64,
    p_filesz: u64,
    p_memsz: u64,
    p_align: u64,
}

#[repr(C)]
struct KernelCtx {
    rsp: u64,
    rip: u64,
    rbx: u64,
    rbp: u64,
    r12: u64,
    r13: u64,
    r14: u64,
    r15: u64,
    kernel_stack: u64,
}

impl KernelCtx {
    const fn empty() -> Self {
        Self { rsp: 0, rip: 0, rbx: 0, rbp: 0, r12: 0, r13: 0, r14: 0, r15: 0, kernel_stack: 0 }
    }
}

static mut KERNEL_CTX: KernelCtx = KernelCtx::empty();
static mut EXIT_PENDING: bool = false;
static mut EXIT_CODE: i64 = 0;

extern "C" {
    fn obsidian_switch_to_user(
        ctx: *mut KernelCtx,
        entry: u64,
        user_rsp: u64,
        kernel_stack: u64,
    ) -> i64;
    fn obsidian_restore_kernel(ctx: *mut KernelCtx) -> !;
}

pub fn init() -> bool {
    unsafe {
        core::ptr::write_bytes(USER_BASE as *mut u8, 0, USER_SIZE);
    }
    true
}

pub fn exit_pending() -> bool { unsafe { EXIT_PENDING } }

pub fn request_exit(code: i64) {
    unsafe {
        EXIT_CODE = code;
        EXIT_PENDING = true;
    }
}

/// Called from the int 0x80 handler after SYS_EXIT. Never returns to the handler.
pub fn finish_exit() -> ! {
    unsafe { obsidian_restore_kernel(core::ptr::addr_of_mut!(KERNEL_CTX)) }
}

pub fn exec(elf: &[u8], argv: &[&[u8]]) -> Result<i64, &'static str> {
    if elf.len() < core::mem::size_of::<Elf64Ehdr>() { return Err("elf too small"); }
    let eh = unsafe { core::ptr::read_unaligned(elf.as_ptr() as *const Elf64Ehdr) };
    if eh.ident[..4] != ELF_MAGIC { return Err("bad elf magic"); }
    if eh.ident[4] != 2 || eh.ident[5] != 1 { return Err("not 64-bit little-endian"); }
    if eh.e_type != ET_EXEC && eh.e_type != ET_DYN { return Err("unsupported elf type"); }
    if eh.e_machine != EM_X86_64 { return Err("unsupported machine"); }

    let phentsize = eh.e_phentsize as usize;
    if phentsize < core::mem::size_of::<Elf64Phdr>() { return Err("bad phdr size"); }
    let phoff = eh.e_phoff as usize;
    let phnum = eh.e_phnum as usize;
    if phnum == 0 || phoff.checked_add(phnum * phentsize).map_or(true, |end| end > elf.len()) {
        return Err("bad program headers");
    }

    let image_end = USER_BASE + USER_SIZE - USER_STACK_SIZE;
    unsafe { core::ptr::write_bytes(USER_BASE as *mut u8, 0, USER_SIZE); }

    for i in 0..phnum {
        let ph = unsafe {
            core::ptr::read_unaligned((elf.as_ptr().add(phoff + i * phentsize)) as *const Elf64Phdr)
        };
        if ph.p_type != PT_LOAD { continue; }
        let start = ph.p_vaddr as usize;
        let filesz = ph.p_filesz as usize;
        let memsz = ph.p_memsz as usize;
        let file_off = ph.p_offset as usize;
        if filesz > memsz || file_off.checked_add(filesz).map_or(true, |end| end > elf.len()) {
            return Err("bad segment range");
        }
        if start < USER_BASE || start.checked_add(memsz).map_or(true, |end| end > image_end) {
            return Err("segment outside user image");
        }
        unsafe {
            core::ptr::copy_nonoverlapping(elf.as_ptr().add(file_off), start as *mut u8, filesz);
            if memsz > filesz {
                core::ptr::write_bytes((start + filesz) as *mut u8, 0, memsz - filesz);
            }
        }
    }

    let user_rsp = build_stack(eh.e_entry, argv)?;
    let mut kernel_rsp: u64 = 0;
    unsafe {
        core::arch::asm!("mov {}, rsp", out(reg) kernel_rsp, options(nomem, nostack, preserves_flags));
    }
    let kernel_stack = (kernel_rsp.saturating_sub(1024)) & !15u64;
    gdt::set_rsp0(kernel_stack);

    unsafe {
        EXIT_PENDING = false;
        EXIT_CODE = 0;
        let ctx = core::ptr::addr_of_mut!(KERNEL_CTX);
        (*ctx).kernel_stack = kernel_stack;
        let _ = obsidian_switch_to_user(ctx, eh.e_entry, user_rsp as u64, kernel_stack);
        EXIT_PENDING = false;
        Ok(EXIT_CODE)
    }
}

fn build_stack(_entry: u64, argv: &[&[u8]]) -> Result<usize, &'static str> {
    let nargs = core::cmp::min(argv.len(), MAX_ARGS);
    let lower = USER_BASE + USER_SIZE - USER_STACK_SIZE;
    let mut arg_ptrs = [0u64; MAX_ARGS];
    let mut cursor = USER_BASE + USER_SIZE;
    cursor &= !15usize;

    for i in 0..nargs {
        let arg = argv[i];
        if cursor < arg.len() + 1 || cursor - (arg.len() + 1) < lower { return Err("argv too large"); }
        cursor -= arg.len() + 1;
        unsafe {
            core::ptr::copy_nonoverlapping(arg.as_ptr(), cursor as *mut u8, arg.len());
            *((cursor + arg.len()) as *mut u8) = 0;
        }
        arg_ptrs[i] = cursor as u64;
    }

    // argc, argv[], NULL, envp NULL, AT_NULL auxiliary vector entry.
    let words = 1 + nargs + 1 + 1 + 2;
    cursor = cursor.saturating_sub(words * 8);
    cursor &= !15usize;
    unsafe {
        let mut p = cursor as *mut u64;
        *p = nargs as u64; p = p.add(1);
        for i in 0..nargs { *p = arg_ptrs[i]; p = p.add(1); }
        *p = 0; p = p.add(1);       // argv terminator
        *p = 0; p = p.add(1);       // envp terminator
        *p = 0; p = p.add(1);       // AT_NULL key
        *p = 0;                     // AT_NULL value
    }
    Ok(cursor)
}
