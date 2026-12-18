# Syscall ABI (Draft - M2+)

> Not implemented in Milestone 1. This document reserves the ABI for stability.

## Calling Convention (x86_64)
- `rax` = syscall number
- `rdi`, `rsi`, `rdx`, `r10`, `r8`, `r9` = arguments 1-6
- `rax` = return value (negative = -errno)
- `rcx`/`r11` clobbered by `syscall` instruction

## Planned Initial Syscalls
| # | Name      | Signature (C)                         |
|---|-----------|---------------------------------------|
| 0 | sys_write | `ssize_t write(int fd, const void*, size_t)` |
| 1 | sys_read  | `ssize_t read(int fd, void*, size_t)` |
| 2 | sys_open  | `int open(const char* path, int flags)` |
| 3 | sys_close | `int close(int fd)` |
| 4 | sys_mkdir | `int mkdir(const char* path)` |
| 5 | sys_exit  | `void exit(int code)` |

## C ABI / FFI Rules
- Kernel <-> C helpers: `extern "C"`, `#[no_mangle]` on Rust side.
- Fixed-width integers only (`uint32_t`, `uint64_t`, etc.).
- No Rust-specific layout types across FFI boundaries.
- Structs crossing FFI must be `#[repr(C)]` / C-packed explicitly when required.
