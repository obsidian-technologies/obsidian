# ObsidianOS Porting Notes

## Phase 1 (audit result)
See `docs/ports/phase1-audit.md`.
Current state: only bootstrap syscalls (`write/exit/getpid/mkdir/list/ticks/sbrk/fbinfo`) plus newly-added partial POSIX-shaped scaffolds (`open/read/close/lseek/stat/fstat/unlink/rename/getcwd/chdir/ioctl/uname/clock_gettime/pipe/dup2/getdents/access` + ENOSYS stubs for fork/exec/wait/poll/socket family). No ring3 ELF userland process loader yet.

## Phase 2 (libc/sysroot) - started (scaffold)
- `tools/sysroot.ps1` creates `$SYSROOT` layout (`usr/include`, `usr/lib`, `usr/bin`).
- `lib/obsidian.h` and `lib/libobsidian` now expose bootstrap syscall IDs/wrappers for the new ABI surface.
- **Not done yet:** actual libc (relibc/mlibc) port, `crt0.o`, headers population, errno mapping, dynamic/static runtime pieces.

## Phase 3 (cross toolchain wrapper) - started (scaffold)
- `tools/toolchain/clang-obsidian.ps1`
- `tools/toolchain/clang++-obsidian.ps1`
Both target `x86_64-unknown-none-elf` and inject `--sysroot`/include/lib flags.
- **Not done yet:** real OS target triple/ABI config, linker script for userland, runtime libs, smoke-tested hello world in Obsidian userland.

## Phase 4 (ports pipeline) - started (scaffold)
- `ports/README.md` + `ports/*/port.toml` for `zlib`, `fastfetch`, `openssl`, `curl`, `git`
- `tools/ports.ps1` lists/selects ports (no build execution yet)
- Dependency order fixed as requested.

## Immediate next implementation steps (recommended)
1. Add ELF64 loader + ring3 process exec (user stack/argv/env) and per-process fd table.
2. Implement real file descriptors backed by ramfs/devfs/pipe and wire `read/write/open/close/...` to process context.
3. Add `fork`/`posix_spawn` + `execve` + `waitpid` + `pipe/dup2/poll` + basic signals.
4. Add tty device + `ioctl(TIOCGWINSZ)`, `uname`, clock/time, `mmap/munmap/brk` semantics for userspace.
5. Build/port a libc into sysroot (relibc or mlibc) and validate a C hello world under Obsidian.
6. Add networking (NIC + TCP/IP + DNS + sockets) before `curl/git` ports.
