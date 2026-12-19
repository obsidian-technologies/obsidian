# Installing, Building, and Testing Obsidian OS

Obsidian builds **natively on Windows** with PowerShell. QEMU is used for running and automated testing. The only Linux involvement is an optional **Arch WSL2 fallback for ISO packaging** (`grub-mkrescue`); there is no normal Linux build workflow.

## Prerequisites

Install these and make sure they are on `PATH`:

1. **rustup + nightly toolchain with `rust-src`** (kernel is built with `-Zbuild-std`):
   ```powershell
   rustup toolchain install nightly --profile minimal
   rustup component add rust-src --toolchain nightly
   ```
   `tools/build.ps1` also attempts to install/verify these automatically.
2. **LLVM/Clang + `ld.lld`** — C freestanding support, userland libc/crt0, and port ELFs (`clang --version`, `ld.lld --version`).
3. **NASM** — boot/context-switch assembly (`nasm -v`).
4. **QEMU for Windows** — `qemu-system-x86_64.exe` (auto-detected on PATH or in `C:\Program Files\qemu`).
5. **ISO packaging tools** — Windows `grub-mkrescue` (e.g. MSYS2 `grub` + `xorriso`/mtools), **or** a WSL2 distro (default `archlinux`) that can provide `grub-mkrescue`, `xorriso`, and `mtools`.
6. **tar** — used by `tools/build-userland.ps1` to extract the cached zlib tarball (Windows 10+ `tar.exe` or MSYS2/Git tar).

Optional overrides: `OBSIDIAN_QEMU` (QEMU exe path), `OBSIDIAN_GRUB_MKRESCUE` (grub-mkrescue path), `OBSIDIAN_WSL_DISTRO` (ISO fallback distro, default `archlinux`), `OBSIDIAN_CLANG` / `OBSIDIAN_LLD` (userland compiler/linker paths).

## Build, ISO, run, test

From the repository root, in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
powershell -ExecutionPolicy Bypass -File .\tools\test-qemu.ps1
```

What each step does:

- `tools/build.ps1` — requires `nasm`, `clang`, `ld.lld`, `cargo`, `rustup`; calls `tools/build-userland.ps1` first (minimal libc/crt0 + embedded port ELFs), assembles NASM objects, compiles freestanding C, builds the Rust kernel staticlib with nightly + `rust-src`, then links `ld.lld` with `boot/linker.ld`.
- `tools/iso.ps1` — builds `build/iso-root` (kernel ELF + `boot/grub/grub.cfg`) and produces `build/obsidian-os.iso`. It auto-builds the kernel if missing. Uses Windows `grub-mkrescue`/xorriso first, then the WSL2 fallback.
- `tools/run-qemu.ps1` — interactive QEMU boot of the ISO.
- `tools/test-qemu.ps1` — headless QEMU (`-serial stdio`, `-display none`, `-no-reboot`) that drives the shell through the port install/exec sequence and writes `build/qemu-test.log` / `build/qemu-test.err`.

Host-side port helpers if you want to refresh caches manually:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name zlib -Fetch
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -Name zlib -Fetch -Build -Install
```

`tools/koblem-source.ps1` is the `.kb` source-package workflow: it reads `pkg/packages/<name>.kb`, fetches the GitHub archive, builds with `tools/build-userland.ps1 -Only <name>`, and stages the ELF in `build\koblem-install`. Rebuild the kernel afterward to embed it, then use `koblem install -P <name>` in the guest.

## Expected artifacts

