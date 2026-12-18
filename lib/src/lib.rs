//! libobsidian (bootstrap stub)
//! Real syscall wrappers will land when userland ABI is finalized.

#![no_std]

pub const SYS_WRITE: u64 = 0;
pub const SYS_EXIT: u64 = 1;
pub const SYS_GETPID: u64 = 2;
pub const SYS_MKDIR: u64 = 3;
pub const SYS_LIST: u64 = 4;
pub const SYS_TICKS: u64 = 5;
pub const SYS_SBRK: u64 = 6;
pub const SYS_FBINFO: u64 = 7;
