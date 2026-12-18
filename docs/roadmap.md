# Obsidian OS Roadmap

## Milestone 1 - Bootable Foundation (this repo state target)
- [x] Real multi-folder OS layout
- [x] Windows-native PowerShell build scripts
- [x] GRUB Multiboot2 boot path
- [x] x86_64 long-mode entry stub
- [x] Rust kernel + C ABI helper linked together
- [x] Linear framebuffer console + basic drawing
- [x] Bootable ISO generation

## Milestone 2 - Core Kernel
- [ ] Physical memory manager (bitmap / freelist)
- [ ] Virtual memory manager (4-level paging, higher-half)
- [ ] Kernel heap allocator
- [ ] GDT/TSS/IDT, exceptions, IRQs
- [ ] Timer + preemptive scheduler
- [ ] Syscall interface
- [ ] VFS + ramfs/initramfs
- [ ] Shell command: `omake <path>`

## Milestone 3 - Userland & Packages
- [ ] `libobsidian` (Rust + C API)
- [ ] ELF userland loader / process model
- [ ] Coreutils in userland
- [ ] `koblem` package manager (`sudo koblem install -P fastfetch`)

## Milestone 4 - GUI / DE
- [ ] Keyboard/mouse drivers
- [ ] Compositor + window manager
- [ ] Desktop environment (taskbar/panel/launcher)
- [ ] Switchable Windows-like and Linux-like themes
- [ ] Polished ISO
