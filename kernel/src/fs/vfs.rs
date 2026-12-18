// Minimal VFS/fd layer (bootstrap).
// Backed by ramfs + console + pipes. Enough to shape POSIX-like syscalls for userland/libc work.

use crate::console;
use crate::fs::ramfs;

pub const O_READ: u32 = 0;
pub const O_WRITE: u32 = 1;
pub const O_RDWR: u32 = 2;
pub const O_CREAT: u32 = 0x40;
pub const O_TRUNC: u32 = 0x200;
pub const O_APPEND: u32 = 0x400;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FdKind { None, ConsoleIn, ConsoleOut, File, Dir, PipeRead, PipeWrite }

#[derive(Clone, Copy)]
pub struct Fd {
    pub used: bool,
    pub kind: FdKind,
    pub flags: u32,
    pub node: usize,
    pub offset: usize,
    pub pipe: usize,
}

impl Fd { const fn empty() -> Self { Self { used:false, kind:FdKind::None, flags:0, node:0, offset:0, pipe:usize::MAX } } }

const MAX_FDS: usize = 64;
const MAX_PIPES: usize = 8;
const PIPE_CAP: usize = 1024;

#[derive(Clone, Copy)]
struct Pipe { used: bool, buf: [u8; PIPE_CAP], head: usize, tail: usize, len: usize, read_refs: u8, write_refs: u8 }
impl Pipe { const fn empty() -> Self { Self { used:false, buf:[0;PIPE_CAP], head:0, tail:0, len:0, read_refs:0, write_refs:0 } } }

static mut FDS: [Fd; MAX_FDS] = [Fd::empty(); MAX_FDS];
static mut PIPES: [Pipe; MAX_PIPES] = [Pipe::empty(); MAX_PIPES];
static mut CWD_NODE: usize = 0;
static mut INIT: bool = false;

pub fn init() {
    unsafe {
        if INIT { return; }
        FDS = [Fd::empty(); MAX_FDS];
        PIPES = [Pipe::empty(); MAX_PIPES];
        CWD_NODE = ramfs::root();
        // stdio
        FDS[0] = Fd { used:true, kind:FdKind::ConsoleIn, flags:O_READ, node:0, offset:0, pipe:usize::MAX };
        FDS[1] = Fd { used:true, kind:FdKind::ConsoleOut, flags:O_WRITE, node:0, offset:0, pipe:usize::MAX };
        FDS[2] = Fd { used:true, kind:FdKind::ConsoleOut, flags:O_WRITE, node:0, offset:0, pipe:usize::MAX };
        INIT = true;
    }
}

pub fn cwd_node() -> usize { unsafe { CWD_NODE } }
pub fn set_cwd_node(n: usize) { unsafe { CWD_NODE = n; } }

fn alloc_fd(fd: Fd) -> Option<i32> {
    unsafe { for i in 0..MAX_FDS { if !FDS[i].used { FDS[i] = fd; return Some(i as i32); } } }
    None
}

fn get_fd(fd: i32) -> Option<&'static mut Fd> {
    if fd < 0 { return None; }
    let i = fd as usize;
    unsafe { if i >= MAX_FDS || !FDS[i].used { return None; } Some(&mut FDS[i]) }
}

pub fn open(path: &[u8], flags: u32) -> i64 {
    let cwd = cwd_node();
    let node_opt = ramfs::resolve(cwd, path);
    let node = match node_opt {
        Some(n) => {
            if (flags & O_TRUNC) != 0 && ramfs::node_kind(n) == ramfs::NodeKind::File { let _ = ramfs::write_file(n, &[]); }
            n
        }
        None => {
            if (flags & O_CREAT) == 0 { return -2; }
            match ramfs::write_path(cwd, path, &[]) { Ok(n) => n, Err(_) => return -5 }
        }
    };
    let kind = match ramfs::node_kind(node) { ramfs::NodeKind::Dir => FdKind::Dir, ramfs::NodeKind::File => FdKind::File, _ => return -2 };
    let fd = Fd { used:true, kind, flags, node, offset:0, pipe:usize::MAX };
    alloc_fd(fd).map(|v| v as i64).unwrap_or(-24)
}

