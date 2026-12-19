# Obsidian OS Roadmap

Legend: `[x]` done, `[~]` in progress / partially working, `[ ]` not started.

M1–M3 bootstrap is validated end-to-end in QEMU (boot checklist → shell → installed port ELFs). M4 is **in progress** and its items are deliberately marked as foundations, not finished features. See [ports status](ports/PORTS_STATUS.md) and [installation](installation.md).

## Milestone 1 — Bootable foundation — `[x]` done

- [x] Real multi-folder OS layout (`boot/`, `kernel/`, `lib/`, `userland/`, `gui/`, `themes/`, `pkg/`, `tools/`, `iso/`, `docs/`)
- [x] Windows-native PowerShell build scripts
- [x] GRUB Multiboot2 boot path + bootable ISO generation
- [x] NASM 32→64-bit long-mode entry stub
- [x] Rust kernel + freestanding C ABI helper linked together
- [x] Linear framebuffer console + basic drawing

## Milestone 2 — Core kernel — `[x]` done (bootstrap scope)

- [x] Physical memory manager (bitmap/free-page tracking)
- [x] Kernel heap (1 MiB bump allocator + `sbrk`)
- [x] Bootstrap paging from the long-mode stub (identity mapping; user bit fixed on upper-level tables so ring3 works)
- [~] Higher-half 4-level virtual memory manager — still WIP; not required for the current ring3 ELF model
- [x] GDT/IDT, exceptions, PIC remap, PIT timer (100 Hz)
- [x] PS/2 keyboard (IRQ1 + serial fallback) and serial console input
- [x] Ramfs/VFS seed (`/ /home /tmp /etc /bin /var /pkg /usr`)
- [x] Cooperative round-robin scheduler (kernel tasks)
- [x] `int 0x80` syscall ABI (`write/exit/getpid/mkdir/list/ticks/sbrk/fbinfo` + POSIX-shaped surface)
- [x] `omake <path>` shell command (mkdir -p style)
- [x] Scrolling boot checklist with `[OK]/[FAIL]` per driver/service before the shell

## Milestone 3 — Userland & packages — `[x]` done/validated

- [x] `libobsidian` C/Rust ABI headers and minimal libc + crt0 built by `tools/build-userland.ps1`
- [x] ELF64 static loader, ring3 processes, argv/env, per-process execution path (IF restored on `int 0x80` return to kernel mode)
- [x] Kernel bootstrap shell/coreutils sources; `exec /bin/<binary>` works
- [x] `koblem` package manager source of truth in `pkg/src/koblem.rs`, compiled into the kernel
- [x] `koblem install -P <name>` writes embedded host-built ELFs into ramfs; all five ports install and execute in QEMU
- [x] Automated validation: `tools/test-qemu.ps1` drives install + exec of every port ELF end-to-end (zlib round-trip passes)
- [x] `.kb` source-package manifests (`pkg/packages/*.kb`) + `tools/koblem-source.ps1` host fetch/build/stage workflow
- [ ] Standalone koblem ELF runtime (koblem still runs from kernel-bootstrap code)
- [ ] Real upstream fastfetch / OpenSSL / curl / git binaries (current binaries are native bootstrap frontends/ABI probes; only zlib uses upstream source)
- [ ] Full POSIX libc, `fork/execve/wait`, real fd/process semantics (current runtime is intentionally minimal)

## Milestone 4 — GUI / DE / devices — `[~]` in progress

Input and devices:

- [x] PS/2 keyboard driver (IRQ1 buffer + serial fallback)
- [x] PS/2 mouse / IRQ12 packet decoder (3-byte relative packets, button state, boot-tested)
- [x] Real PCI configuration-space enumeration (`0xCF8/0xCFC`, vendor/device/class table, boot-tested)

Desktop and graphics:

- [x] Framebuffer window manager: top panel, dock, draggable/focusable windows, close buttons, software cursor
- [x] Minimal desktop environment: panel/launcher/dock plus Welcome, System and Ports windows (`desktop`/`wm` shell command)
- [x] Switchable dark/light themes (`themes/*.theme`, F4 in the desktop)
- [~] Polished/final M4 ISO validation (headless boot + desktop launch/exit is covered by `tools/test-qemu.ps1`)

Networking (discovery only — do not read as a network stack):

- [x] PCI NIC/Wi-Fi device discovery over the real PCI table (`net`, `netstat`; class 0x02 detection)
- [ ] Real TCP/IP, sockets, DNS, TLS
- [ ] 802.11 association, firmware loading, or Wi-Fi support

## Non-goals / explicit exclusions for M4

No claim of working TCP/IP, sockets, DNS, TLS, 802.11 association, firmware loading, or Wi-Fi. `curl-info` and `git-lite` are bootstrap probes; network clone/HTTPS is pending. See [ports status](ports/PORTS_STATUS.md).
