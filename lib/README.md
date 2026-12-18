# libobsidian

Core ObsidianOS library (C + Rust ABI stubs).

Current (M2/M3 bootstrap):
- Syscall numbers and basic C inline wrappers: `lib/obsidian.h`
- Rust no_std syscall wrappers: `lib/libobsidian/src/lib.rs`
- Kernel installs matching headers into ramfs via `koblem install libobsidian`

Next:
- Process/exec/spawn, file descriptors, memory map, IPC, windowing API
- Userland runtime startup (`_start`) + argv/env
- Stable ABI for `koblem`, shell, and coreutils
