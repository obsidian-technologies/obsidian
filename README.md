![Obsidian OS preview](example.png)

# Obsidian OS

Obsidian is a modular hobby/research operating system for x86_64, written in Rust with C ABI helpers and a NASM boot stub. It boots through GRUB (Multiboot2) into a framebuffer console and an interactive shell, with an ELF64 ring3 userland, a ramfs/VFS, a cooperative scheduler, `int 0x80` syscalls, and a `koblem` package manager.

The normal build runs **natively on Windows** in PowerShell. QEMU is used for validation; ISO packaging may fall back to an Arch WSL2 distro for `grub-mkrescue`.

> **Status:** M1–M3 bootstrap is validated end-to-end in QEMU, including five installed/executed port ELFs. M4 has working foundations — PS/2 mouse, PCI enumeration, a framebuffer WM/desktop with panel/dock/window dragging/themes, and PCI NIC/Wi-Fi discovery — but no network data path — see [docs/roadmap.md](docs/roadmap.md) and [docs/installation.md](docs/installation.md).

## Features

- **Boot:** GRUB Multiboot2, NASM 32→64-bit long-mode transition, linear framebuffer console with a scrolling `[OK]/[FAIL]` boot checklist before the shell.
- **Kernel:** Rust `no_std` core + freestanding C support linked by `ld.lld`; GDT/IDT, remapped PIC, PIT timer, PS/2 keyboard and serial input.
- **Memory/FS:** physical memory manager, 1 MiB bump heap (`sbrk`), bootstrap paging, ramfs seeded into a VFS.
- **Execution:** `int 0x80` syscall ABI, static ELF64 loader with ring3 processes, argv/env, cooperative round-robin scheduler.
- **Packages:** `koblem` package manager (`list`, `search`, `info`, `deps`, `ports`, `sync`, `install`, `install -P`, `remove`, `installed`, `status`), with host-side port fetch/build tooling.
- **Ports:** real upstream zlib 1.3.1 core plus bootstrap frontends for fastfetch/OpenSSL/curl/git (see honest status below).
- **M4 foundations:** PS/2 mouse with IRQ12 packet decoding, real PCI config-space enumeration, a software framebuffer WM/desktop (`desktop`) with panel, dock, draggable windows and switchable dark/light themes, plus PCI NIC/Wi-Fi discovery scaffolding.
- **Packages from source:** `.kb` source manifests plus `tools/koblem-source.ps1` fetch/build/stage GitHub sources into freestanding Obsidian ELFs.
- **Tooling:** Windows PowerShell scripts for build, userland/ports, ISO, QEMU run, and an automated QEMU port/UI test.

## Quick start (Windows)

Prerequisites: rustup nightly + `rust-src`, clang/`ld.lld`, NASM, QEMU, and `grub-mkrescue`/xorriso (or an Arch WSL2 distro for the ISO fallback). Full details: [docs/build-windows.md](docs/build-windows.md) and [docs/installation.md](docs/installation.md).

