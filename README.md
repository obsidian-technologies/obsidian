![Obsidian OS preview](example.png)

# Obsidian OS

A operating system built with Rust and C for simple usage.

## Vision
Obsidian OS is a modular hobby/research OS with:
- GRUB (Multiboot2) boot and linear framebuffer graphics
- A Rust/C kernel (memory, interrupts, scheduler, syscalls, VFS)
- `libobsidian` shared core library
- Userland shell, `omake`, and `koblem` package manager
- A themeable window manager and desktop environment (Windows-like and Linux-like themes)
- Bootable ISO output for QEMU and real hardware

## Repository Layout
- `boot/` — GRUB config, Multiboot2 header, assembly stubs, linker scripts
- `kernel/` — kernel core (`arch/`, `mm/`, `interrupts/`, `sched/`, `syscall/`, `fs/`, `drivers/`)
- `lib/` — `libobsidian` shared C/Rust library
- `userland/` — shell, coreutils (`omake`), `koblem` package manager
- `gui/` — framebuffer, input, compositor, window manager, desktop environment
- `themes/` — Windows-like and Linux-like theme assets/config
- `pkg/` — package definitions and local repository metadata
- `tools/` — Windows PowerShell build/ISO/run scripts
- `iso/` — ISO staging tree
- `docs/` — architecture, ABI notes, roadmap

## Status
1. Currently in development adding syscalls, sysroot more ports and the Openmature W1 window manager.

## Build (Windows, native)
See `docs/build-windows.md` for tool prerequisites and commands.

Quick start (after prerequisites):
```powershell
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
```


