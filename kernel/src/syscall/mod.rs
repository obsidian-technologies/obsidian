// Syscall ABI (M2/M3 bootstrap, evolving toward POSIX-shaped Obsidian ABI).
// Calling convention: rax=num, rdi/rsi/rdx/r10/r8/r9=args, rax=return (negative = -errno).

use crate::console;
use crate::fs::{ramfs, vfs};

pub const SYS_WRITE: u64 = 0;
pub const SYS_EXIT: u64 = 1;
pub const SYS_GETPID: u64 = 2;
pub const SYS_MKDIR: u64 = 3;
pub const SYS_LIST: u64 = 4;  // debug/list path to console (non-POSIX)
pub const SYS_TICKS: u64 = 5;
pub const SYS_SBRK: u64 = 6;  // grow kernel heap break (bootstrap)
pub const SYS_FBINFO: u64 = 7; // write FbInfo struct to userspace ptr

// POSIX-shaped additions (bootstrap / partial implementations)
pub const SYS_OPEN: u64 = 8;
pub const SYS_READ: u64 = 9;
pub const SYS_CLOSE: u64 = 10;
pub const SYS_LSEEK: u64 = 11;
pub const SYS_STAT: u64 = 12;
pub const SYS_FSTAT: u64 = 13;
pub const SYS_UNLINK: u64 = 14;
pub const SYS_RENAME: u64 = 15;
pub const SYS_GETCWD: u64 = 16;
pub const SYS_CHDIR: u64 = 17;
pub const SYS_IOCTL: u64 = 18;
pub const SYS_UNAME: u64 = 19;
pub const SYS_CLOCK_GETTIME: u64 = 20;
pub const SYS_PIPE: u64 = 21;
pub const SYS_DUP2: u64 = 22;
pub const SYS_FORK: u64 = 23;      // stub (-ENOSYS)
pub const SYS_EXECVE: u64 = 24;    // stub (-ENOSYS)
pub const SYS_WAITPID: u64 = 25;   // stub (-ENOSYS)
pub const SYS_POLL: u64 = 26;      // stub (-ENOSYS)
pub const SYS_SOCKET: u64 = 27;    // stub (-ENOSYS)
pub const SYS_CONNECT: u64 = 28;   // stub (-ENOSYS)
pub const SYS_SEND: u64 = 29;      // stub (-ENOSYS)
pub const SYS_RECV: u64 = 30;      // stub (-ENOSYS)
pub const SYS_SETSOCKOPT: u64 = 31;// stub (-ENOSYS)
pub const SYS_MMAP: u64 = 32;      // stub/minimal
pub const SYS_MUNMAP: u64 = 33;    // stub/minimal
pub const SYS_GETDENTS: u64 = 34;  // bootstrap
pub const SYS_ACCESS: u64 = 35;    // bootstrap

