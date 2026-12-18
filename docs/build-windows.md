# Windows Build Guide (Milestone 1)

Obsidian OS is built **natively on Windows** (no WSL/Linux/Docker).

## Required Tools
Install these and ensure they are on `PATH` (or set the env vars noted):

1. **Rust nightly + rust-src**
   - Install via https://rustup.rs
   - Then:
     ```powershell
     rustup toolchain install nightly
     rustup component add rust-src --toolchain nightly
     ```

2. **LLVM/Clang + LLD** (for C compilation and linking)
   - Install LLVM for Windows (includes `clang` and `ld.lld`)
   - Verify: `clang --version` and `ld.lld --version`

3. **NASM** (assembler)
   - Install NASM for Windows
   - Verify: `nasm -v`

4. **xorriso** (ISO creation) and **mtools** (optional, for some grub-mkrescue setups)
   - Recommended: install MSYS2 and `pacman -S mingw-w64-x86_64-xorriso mtools grub` then add the mingw64/bin to PATH
   - Alternatively provide a Windows `xorriso.exe` on PATH.
   - The scripts also support using `grub-mkrescue` if available.

5. **GRUB files for ISO** (`grub-mkrescue` or grub i386-pc/eltorito + x86_64-efi modules)
   - Easiest on Windows: MSYS2 `grub` package provides `grub-mkrescue`.
   - If `grub-mkrescue` is not on PATH, set `OBSIDIAN_GRUB_MKRESCUE` to its full path.

6. **QEMU for Windows** (testing)
   - Install QEMU and ensure `qemu-system-x86_64.exe` is on PATH.

## Build Commands (PowerShell)
From the repository root:

```powershell
# 1) Build kernel ELF
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1

# 2) Build bootable ISO
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1

# 3) Run in QEMU
powershell -ExecutionPolicy Bypass -File .\tools\run-qemu.ps1
```

## Outputs
- `build\kernel\obsidian-kernel.elf` - linked kernel
- `build\obsidian-os.iso` - bootable ISO

## Troubleshooting
- If `rustup` missing: install Rust from rustup.rs.
- If linker errors about missing `memset/memcpy`: these are provided in `kernel/src/arch/x86_64/mem.c`.
- If `grub-mkrescue` missing: install MSYS2 grub or set `OBSIDIAN_GRUB_MKRESCUE`.
- If QEMU is not on PATH: set `OBSIDIAN_QEMU` to full path of `qemu-system-x86_64.exe`.
