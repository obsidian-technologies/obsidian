# Obsidian Ports Status

## Goal
Run real third-party C/C++ ports natively on ObsidianOS, starting with:
`zlib -> fastfetch -> openssl -> curl -> git`.

## Current milestone position
M3 is being finished: kernel bootstrap VFS/FD syscalls, koblem port manifests, host-side port cache scaffolding, and a builtin `fastfetch` preview are in place. Ring3 ELF userland/libc/network stack are still not implemented, so real upstream binaries cannot execute yet.

## What is testable now in the shell
- `koblem ports`
- `koblem deps <name>`
- `koblem install -P <name>` (installs manifest/metadata package into ramfs)
- `ports` (port list)
- `fastfetch` (builtin preview; upstream port tracked in koblem)
- `uname`
- `koblem list | grep -i zlib` is not available; use `koblem search zlib`

## Host-side tools
```powershell
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name zlib -Fetch
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name fastfetch -Fetch
```

## Authoritative files
- `ports/<name>/port.toml` - upstream source/build metadata
- `pkg/packages/<name>.kob.toml` - koblem-facing package metadata
- `pkg/src/koblem.rs` - shell-visible ports/catalog and install records
- `tools/ports.ps1` - host fetch/cache helper

## Honest status
The port manifests are real and installable as bootstrap packages, but upstream source builds and native execution require the remaining M3 kernel/libc work (ELF loader, process syscalls, libc/sysroot, sockets/DNS/TLS). M4 (WM/DE) should begin only after these are proven end-to-end with a C hello-world and at least zlib/fastfetch running.
