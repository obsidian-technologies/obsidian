#![no_std]

// libobsidian (M2/M3 bootstrap)
// Provides syscall numbers and raw int 0x80 wrappers for userland programs.

pub const SYS_WRITE: u64 = 0;
pub const SYS_EXIT: u64 = 1;
pub const SYS_GETPID: u64 = 2;
pub const SYS_MKDIR: u64 = 3;
pub const SYS_LIST: u64 = 4;
pub const SYS_TICKS: u64 = 5;
pub const SYS_SBRK: u64 = 6;
pub const SYS_FBINFO: u64 = 7;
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
pub const SYS_GETDENTS: u64 = 34;
pub const SYS_ACCESS: u64 = 35;

pub const O_READ: u32 = 0;
pub const O_WRITE: u32 = 1;
pub const O_RDWR: u32 = 2;
pub const O_CREAT: u32 = 0x40;
pub const O_TRUNC: u32 = 0x200;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FbInfo {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub _pad: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Stat { pub st_kind: u16, pub st_mode: u16, pub st_size: u64, pub st_ino: u64 }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct UtsName {
    pub sysname: [u8; 32], pub nodename: [u8; 32], pub release: [u8; 32], pub version: [u8; 32], pub machine: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct TimeSpec { pub tv_sec: i64, pub tv_nsec: i64 }

#[inline(always)]
pub unsafe fn syscall6(n: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> i64 {
    let ret: i64;
    core::arch::asm!(
        "int 0x80",
        inlateout("rax") n as i64 => ret,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        in("r10") a4,
        in("r8") a5,
        in("r9") a6,
        options(nostack)
    );
    ret
}

pub mod sys {
    use super::*;

    pub fn write(fd: i64, buf: &[u8]) -> i64 { unsafe { syscall6(SYS_WRITE, fd as u64, buf.as_ptr() as u64, buf.len() as u64, 0, 0, 0) } }
    pub fn read(fd: i64, buf: &mut [u8]) -> i64 { unsafe { syscall6(SYS_READ, fd as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0) } }
    pub fn open(path: &[u8], flags: u32) -> i64 { unsafe { syscall6(SYS_OPEN, path.as_ptr() as u64, path.len() as u64, flags as u64, 0, 0, 0) } }
    pub fn close(fd: i64) -> i64 { unsafe { syscall6(SYS_CLOSE, fd as u64, 0, 0, 0, 0, 0) } }
    pub fn lseek(fd: i64, off: i64, whence: i32) -> i64 { unsafe { syscall6(SYS_LSEEK, fd as u64, off as u64, whence as u64, 0, 0, 0) } }
    pub fn exit(code: i64) -> i64 { unsafe { syscall6(SYS_EXIT, code as u64, 0, 0, 0, 0, 0) } }
    pub fn getpid() -> i64 { unsafe { syscall6(SYS_GETPID, 0, 0, 0, 0, 0, 0) } }
    pub fn mkdir(path: &[u8]) -> i64 { unsafe { syscall6(SYS_MKDIR, path.as_ptr() as u64, path.len() as u64, 0, 0, 0, 0) } }
    pub fn unlink(path: &[u8]) -> i64 { unsafe { syscall6(SYS_UNLINK, path.as_ptr() as u64, path.len() as u64, 0, 0, 0, 0) } }
    pub fn rename(old: &[u8], new: &[u8]) -> i64 { unsafe { syscall6(SYS_RENAME, old.as_ptr() as u64, old.len() as u64, new.as_ptr() as u64, new.len() as u64, 0, 0) } }
    pub fn stat(path: &[u8], out: &mut Stat) -> i64 { unsafe { syscall6(SYS_STAT, path.as_ptr() as u64, path.len() as u64, out as *mut _ as u64, 0, 0, 0) } }
    pub fn fstat(fd: i64, out: &mut Stat) -> i64 { unsafe { syscall6(SYS_FSTAT, fd as u64, out as *mut _ as u64, 0, 0, 0, 0) } }
    pub fn getcwd(buf: &mut [u8]) -> i64 { unsafe { syscall6(SYS_GETCWD, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0, 0) } }
    pub fn chdir(path: &[u8]) -> i64 { unsafe { syscall6(SYS_CHDIR, path.as_ptr() as u64, path.len() as u64, 0, 0, 0, 0) } }
    pub fn ioctl(fd: i64, req: u64, arg: u64) -> i64 { unsafe { syscall6(SYS_IOCTL, fd as u64, req, arg, 0, 0, 0) } }
    pub fn uname(out: &mut UtsName) -> i64 { unsafe { syscall6(SYS_UNAME, out as *mut _ as u64, 0, 0, 0, 0, 0) } }
    pub fn clock_gettime(clock_id: i64, out: &mut TimeSpec) -> i64 { unsafe { syscall6(SYS_CLOCK_GETTIME, clock_id as u64, out as *mut _ as u64, 0, 0, 0, 0) } }
    pub fn list(path: &[u8]) -> i64 { unsafe { syscall6(SYS_LIST, path.as_ptr() as u64, path.len() as u64, 0, 0, 0, 0) } }
    pub fn ticks() -> i64 { unsafe { syscall6(SYS_TICKS, 0, 0, 0, 0, 0, 0) } }
    pub fn sbrk(inc: i64) -> i64 { unsafe { syscall6(SYS_SBRK, inc as u64, 0, 0, 0, 0, 0) } }
    pub fn fbinfo(out: &mut FbInfo) -> i64 { unsafe { syscall6(SYS_FBINFO, out as *mut _ as u64, 0, 0, 0, 0, 0) } }
    pub fn yield_cpu() { unsafe { core::arch::asm!("pause", options(nomem, nostack, preserves_flags)); } }
}
