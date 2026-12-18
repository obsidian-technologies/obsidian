# Ports pipeline (Phase 4 bootstrap)

This directory is the starting point for cross-compiling third-party software for ObsidianOS.

## Current state
- No real libc/sysroot runtime yet (Phase 2 incomplete).
- No ELF userland loader / stable POSIX syscall ABI yet (Phase 1 incomplete).
- Therefore ports cannot be executed end-to-end yet; this folder defines the pipeline shape.

## Port order (requested)
1. `zlib`
2. `fastfetch` (depends on libc/sysinfo/tty support; optional GUI backends disabled)
3. `openssl` (or `libressl`)
4. `curl` (zlib + openssl)
5. `git` (zlib + openssl + curl)

## Layout
- `ports/<name>/port.toml` - metadata (version, URLs, deps, build system)
- `ports/<name>/patches/*.patch` - Obsidian-specific patches
- `ports/scripts/` - shared build helpers (planned)
- `tools/toolchain/` - clang/clang++ wrappers targeting Obsidian sysroot

## Build model (target)
1. Fetch upstream source tarball into `build/ports/src/`
2. Verify checksum
3. Apply patches
4. Configure/build with Obsidian clang/lld + `$SYSROOT`
5. Stage install into `build/ports/stage/<name>`
6. Emit package metadata for `koblem` (future `.kob`)
