# Obsidian shell (userland)

This is the userland shell source for Obsidian OS.

Status (M2/M3 bootstrap):
- Source lives here (`userland/shell/main.rs`).
- The running shell is currently bootstrapped in-kernel (`kernel/src/shell.rs`) until the ELF loader + process syscalls are complete.
- Commands are being migrated to userland/coreutils and libobsidian syscalls.

Planned:
- prompt + line editing
- PATH lookup via VFS
- spawn/exec userland binaries
- pipes/redirection
