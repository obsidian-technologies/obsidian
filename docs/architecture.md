# Obsidian OS - Architecture (Milestone 1)

## M1 Scope
- Multi-folder repository layout
- Windows-native build (`tools/*.ps1`)
- GRUB Multiboot2 boot
- 32-bit entry stub -> long mode (x86_64) trampoline
- Rust kernel entry + C support module (FFI boundary demonstrated)
- Linear framebuffer console (text) and basic 2D drawing primitives
- Bootable ISO packaging for QEMU/real hardware

## Boot Flow
1. GRUB loads `boot/obsidian-kernel.elf` via Multiboot2.
2. GRUB provides a framebuffer tag (linear framebuffer) and boot info pointer.
3. `boot/arch/x86_64/boot.asm` (NASM) is the Multiboot2 entry:
   - validates Multiboot2 magic
   - sets up a temporary stack
   - builds minimal identity-mapped page tables (first 1 GiB using 2MiB pages)
   - enables PAE, long mode (EFER.LME), paging
   - jumps to 64-bit code
4. 64-bit stub calls `kmain(mb_info_ptr)` (Rust, `extern "C"`).
5. Rust kernel parses Multiboot2 tags, initializes framebuffer console, draws a boot banner, and enters halt loop.

## Language / ABI Split
- **ASM (NASM)**: boot and CPU mode transition (must be exact).
- **Rust (`no_std`)**: kernel core, framebuffer console, drawing, panic handler.
- **C (freestanding)**: low-level utility module compiled with clang targeting `x86_64-unknown-none`, linked into kernel. Demonstrates explicit C ABI boundary (`obsidian_c_*` functions).

This split is intentional: Rust for safety/structure, C for predictable ABI and hardware-facing utilities where needed.

## Memory Model (M1)
- Higher-half not used yet (identity map for boot simplicity).
- No heap allocator yet (M2).
- Static BSS stack in boot stub.

## Framebuffer
- GRUB provides framebuffer address, pitch, width, height, bpp.
- Kernel supports 32bpp RGB/BGR framebuffer drawing primitives:
  - put_pixel, fill_rect, clear
  - 8x16 bitmap font text console with cursor/scroll
- If framebuffer tag missing, kernel writes error to VGA text buffer (0xB8000) and halts.

## Build/Link
- Rust kernel compiled as staticlib for `x86_64-unknown-none` (custom target JSON).
- C code compiled with `clang --target=x86_64-unknown-none -ffreestanding`.
- NASM assembles boot stub to ELF64 object.
- `ld.lld` links all objects with `boot/linker.ld` into a single ELF64 kernel.

## Safety/Correctness Notes
- No Rust `static mut` references; use `core::ptr` and `spin::Mutex`-style minimal locking (or single-core critical sections).
- `unsafe` confined to: port I/O, framebuffer MMIO writes, Multiboot parsing, assembly entry.
- All FFI functions use `extern "C"` and fixed-width types.
- Panic handler halts CPU.

## Next Milestones
- M2: PMM/VMM/heap, IDT/PIC/APIC, timer, scheduler, syscalls, VFS, shell + `omake`
- M3: `libobsidian`, userland loader, `koblem` package manager
- M4: input, compositor/WM, DE, themes