From the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
powershell -ExecutionPolicy Bypass -File .\tools\test-qemu.ps1
```

`build.ps1` builds the minimal libc/crt0 and embedded port ELFs first (`tools/build-userland.ps1`), then assembles/compiles/links the kernel. `iso.ps1` produces `build\obsidian-os.iso`. `test-qemu.ps1` boots that ISO headlessly and drives the shell over serial.

Path overrides (optional):

```powershell
$env:OBSIDIAN_QEMU = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
$env:OBSIDIAN_GRUB_MKRESCUE = 'C:\msys64\usr\bin\grub-mkrescue'
```

Expected artifacts: `build\kernel\obsidian-kernel.elf`, `build\userland\*.elf`, `build\obsidian-os.iso`.

## Directory map

| Path | Purpose |
|---|---|
| `boot/` | GRUB config, Multiboot2 header, NASM entry stub, linker script |
| `kernel/` | Kernel core: `arch/`, `mm/`, `interrupts/`, `sched/`, `syscall/`, `fs/`, `drivers/` |
| `lib/` | `libobsidian` C/Rust ABI headers and shared support |
| `userland/` | Minimal libc + crt0, shell/coreutils sources, koblem userland source |
| `gui/` | Framebuffer drawing, input, window-manager/compositor foundations |
| `themes/` | Dark/light desktop theme definitions used by the WM (F4 cycles) |
| `pkg/` | Package metadata and `pkg/src/koblem.rs` (koblem source of truth) |
| `ports/` | `port.toml` manifests and port frontend sources |
| `tools/` | Windows PowerShell build/userland/ports/ISO/run/test scripts |
| `iso/` | ISO staging helpers/tree |
| `docs/` | Architecture, ABI, roadmap, ports status, build/install guides |

## Milestone status

| Milestone | State | Summary |
|---|---|---|
| M1 — Bootable foundation | Done | Layout, PowerShell build, Multiboot2, long mode, Rust+C, framebuffer, ISO |
| M2 — Core kernel | Done (bootstrap) | PMM, bump heap, GDT/IDT/PIC/PIT, keyboard/serial, ramfs/VFS, scheduler, `int 0x80`, boot checklist |
| M3 — Userland & packages | Done/validated | ELF64 ring3 loader, minimal libc/crt0, five port ELFs installed and executed in QEMU |
| M4 — GUI / DE / devices | In progress | PS/2 mouse, PCI enumeration, framebuffer WM/desktop with themes, NIC/Wi-Fi discovery only (no network stack) |

Legend: `[x]` done, `[~]` in progress, `[ ]` not started. Full breakdown: [docs/roadmap.md](docs/roadmap.md).

## Ports

`koblem install -P <name>` writes metadata and the embedded host-built ELF into ramfs; run the binary from the shell. All five install and execute in QEMU via `tools\test-qemu.ps1`.

| Port | Version | Binary in guest | What it really is |
|---|---|---|---|
| zlib | 1.3.1 | `/bin/zlib-test` | **Real upstream zlib 1.3.1 core** (clang + `ld.lld`); round-trip smoke test passes |
| fastfetch | 2.0.0 | `/bin/fastfetch.elf` | Native Obsidian bootstrap frontend; upstream port pending |
| openssl | 3.3.1 | `/bin/openssl-info` | ABI/bootstrap probe; upstream port pending |
| curl | 8.9.1 | `/bin/curl-info` | ABI/bootstrap probe; no sockets/DNS/TCP/TLS |
| git | 2.46.0 | `/bin/git-lite` | git-lite bootstrap commands; network clone pending |

Verified zlib output:

```text
zlib 1.3.1: OK (73 -> 75 bytes, round-trip=OK)
```

See [docs/ports/PORTS_STATUS.md](docs/ports/PORTS_STATUS.md) for runtime proof, host commands, and blockers.

## Shell command reference

The kernel bootstrap shell provides: `help`, `ls`, `cd`, `pwd`, `cat`, `echo`, `mkdir`, `omake <path>`, `uname`, `gfxinfo`/`gfxdemo`, `ports`, `fastfetch`, `pci`, `net`/`netstat`, `drivers`, `desktop`/`wm`, `koblem ...`, and `exec /bin/<binary>` (bare names such as `zlib-test`, `fastfetch.elf`, `openssl-info`, `curl-info`, `git-lite` also run). In the desktop: mouse drags title bars, dock buttons W/S/P open windows, F2/F3 open System/Ports, F4 cycles theme, and Esc/F1/q returns to the shell.

Koblem commands (source of truth: `pkg/src/koblem.rs`, compiled into the kernel until a standalone koblem ELF exists):

```text
koblem list
koblem ports
koblem search <text>
koblem info <name>
koblem deps <name>
koblem sync
koblem installed
koblem install <name>
koblem install -P <name>
koblem install -S <name>
koblem source <name>
koblem remove <name>
koblem status
koblem help
```

Host-side port pipeline:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name zlib -Fetch
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -Name zlib -Fetch -Build -Install
```

`tools/ports.ps1` caches tarballs under `build\ports\src`; `tools/build-userland.ps1` compiles the ELFs embedded in the kernel. `tools/koblem-source.ps1` reads `pkg/packages/*.kb`, fetches the GitHub source, builds with `-Only <name>`, and stages the result in `build\koblem-install` for the next kernel rebuild.

## Architecture summary

GRUB loads the kernel via Multiboot2 with a framebuffer tag. The NASM stub validates the magic, sets up identity-mapped boot paging (including user-bit permission fixes on upper-level tables), enables long mode, and calls Rust `kmain(mb_info_ptr)`. Rust initializes console, memory, interrupts, devices, VFS, scheduler and syscalls; `int 0x80` returns to ring3 with IF restored so user ELFs can run. C helpers are linked with `extern "C"`/`#[repr(C)]` boundaries. Userland is currently static ELFs built against a minimal libc/crt0 rather than a full distribution libc. See [docs/architecture.md](docs/architecture.md) and [docs/abi.md](docs/abi.md).

## Honest limitations

- No real upstream fastfetch, OpenSSL, curl, or git port: those binaries are bootstrap frontends/ABI probes. Only zlib executes upstream code.
- No TCP/IP stack, sockets, DNS, TLS, 802.11 association, firmware loading, or Wi-Fi support. M4 only scaffolds PCI-based network/Wi-Fi discovery.
- `koblem` is kernel-bootstrap code compiled from `pkg/src/koblem.rs`; no standalone koblem ELF runtime yet.
- Higher-half paging and a full preemptive SMP scheduler are not complete; the heap is a bump allocator and scheduling is cooperative/single-core.
- M4 mouse, PCI, WM/desktop and themes are working foundations, not a finished desktop stack; no GPU compositing, windowed userland apps, or window manager protocol yet.
- Normal building is Windows-only; WSL2 is used **only** as an ISO-packaging fallback.

## Documentation

- [Installation and testing](docs/installation.md)
- [Windows build guide](docs/build-windows.md)
- [Roadmap and milestone status](docs/roadmap.md)
- [Ports status](docs/ports/PORTS_STATUS.md) · [Porting notes](docs/ports/README.md)
- [Architecture](docs/architecture.md) · [Syscall ABI](docs/abi.md)
