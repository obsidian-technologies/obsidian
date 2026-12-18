# Phase 1 Readiness Audit (Obsidian OS)

Date: 2026-03 (local workspace audit)
Scope inspected: `kernel/src/syscall`, `kernel/src/interrupts/idt.rs`, `kernel/src/sched`, `kernel/src/fs/ramfs.rs`, `kernel/src/mm`, `kernel/src/arch/x86_64`, `boot/arch/x86_64/boot.asm`, `lib/obsidian.h`, `userland/*`.

## Current ABI / runtime baseline

- Syscall entry: `int 0x80` (IDT vector `0x80`, DPL3 gate) -> `crate::syscall::dispatch`.
- Register ABI (draft): `rax=syscall`, args in `rdi,rsi,rdx,r10,r8,r9`, return in `rax`.
- Process model: no user processes, no ELF loader, no ring3 transition, no per-process address spaces.
- Scheduler: cooperative kernel-task accounting only (no preemptive context switching).
- Memory: identity-mapped first 4GiB at boot; PMM bitmap (first 512MiB tracked); kernel bump heap (1MiB) + `sbrk` shim.
- FS: in-memory ramfs only (fixed node table, no fd table, no permissions/timestamps/inodes/rename/unlink).
- Networking/TTY: none (no sockets/DNS/TCP/IP, no tty/ioctl termios layer).

## Requested syscall/primitive status

Legend: `Present` = usable now, `Partial` = exists but non-POSIX/incomplete, `Missing` = not implemented.

### Process & IPC
| Primitive | Status | Notes |
|---|---|---|
| fork / posix_spawn | Missing | No process table, no user address space duplication/COW, no spawn image loader. |
| execve | Missing | No ELF loader, no argv/env user stack setup. |
| waitpid | Missing | No parent/child process lifecycle. |
| pipe | Missing | No FD subsystem / pipe objects. |
| dup2 | Missing | No FD subsystem. |
| exit | Partial | `SYS_EXIT` exists but halts kernel globally (not process exit code path). |
| getpid | Partial | Returns constant `1`. |
| signals | Missing | No signal delivery, masks, handlers, or default actions. |

### Filesystem & memory
| Primitive | Status | Notes |
|---|---|---|
| open | Missing | No FD table / file handles. |
| read | Missing | `SYS_LIST` exists as debug console listing only. |
| write | Partial | Console sink only; fd ignored; no errno/VFS file writes. |
| close | Missing | No FD table. |
| lseek | Missing | No file offsets. |
| stat/fstat/lstat | Missing | Ramfs metadata exists internally but no syscall/API. |
| mkdir | Partial | Ramfs `mkdir_p` exposed; no mode/errno/POSIX semantics. |
| unlink | Missing | Ramfs has no deletion. |
| rename (atomic) | Missing | Required for `.git/index.lock` semantics. |
| getcwd | Missing | Shell tracks cwd in-kernel only. |
| chdir | Missing | No per-process cwd. |
| mmap/munmap | Missing | Only kernel heap `sbrk` shim (`SYS_SBRK`). |
| statvfs | Missing | No mount/VFS capacity reporting. |

### Terminal & system info
| Primitive | Status | Notes |
|---|---|---|
| ioctl(TIOCGWINSZ) | Missing | No tty device model/ioctl dispatcher. |
| uname | Missing | No utsname struct/syscall. |
| clock_gettime | Missing | PIT ticks exist (`SYS_TICKS`) but no POSIX clock IDs/timespec ABI. |

### Networking (for git clone https://)
| Primitive | Status | Notes |
|---|---|---|
| socket/connect/send/recv/setsockopt | Missing | No network stack / NIC drivers. |
| poll/select | Missing | No fd pollability/event subsystem. |
| DNS resolution | Missing | No resolver / UDP/TCP DNS client. |

## Existing syscall table (current)
- `0 SYS_WRITE` (partial)
- `1 SYS_EXIT` (partial/global halt)
- `2 SYS_GETPID` (stub constant)
- `3 SYS_MKDIR` (partial)
- `4 SYS_LIST` (non-POSIX debug)
- `5 SYS_TICKS` (non-POSIX debug)
- `6 SYS_SBRK` (bootstrap kernel heap shim)
- `7 SYS_FBINFO` (non-POSIX debug)

## Blockers before real ports (fastfetch/git)

### Must-have kernel foundations
- ELF64 loader + user-mode process creation (ring3, user stack, argv/env).
- Per-process VM (page tables, user mappings, anonymous mmap/brk, fault handling).
- Per-process kernel objects: PID table, cwd, fd table, file objects, signals, exit/wait.
- VFS + fd syscalls with errno semantics (`open/read/write/close/lseek/stat/fstat/mkdir/unlink/rename`).
- Time/sysinfo (`clock_gettime`, `uname`, `gettimeofday`/ticks conversion).

### Must-have for fastfetch specifically
- `uname`, `/proc`-style or sysinfo syscalls, `clock_gettime`/uptime source, terminal size (`ioctl TIOCGWINSZ`), basic stdio + filesystem reads.

### Must-have for git clone https
- Everything above + pipes/dup2/spawn/wait/signals/poll.
- TCP/IP stack, DNS resolver, nonblocking sockets/poll/select.
- TLS + crypto path (via ported openssl/libressl + entropy source) and CA cert storage.

## Implementation order (this repo)
1. Stabilize syscall IDs/errno ABI and add ENOSYS stubs for all Phase 1 names.
2. Add process/fd/ELF/VFS skeleton modules and real `exit/getpid/write` semantics for user processes.
3. Implement ramfs-backed fd syscalls (`open/read/write/close/lseek/stat/fstat/mkdir/unlink/rename/getcwd/chdir`).
4. Add `mmap/munmap/brk`, `clock_gettime`, `uname`, `ioctl(TIOCGWINSZ)`.
5. Add `spawn/execve/waitpid/pipe/dup2/poll/signals`.
6. Add networking stack + sockets + DNS, then port zlib/openssl/curl/git.
