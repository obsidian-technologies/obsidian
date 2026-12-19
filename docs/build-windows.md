# Windows Build Guide

Obsidian OS is built **natively on Windows** with PowerShell. NASM, Clang/`ld.lld`, and Rust nightly + `rust-src` are required for the M1/M2 kernel. M3 adds a host-side userland/ports pipeline driven by `tools/build-userland.ps1` (minimal libc/crt0, zlib extraction, and embedded port ELFs). M4 continues to use the same toolchain for PCI/mouse/framebuffer GUI work.

> The only Linux/WSL involvement is an **ISO-packaging fallback**: if Windows `grub-mkrescue` is unavailable, `tools/iso.ps1` can use an Arch WSL2 distro to run `grub-mkrescue`. This is not a Linux build workflow; the normal build stays on Windows.

## Required tools

Install these and ensure they are on `PATH` (or set the env vars noted):

1. **Rust nightly + rust-src** (kernel uses `-Zbuild-std`):
   ```powershell
   rustup toolchain install nightly --profile minimal
   rustup component add rust-src --toolchain nightly
   ```
   `tools/build.ps1` also verifies/installs these.
2. **LLVM/Clang + LLD** — freestanding C support, userland libc/crt0, and embedded port ELFs:
   - `clang --version` and `ld.lld --version`
   - Optional: `OBSIDIAN_CLANG` / `OBSIDIAN_LLD` override the userland compiler/linker.
3. **NASM** — boot stub and context-switch assembly: `nasm -v`.
4. **tar** — extracts the cached zlib tarball during `build-userland.ps1` (Windows `tar.exe`, MSYS2, or Git tar).
5. **QEMU for Windows** — `qemu-system-x86_64.exe` for `run-qemu.ps1` and `test-qemu.ps1`; override with `OBSIDIAN_QEMU`.
6. **ISO creation** — Windows `grub-mkrescue` (MSYS2 `grub` + `xorriso`/mtools recommended), or set `OBSIDIAN_GRUB_MKRESCUE` to its full path. Alternatively use the WSL2 Arch fallback described below.

## Build commands (PowerShell)

From the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
powershell -ExecutionPolicy Bypass -File .\tools\test-qemu.ps1
```

`build.ps1` calls `tools/build-userland.ps1` first (M3: `sysroot.ps1`, zlib fetch/extract, minimal libc/crt0, port ELFs) and embeds those ELFs into the kernel via `pkg/src/koblem.rs`. `iso.ps1` will build the kernel automatically if it is missing.

Optional port cache refresh:

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name zlib -Fetch
```

## Outputs

- `build\userland\*.elf` — `hello`, `zlib-test`, `fastfetch`, `openssl-info`, `curl-info`, `git-lite` (static ELFs)
- `build\userland\manifest.txt` — build manifest
- `build\ports\src\` — cached upstream tarballs/sources
- `build\kernel\obsidian-kernel.elf` (also copied to `build\obsidian-kernel.elf`) — linked kernel
- `build\obsidian-os.iso` — bootable ISO
- `build\qemu-test.log` / `build\qemu-test.err` — automated test output

## ISO packaging fallback (WSL2, exception only)

If no Windows `grub-mkrescue` is found, `tools/iso.ps1` checks for `wsl.exe` and defaults to the `archlinux` distro. It verifies the distro, installs `grub xorriso mtools dosfstools` with `pacman` if needed, then runs `grub-mkrescue` against the staged `build/iso-root` through WSL. Override the distro with:

```powershell
$env:OBSIDIAN_WSL_DISTRO = 'archlinux'
```

If WSL is not available, install MSYS2 `grub`/`xorriso` on Windows or set `OBSIDIAN_GRUB_MKRESCUE`; no source build or kernel compile happens inside WSL.

## Troubleshooting

- **Rust nightly/rust-src missing:** install as above; check `rustup component list --toolchain nightly --installed`.
- **Linker errors about `memset`/`memcpy`:** provided by `kernel/src/arch/x86_64/mem.c`; ensure clang compiled it.
- **`grub-mkrescue` missing:** install MSYS2 grub or set `$env:OBSIDIAN_GRUB_MKRESCUE`; otherwise ensure the Arch WSL2 distro exists and has grub/xorriso/mtools.
- **WSL distro `archlinux` not installed:** `wsl --install -d archlinux`, or set `$env:OBSIDIAN_WSL_DISTRO` to a distro with `grub-mkrescue`.
- **QEMU not on PATH:** set `$env:OBSIDIAN_QEMU` to the full `qemu-system-x86_64.exe` path.
- **zlib fetch/tar issues:** verify network access for `Invoke-WebRequest` and that `tar` is on PATH; caches live in `build\ports\src`.

See [installation.md](installation.md) for expected boot/test output and [roadmap.md](roadmap.md) for M1–M4 status.