pub fn close(fd: i32) -> Result<(), ()> {
    let Some(f) = get_fd(fd) else { return Err(()); };
    unsafe {
        match f.kind {
            FdKind::PipeRead => dec_pipe_read(f.pipe),
            FdKind::PipeWrite => dec_pipe_write(f.pipe),
            _ => {}
        }
        let i = fd as usize;
        FDS[i] = Fd::empty();
    }
    Ok(())
}

pub fn read(fd: i32, out: &mut [u8]) -> i64 {
    let Some(f) = get_fd(fd) else { return -9; };
    match f.kind {
        FdKind::ConsoleIn => {
            // nonblocking-ish: read what's available (keyboard first, then serial)
            let mut n = 0usize;
            while n < out.len() {
                if let Some(ch) = crate::drivers::keyboard::pop_char() { out[n]=ch; n+=1; continue; }
                if let Some(b) = crate::drivers::serial::try_read_byte() { out[n]=normalize_nl(b); n+=1; continue; }
                break;
            }
            n as i64
        }
        FdKind::File => {
            let Some(data) = ramfs::read_file(f.node) else { return -5; };
            if f.offset >= data.len() { return 0; }
            let n = core::cmp::min(out.len(), data.len() - f.offset);
            out[..n].copy_from_slice(&data[f.offset..f.offset+n]);
            f.offset += n;
            n as i64
        }
        FdKind::PipeRead => pipe_read(f.pipe, out),
        _ => -9,
    }
}

pub fn write(fd: i32, buf: &[u8]) -> i64 {
    let Some(f) = get_fd(fd) else { return -9; };
    match f.kind {
        FdKind::ConsoleOut | FdKind::ConsoleIn => { for &b in buf { console::putc(b); } buf.len() as i64 }
        FdKind::File => {
            // simple append/write-at-offset in ramfs buffer
            let mut tmp = [0u8; 1024];
            let existing = ramfs::read_file(f.node).unwrap_or(&[]);
            let end = core::cmp::max(existing.len(), f.offset + buf.len());
            if end > tmp.len() { return -28; } // ENOSPC-ish
            tmp[..existing.len()].copy_from_slice(existing);
            tmp[f.offset..f.offset+buf.len()].copy_from_slice(buf);
            if ramfs::write_file(f.node, &tmp[..end]).is_err() { return -5; }
            f.offset += buf.len();
            f.offset as i64
        }
        FdKind::PipeWrite => pipe_write(f.pipe, buf),
        _ => -9,
    }
}

pub fn lseek(fd: i32, off: i64, whence: i32) -> Result<usize, ()> {
    let Some(f) = get_fd(fd) else { return Err(()); };
    if f.kind != FdKind::File { return Err(()); }
    let size = ramfs::file_size(f.node) as i64;
    let base = match whence { 0 => 0i64, 1 => f.offset as i64, 2 => size, _ => return Err(()) };
    let new = base + off;
    if new < 0 { return Err(()); }
    f.offset = new as usize;
    Ok(f.offset)
}

pub fn fd_node(fd: i32) -> Option<usize> { get_fd(fd).map(|f| f.node) }
pub fn fd_kind(fd: i32) -> Option<FdKind> { get_fd(fd).map(|f| f.kind) }

pub fn pipe() -> Result<(i32,i32), ()> {
    unsafe {
        let mut pi = None;
        for i in 0..MAX_PIPES { if !PIPES[i].used { pi = Some(i); break; } }
        let pi = pi.ok_or(())?;
        PIPES[pi] = Pipe { used:true, buf:[0;PIPE_CAP], head:0, tail:0, len:0, read_refs:1, write_refs:1 };
        let r = alloc_fd(Fd { used:true, kind:FdKind::PipeRead, flags:O_READ, node:0, offset:0, pipe:pi }).ok_or(())?;
        let w = match alloc_fd(Fd { used:true, kind:FdKind::PipeWrite, flags:O_WRITE, node:0, offset:0, pipe:pi }) { Some(v) => v, None => { let _ = close(r); PIPES[pi]=Pipe::empty(); return Err(()); } };
        Ok((r,w))
    }
}