// errno (Linux-compatible values where practical)
pub const ENOSYS: i64 = 38;
pub const EFAULT: i64 = 14;
pub const EINVAL: i64 = 22;
pub const ENOENT: i64 = 2;
pub const EIO: i64 = 5;
pub const ENOMEM: i64 = 12;
pub const ENODEV: i64 = 19;
pub const EBADF: i64 = 9;
pub const EEXIST: i64 = 17;
pub const ENOTDIR: i64 = 20;
pub const EISDIR: i64 = 21;
pub const ENOTEMPTY: i64 = 39;
pub const ERANGE: i64 = 34;
pub const EACCES: i64 = 13;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FbInfo {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub _pad: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Stat {
    pub st_kind: u16,   // 1=file,2=dir
    pub st_mode: u16,
    pub st_size: u64,
    pub st_ino: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UtsName {
    pub sysname: [u8; 32],
    pub nodename: [u8; 32],
    pub release: [u8; 32],
    pub version: [u8; 32],
    pub machine: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TimeSpec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Dirent64 {
    pub d_ino: u64,
    pub d_type: u8, // 1=file,2=dir
    pub name_len: u8,
    pub _pad: [u8; 6],
    pub name: [u8; 32],
}

static mut LAST_ERR: i64 = 0;

pub fn init() -> bool {
    vfs::init();
    true
}

pub fn last_error() -> i64 { unsafe { LAST_ERR } }

pub fn dispatch(num: u64, a1: u64, a2: u64, a3: u64, a4: u64, _a5: u64) -> i64 {
    let ret = match num {
        SYS_WRITE => sys_write(a1 as i64, a2 as usize, a3 as usize),
        SYS_EXIT => { crate::process::request_exit(a1 as i64); 0 }
        SYS_GETPID => 1,
        SYS_MKDIR => sys_mkdir(a1 as usize, a2 as usize),
        SYS_LIST => sys_list(a1 as usize, a2 as usize),
        SYS_TICKS => crate::interrupts::idt::ticks() as i64,
        SYS_SBRK => sys_sbrk(a1 as i64),
        SYS_FBINFO => sys_fbinfo(a1 as usize),
        SYS_OPEN => sys_open(a1 as usize, a2 as usize, a3 as u32),
        SYS_READ => sys_read(a1 as i64, a2 as usize, a3 as usize),
        SYS_CLOSE => vfs::close(a1 as i32).map(|_| 0).unwrap_or(-EBADF),
        SYS_LSEEK => vfs::lseek(a1 as i32, a2 as i64, a3 as i32).map(|v| v as i64).unwrap_or(-EINVAL),
        SYS_STAT => sys_stat(a1 as usize, a2 as usize, a3 as usize),
        SYS_FSTAT => sys_fstat(a1 as i32, a2 as usize),
        SYS_UNLINK => sys_unlink(a1 as usize, a2 as usize),
        SYS_RENAME => sys_rename(a1 as usize, a2 as usize, a3 as usize, a4 as usize),
        SYS_GETCWD => sys_getcwd(a1 as usize, a2 as usize),
        SYS_CHDIR => sys_chdir(a1 as usize, a2 as usize),
        SYS_IOCTL => sys_ioctl(a1 as i32, a2 as u64, a3 as usize),
        SYS_UNAME => sys_uname(a1 as usize),
        SYS_CLOCK_GETTIME => sys_clock_gettime(a1 as i64, a2 as usize),
        SYS_PIPE => sys_pipe(a1 as usize),
        SYS_DUP2 => vfs::dup2(a1 as i32, a2 as i32).map(|v| v as i64).unwrap_or(-EBADF),
        SYS_GETDENTS => sys_getdents(a1 as i32, a2 as usize, a3 as usize),
        SYS_ACCESS => sys_access(a1 as usize, a2 as usize),
        SYS_MMAP => -ENOSYS,
        SYS_MUNMAP => -ENOSYS,
        SYS_FORK | SYS_EXECVE | SYS_WAITPID | SYS_POLL | SYS_SOCKET | SYS_CONNECT | SYS_SEND | SYS_RECV | SYS_SETSOCKOPT => -ENOSYS,
        _ => -ENOSYS,
    };
    unsafe { LAST_ERR = if ret < 0 { ret } else { 0 }; }
    ret
}

fn with_path(ptr: usize, len: usize, f: impl FnOnce(&[u8]) -> i64) -> i64 {
    if ptr == 0 || len == 0 || len > 256 { return -EINVAL; }
    let slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
    f(slice)
}

fn sys_write(fd: i64, ptr: usize, len: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    let n = core::cmp::min(len, 4096);
    let slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, n) };
    vfs::write(fd as i32, slice)
}

fn sys_read(fd: i64, ptr: usize, len: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    let n = core::cmp::min(len, 4096);
    let slice = unsafe { core::slice::from_raw_parts_mut(ptr as *mut u8, n) };
    vfs::read(fd as i32, slice)
}

fn sys_open(ptr: usize, len: usize, flags: u32) -> i64 {
    with_path(ptr, len, |path| vfs::open(path, flags))
}

fn sys_mkdir(ptr: usize, len: usize) -> i64 {
    with_path(ptr, len, |path| match ramfs::mkdir_p(vfs::cwd_node(), path) { Ok(_) => 0, Err(_) => -EIO })
}

fn sys_unlink(ptr: usize, len: usize) -> i64 {
    with_path(ptr, len, |path| match ramfs::unlink_path(vfs::cwd_node(), path) { Ok(_) => 0, Err("not found") => -ENOENT, Err("is dir") => -EISDIR, Err(_) => -EINVAL })
}

fn sys_rename(op: usize, ol: usize, np: usize, nl: usize) -> i64 {
    if op == 0 || ol == 0 || np == 0 || nl == 0 || ol > 256 || nl > 256 { return -EINVAL; }
    let old = unsafe { core::slice::from_raw_parts(op as *const u8, ol) };
    let new = unsafe { core::slice::from_raw_parts(np as *const u8, nl) };
    match ramfs::rename_path(vfs::cwd_node(), old, new) { Ok(_) => 0, Err("not found") => -ENOENT, Err("exists") => -EEXIST, Err(_) => -EINVAL }
}

fn sys_stat(ptr: usize, len: usize, out_ptr: usize) -> i64 {
    if out_ptr == 0 { return -EFAULT; }
    with_path(ptr, len, |path| {
        let Some(idx) = ramfs::resolve(vfs::cwd_node(), path) else { return -ENOENT; };
        write_stat_for_node(idx, out_ptr)
    })
}

fn sys_fstat(fd: i32, out_ptr: usize) -> i64 {
    if out_ptr == 0 { return -EFAULT; }
    let Some(idx) = vfs::fd_node(fd) else { return -EBADF; };
    write_stat_for_node(idx, out_ptr)
}

fn write_stat_for_node(idx: usize, out_ptr: usize) -> i64 {
    let (kind, size) = match ramfs::node_kind(idx) {
        ramfs::NodeKind::File => (1u16, ramfs::file_size(idx) as u64),
        ramfs::NodeKind::Dir => (2u16, 0u64),
        _ => return -ENOENT,
    };
    let st = Stat { st_kind: kind, st_mode: if kind == 2 { 0o040755 } else { 0o100644 }, st_size: size, st_ino: idx as u64 };
    unsafe { core::ptr::write_unaligned(out_ptr as *mut Stat, st); }
    0
}

fn sys_getcwd(ptr: usize, len: usize) -> i64 {
    if ptr == 0 || len == 0 { return -EINVAL; }
    let mut tmp = [0u8; 128];
    let n = ramfs::path_of(vfs::cwd_node(), &mut tmp);
    if n + 1 > len { return -ERANGE; }
    unsafe {
        core::ptr::copy_nonoverlapping(tmp.as_ptr(), ptr as *mut u8, n);
        * (ptr as *mut u8).add(n) = 0;
    }
    (n as i64) + 1
}

fn sys_chdir(ptr: usize, len: usize) -> i64 {
    with_path(ptr, len, |path| {
        let Some(idx) = ramfs::resolve(vfs::cwd_node(), path) else { return -ENOENT; };
        if ramfs::node_kind(idx) != ramfs::NodeKind::Dir { return -ENOTDIR; }
        vfs::set_cwd_node(idx);
        0
    })
}

fn sys_ioctl(fd: i32, req: u64, arg: usize) -> i64 {
    // Minimal tty ioctls for fastfetch-ish programs.
    const TIOCGWINSZ: u64 = 0x5413;
    if req == TIOCGWINSZ {
        if arg == 0 { return -EFAULT; }
        #[repr(C)] #[derive(Clone, Copy)]
        struct WinSize { ws_row: u16, ws_col: u16, ws_xpixel: u16, ws_ypixel: u16 }
        let (cols, rows) = console::dimensions();
        let ws = WinSize { ws_row: rows as u16, ws_col: cols as u16, ws_xpixel: 0, ws_ypixel: 0 };
        unsafe { core::ptr::write_unaligned(arg as *mut WinSize, ws); }
        let _ = fd;
        return 0;
    }
    -ENOSYS
}

fn sys_uname(ptr: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    let mut u = UtsName::default();
    put_cstr(&mut u.sysname, b"ObsidianOS");
    put_cstr(&mut u.nodename, b"obsidian");
    put_cstr(&mut u.release, b"0.2.0-m2");
    put_cstr(&mut u.version, b"ObsidianOS M2/M3 bootstrap");
    put_cstr(&mut u.machine, b"x86_64");
    unsafe { core::ptr::write_unaligned(ptr as *mut UtsName, u); }
    0
}

fn sys_clock_gettime(_clock_id: i64, ptr: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    let ticks = crate::interrupts::idt::ticks();
    let ts = TimeSpec { tv_sec: (ticks / 100) as i64, tv_nsec: ((ticks % 100) * 10_000_000) as i64 };
    unsafe { core::ptr::write_unaligned(ptr as *mut TimeSpec, ts); }
    0
}

fn sys_pipe(ptr: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    match vfs::pipe() { Ok((r,w)) => { unsafe { core::ptr::write_unaligned(ptr as *mut i32, r); core::ptr::write_unaligned((ptr as *mut i32).add(1), w); } 0 } Err(_) => -EIO }
}

fn sys_getdents(fd: i32, ptr: usize, len: usize) -> i64 {
    if ptr == 0 || len < core::mem::size_of::<Dirent64>() { return -EINVAL; }
    vfs::getdents(fd, ptr as *mut u8, len)
}

fn sys_access(ptr: usize, len: usize) -> i64 {
    with_path(ptr, len, |path| if ramfs::resolve(vfs::cwd_node(), path).is_some() { 0 } else { -ENOENT })
}

fn sys_list(ptr: usize, len: usize) -> i64 {
    let n = core::cmp::min(len, 256);
    let path = if ptr == 0 || n == 0 { b"/".as_slice() } else { unsafe { core::slice::from_raw_parts(ptr as *const u8, n) } };
    let cwd = vfs::cwd_node();
    let Some(idx) = ramfs::resolve(cwd, path) else { return -ENOENT; };
    match ramfs::node_kind(idx) {
        ramfs::NodeKind::Dir => {
            if let Some(it) = ramfs::list_dir(idx) {
                for child in it {
                    let name = ramfs::node_name(child);
                    for &b in name { console::putc(b); }
                    if ramfs::node_kind(child) == ramfs::NodeKind::Dir { console::putc(b'/'); }
                    console::putc(b'\n');
                }
            }
            0
        }
        ramfs::NodeKind::File => { for &b in ramfs::node_name(idx) { console::putc(b); } console::putc(b'\n'); 0 }
        _ => -ENOENT,
    }
}

fn put_cstr(dst: &mut [u8], src: &[u8]) {
    let n = core::cmp::min(dst.len().saturating_sub(1), src.len());
    dst[..n].copy_from_slice(&src[..n]);
    if n < dst.len() { dst[n] = 0; }
}

// Kernel-internal convenience (used by shell) to exercise syscall path.
pub fn ksys_write(s: &str) -> i64 { dispatch(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64, 0, 0) }
pub fn ksys_mkdir(path: &str) -> i64 { dispatch(SYS_MKDIR, path.as_ptr() as u64, path.len() as u64, 0, 0, 0) }
pub fn ksys_ticks() -> i64 { dispatch(SYS_TICKS, 0, 0, 0, 0, 0) }
pub fn ksys_sbrk(inc: i64) -> i64 { dispatch(SYS_SBRK, inc as u64, 0, 0, 0, 0) }
pub fn ksys_fbinfo(ptr: usize) -> i64 { dispatch(SYS_FBINFO, ptr as u64, 0, 0, 0, 0) }

fn sys_sbrk(increment: i64) -> i64 {
    let cur = crate::mm::heap::break_ptr() as i64;
    if increment == 0 { return cur; }
    let new = cur + increment;
    let start = crate::mm::heap::heap_start() as i64;
    let end = crate::mm::heap::heap_end() as i64;
    if new < start || new > end { return -ENOMEM; }
    if !crate::mm::heap::set_break(new as usize) { return -ENOMEM; }
    cur
}

fn sys_fbinfo(ptr: usize) -> i64 {
    if ptr == 0 { return -EFAULT; }
    let Some(fb) = crate::framebuffer::info() else { return -ENODEV; };
    let info = FbInfo { addr: fb.addr, pitch: fb.pitch, width: fb.width, height: fb.height, bpp: fb.bpp, _pad: [0; 3] };
    unsafe { core::ptr::write_unaligned(ptr as *mut FbInfo, info); }
    0
}
