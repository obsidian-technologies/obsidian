# Obsidian OS

A long-term, multi-phase operating system written in **Rust and C**, built natively on **Windows**.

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

## Milestones
1. **M1 (current target):** Multi-folder repo, Windows-native Rust/C toolchain, GRUB boot, linear framebuffer console/drawing, bootable ISO.
2. **M2:** PMM/VMM, heap, interrupts, scheduler, syscalls, VFS, shell with `omake`.
3. **M3:** `libobsidian`, userland execution, `koblem` (`sudo koblem install -P <package>`).
4. **M4:** Input, compositor/WM, themeable Windows/Linux-like DE, full ISO.

## Build (Windows, native)
See `docs/build-windows.md` for tool prerequisites and commands.

Quick start (after prerequisites):
```powershell
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
```

## Status
Milestone 1 scaffold in progress. This repository is intentionally structured as a real multi-folder OS codebase from day one.