pub fn dup2(oldfd: i32, newfd: i32) -> Result<i32, ()> {
    if oldfd < 0 || newfd < 0 { return Err(()); }
    if oldfd == newfd { return Ok(newfd); }
    let oldi = oldfd as usize; let newi = newfd as usize;
    unsafe {
        if oldi >= MAX_FDS || !FDS[oldi].used || newi >= MAX_FDS { return Err(()); }
        if FDS[newi].used { let _ = close(newfd); }
        FDS[newi] = FDS[oldi];
        match FDS[newi].kind { FdKind::PipeRead => if FDS[newi].pipe < MAX_PIPES { PIPES[FDS[newi].pipe].read_refs = PIPES[FDS[newi].pipe].read_refs.saturating_add(1); }, FdKind::PipeWrite => if FDS[newi].pipe < MAX_PIPES { PIPES[FDS[newi].pipe].write_refs = PIPES[FDS[newi].pipe].write_refs.saturating_add(1); }, _ => {} }
        Ok(newfd)
    }
}

fn dec_pipe_read(pi: usize) { unsafe { if pi>=MAX_PIPES || !PIPES[pi].used { return; } if PIPES[pi].read_refs>0 { PIPES[pi].read_refs-=1; } if PIPES[pi].read_refs==0 && PIPES[pi].write_refs==0 { PIPES[pi]=Pipe::empty(); } } }
fn dec_pipe_write(pi: usize) { unsafe { if pi>=MAX_PIPES || !PIPES[pi].used { return; } if PIPES[pi].write_refs>0 { PIPES[pi].write_refs-=1; } if PIPES[pi].read_refs==0 && PIPES[pi].write_refs==0 { PIPES[pi]=Pipe::empty(); } } }

fn pipe_read(pi: usize, out: &mut [u8]) -> i64 {
    unsafe {
        if pi>=MAX_PIPES || !PIPES[pi].used { return -9; }
        let p = &mut PIPES[pi];
        let mut n=0usize; while n<out.len() && p.len>0 { out[n]=p.buf[p.tail]; p.tail=(p.tail+1)%PIPE_CAP; p.len-=1; n+=1; }
        n as i64
    }
}
fn pipe_write(pi: usize, buf: &[u8]) -> i64 {
    unsafe {
        if pi>=MAX_PIPES || !PIPES[pi].used { return -9; }
        let p = &mut PIPES[pi]; if p.read_refs==0 { return -32; } // EPIPE-ish
        let mut n=0usize; while n<buf.len() && p.len<PIPE_CAP { p.buf[p.head]=buf[n]; p.head=(p.head+1)%PIPE_CAP; p.len+=1; n+=1; }
        n as i64
    }
}

pub fn getdents(fd: i32, out_ptr: *mut u8, out_len: usize) -> i64 {
    let Some(f) = get_fd(fd) else { return -9; };
    if f.kind != FdKind::Dir { return -20; }
    let Some(it) = ramfs::list_dir(f.node) else { return -20; };
    let mut entries: [usize; 16] = [usize::MAX; 16];
    let mut count = 0usize;
    for e in it { if count < entries.len() { entries[count]=e; count+=1; } }
    if f.offset >= count { return 0; }
    let idx = entries[f.offset];
    let name = ramfs::node_name(idx);
    let reclen = core::mem::size_of::<crate::syscall::Dirent64>();
    if out_len < reclen { return -22; }
    let mut d = crate::syscall::Dirent64::default();
    d.d_ino = idx as u64;
    d.d_type = match ramfs::node_kind(idx) { ramfs::NodeKind::Dir => 2, ramfs::NodeKind::File => 1, _ => 0 };
    let n = core::cmp::min(name.len(), d.name.len());
    d.name[..n].copy_from_slice(&name[..n]);
    d.name_len = n as u8;
    unsafe { core::ptr::write_unaligned(out_ptr as *mut crate::syscall::Dirent64, d); }
    f.offset += 1;
    reclen as i64
}

fn normalize_nl(b: u8) -> u8 { if b == b'\r' { b'\n' } else { b } }
