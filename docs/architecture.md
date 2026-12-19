# Obsidian OS Architecture

Obsidian is a single-address-space x86_64 bootstrap OS: GRUB loads a Rust/C/NASM kernel into a linear framebuffer, the kernel brings up core services, then an interactive shell launches static ring3 ELF userland programs and an M4 framebuffer desktop.

## Repository layout

- `boot/` — GRUB config, Multiboot2 header, NASM entry stub, linker script
- `kernel/` — kernel core (`arch/`, `mm/`, `interrupts/`, `sched/`, `syscall/`, `fs/`, `drivers/`), console/framebuffer, shell, process loader
- `lib/` — `libobsidian` C/Rust ABI headers and shared support
- `userland/` — minimal libc + crt0, shell/coreutils sources, koblem userland source
- `gui/` — M4 software window manager/desktop source
- `themes/` — dark/light theme definitions mirrored by the WM palette
- `pkg/` — koblem source of truth (`pkg/src/koblem.rs`) and `.kb` source manifests
- `ports/` — `port.toml` manifests and port frontend sources
- `tools/` — Windows PowerShell build/userland/ports/ISO/run/test scripts
- `iso/`, `docs/` — packaging helpers and documentation

## Boot flow

1. GRUB loads the kernel ELF via Multiboot2 with a linear framebuffer tag.
2. `boot/arch/x86_64/boot.asm` validates the magic, sets up a stack, builds identity-mapped 4-level page tables for the first 4 GiB using 2 MiB huge pages, marks upper levels user-accessible, enables PAE/long mode/paging, then jumps to 64-bit code.
3. The 64-bit stub calls Rust `kmain(mb_info_ptr)`.
4. Rust parses Multiboot2 tags, initializes the framebuffer console, and draws the scrolling `[OK]/[FAIL]` boot checklist.
5. Kernel services come up: GDT/TSS with ring3 segments, IDT/exceptions, PIC/PIT, keyboard/serial, PCI, mouse, network discovery, PMM, bump heap, ramfs/VFS, syscalls, ELF loader, scheduler, koblem, and the WM/desktop (on demand).
6. `kmain` enters the bootstrap shell; `exec`/shortcut commands run ring3 ELFs, and `desktop` enters the M4 framebuffer desktop.

## Language / ABI split

- **ASM (NASM)**: Multiboot2 entry, 32→64-bit transition, CS reload, ring3 switch and kernel-context restore.
- **Rust (`no_std`)**: kernel core, drivers, VFS/ramfs, scheduler, syscalls, ELF loader, shell, package manager, WM/desktop.
- **C (freestanding)**: low-level helpers, minimal libc/crt0, zlib core and bootstrap port frontends, linked with `ld.lld`.

FFI boundaries use `extern "C"` and `#[repr(C)]`; syscall arguments follow the `int 0x80` ABI. `int 0x80` returns to ring3 with IF restored on kernel-context restoration, which was required for stable port execution.

## Memory and execution model

- Bootstrap paging is identity-mapped; user ELFs load at `0x1000_0000` in a static 2 MiB region with a 64 KiB user stack.
- PMM tracks free 4 KiB pages; the kernel heap is a 1 MiB bump allocator with `sbrk`.
- Ramfs stores small files inline and large embedded ELFs in blob storage.
- Userland is one static ELF at a time: no per-process address spaces, `fork/wait`, mmap, or true fd/cwd isolation yet.
- Higher-half paging and a preemptive SMP scheduler remain future work.

## Framebuffer, input, and desktop

- GRUB supplies framebuffer address/pitch/width/height/bpp; the kernel implements `put_pixel`, `fill_rect`, `draw_rect`, `clear`, and an 8x16 bitmap font console with scrolling.
- PS/2 keyboard uses IRQ1 with an ASCII ring buffer plus a raw make-code queue for shortcuts; serial input is a scripted-test fallback.
- PS/2 mouse uses IRQ12 and decodes 3-byte relative packets into position/buttons.
- PCI uses config-space I/O at `0xCF8/0xCFC` to build a vendor/device/class table.
- The M4 WM draws a wallpaper, top panel, dock, draggable/focusable windows with close buttons, and a software cursor. `F2`/`F3` open windows, `F4` cycles dark/light themes, and `Esc`/`F1`/`q` returns to the shell. This is a software framebuffer desktop, not a GPU-composited display server.

## Networking

`drivers/net.rs` uses the PCI table to report Ethernet and Wi-Fi class devices. There is no packet data path, TCP/IP, sockets, DNS, TLS, 802.11 association, firmware loading, or Wi-Fi connectivity. Consequently `curl-info` and `git-lite` are bootstrap probes, not network clients.

## Packages and ports

`pkg/src/koblem.rs` is the package-manager source of truth compiled into the kernel until a standalone koblem ELF exists. `koblem install -P <name>` writes embedded host-built ELFs and dependency install records into ramfs. `.kb` manifests in `pkg/packages/` plus `tools/koblem-source.ps1` provide the host-side GitHub fetch → freestanding build → stage workflow.

Only zlib runs real upstream code. fastfetch, OpenSSL, curl, and git guest ELFs are native bootstrap frontends/probes with upstream ports pending.

## Build/link

Rust is built with nightly + `rust-src` (`-Zbuild-std`), C with clang `--target=x86_64-unknown-none-elf -ffreestanding`, NASM for assembly, and `ld.lld` with `boot/linker.ld`. The normal flow is Windows PowerShell; ISO packaging may fall back to an Arch WSL2 distro for `grub-mkrescue`.

## Safety/correctness notes

- `unsafe` is concentrated in port I/O, framebuffer MMIO writes, Multiboot parsing, assembly entry/switch code, ELF loading, and static driver state.
- Legacy static state still produces Rust 2024 `static mut` reference warnings; newer code uses volatile raw pointers where practical, but a full spin/Mutex refactor is pending.
- All FFI functions use `extern "C"` and fixed-width types; the panic handler prints a diagnostic and halts.

## Remaining work

- Higher-half VM, real heap allocator, preemptive SMP scheduling.
- Full libc/POSIX process semantics and standalone koblem ELF.
- Real upstream fastfetch/OpenSSL/curl/git ports.
- Richer desktop: windowed userland apps, a WM protocol, polish, and GPU paths.
- Network stack: Ethernet data path, TCP/IP, sockets/DNS/TLS, Wi-Fi firmware/association.