| Path | Description |
|---|---|
| `build\userland\hello.elf`, `zlib-test.elf`, `fastfetch.elf`, `openssl-info.elf`, `curl-info.elf`, `git-lite.elf` | Static ELFs built by `build-userland.ps1` |
| `build\userland\manifest.txt` | What was built and from which source |
| `build\ports\src\` | Cached upstream tarballs/extracted sources (e.g. `zlib-1.3.1.tar.gz`) |
| `build\koblem-install\` | ELFs staged by the `.kb` source workflow (`koblem-source.ps1 -Install`) |
| `build\kernel\obsidian-kernel.elf` | Linked kernel (also copied to `build\obsidian-kernel.elf`) |
| `build\obsidian-os.iso` | Bootable ISO used by run/test scripts |
| `build\qemu-test.log`, `build\qemu-test.err` | Serial output from the automated test |

## What to expect on boot and in the QEMU test

- GRUB loads the Multiboot2 kernel; the framebuffer console shows a scrolling `[OK]/[FAIL]` checklist (Multiboot info, framebuffer, memory map, C ABI, GDT, IDT, PIC, PIT, keyboard, serial, PCI, mouse, network discovery, PMM, heap, VFS, syscalls, ELF loader, scheduler, koblem, libobsidian, coreutils, shell, WM/desktop, omake) ending with `Boot checklist complete. System ready.` and an `obsidian:/$` prompt.
- `tools/test-qemu.ps1` waits for that prompt, then runs `koblem install -P <name>` and each binary, followed by `pci`, `net`, `koblem source zlib`, and a `desktop` launch/exit. It verifies command echo/completion and prints relevant log lines. Success includes:
  - `[OK] ELF64 userland loader`
  - `[ok] /bin/zlib-test` (and the other embedded ELFs after their install)
  - `zlib 1.3.1: OK (73 -> 75 bytes, round-trip=OK)`
  - `exec: starting /bin/...` for every port, with no `EXCEPTION`, `FAIL`, or timeout.
  - fastfetch prints a `Ports: zlib fastfetch openssl curl git` line; openssl/curl/git print their bootstrap-probe messages.
  - `pci` enumerates the QEMU devices (including the 82540EM Ethernet adapter), `net` reports discovery only, `koblem source zlib` installs the `.kb` manifest, and `desktop` returns to the shell after the scripted `q` exit.
- A failure throws with the last log lines; inspect `build\qemu-test.log` and `build\qemu-test.err`.

## Troubleshooting

- **`qemu-system-x86_64` not found:** install QEMU or set the full path:
  ```powershell
  $env:OBSIDIAN_QEMU = 'C:\Program Files\qemu\qemu-system-x86_64.exe'
  ```
- **`grub-mkrescue` missing on Windows:** install MSYS2 `grub`/`xorriso`/mtools, or set:
  ```powershell
  $env:OBSIDIAN_GRUB_MKRESCUE = 'C:\msys64\usr\bin\grub-mkrescue'
  ```
- **WSL fallback fails / `archlinux` not installed:** `iso.ps1` defaults to `archlinux` and tries to install `grub xorriso mtools dosfstools` inside it. Install that distro via `wsl --install -d archlinux`, or point to another distro that has the tools:
  ```powershell
  $env:OBSIDIAN_WSL_DISTRO = 'archlinux'
  ```
  If WSL is unavailable, use the Windows `grub-mkrescue` path above instead — the normal build does not depend on WSL.
- **Rust `build-std` errors:** ensure nightly and `rust-src` are installed for the nightly toolchain (`rustup component list --toolchain nightly --installed`).
- **Missing `memset`/`memcpy` at link time:** these come from `kernel/src/arch/x86_64/mem.c`; ensure clang compiled it without errors.
- **zlib fetch/extract fails:** check network access for `Invoke-WebRequest`, verify `tar` is on PATH, or pre-place `zlib-1.3.1.tar.gz` in `build\ports\src`.
- **Boot stops with `[FAIL]` or no shell:** read the checklist line that failed and the serial output from `run-qemu.ps1`; confirm the ISO was rebuilt after source changes.
- **Port exec fails in the shell:** run `koblem install -P <name>` first, then `koblem ports` to see installed ELF images, and use `exec /bin/<binary>`.

## Honest limitations

- Only zlib runs real upstream code. fastfetch/OpenSSL/curl/git binaries are native bootstrap frontends/ABI probes; upstream ports are pending.
- No TCP/IP, sockets, DNS, TLS, 802.11 association, firmware loading, or Wi-Fi support. M4 adds PCI-based discovery scaffolding only.
- `koblem` runs from kernel-bootstrap source (`pkg/src/koblem.rs`) until a standalone ELF exists; guest libc/process semantics are minimal.
- Windows is the supported build host; WSL2 is used only for ISO packaging fallback.

More: [build-windows.md](build-windows.md), [roadmap.md](roadmap.md), [ports status](ports/PORTS_STATUS.md), [architecture](architecture.md).
