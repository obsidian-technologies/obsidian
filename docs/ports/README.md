# ObsidianOS Porting Notes

Current state: **M3 validated end-to-end in QEMU**. The kernel bootstrap services, ELF64 ring3 loader, minimal libc/crt0, and `koblem install -P` work. All five port ELFs install and execute from the shell. See [PORTS_STATUS.md](PORTS_STATUS.md) for the authoritative matrix, exact outputs, and blockers.

## What actually runs today

| Port | Guest binary | Reality |
|---|---|---|
| zlib 1.3.1 | `/bin/zlib-test` | Real upstream zlib 1.3.1 core compiled with clang + `ld.lld`; `zlib 1.3.1: OK (73 -> 75 bytes, round-trip=OK)` |
| fastfetch 2.0.0 | `/bin/fastfetch.elf` | Native Obsidian bootstrap frontend; upstream port pending |
| openssl 3.3.1 | `/bin/openssl-info` | ABI/bootstrap probe; upstream port pending |
| curl 8.9.1 | `/bin/curl-info` | ABI/bootstrap probe; sockets/DNS/TCP/TLS absent |
| git 2.46.0 | `/bin/git-lite` | git-lite bootstrap commands; network clone pending |

## Pipeline (host, Windows PowerShell)

1. `tools/ports.ps1 -List` — enumerate port manifests (`ports/<name>/port.toml`); `-Name <name> -Fetch` caches tarballs in `build/ports/src`.
2. `tools/build-userland.ps1` — runs `sysroot.ps1`, extracts/fetches upstream zlib, builds minimal libc + `crt0.S`, then static ELFs: `hello`, `zlib-test` (upstream core + `ports/zlib/src/main.c`), and the native frontends `fastfetch`, `openssl-info`, `curl-info`, `git-lite` into `build/userland`.
3. `tools/koblem-source.ps1 -Name <name> -Fetch -Build -Install` — `.kb` source-package workflow: reads `pkg/packages/<name>.kb`, fetches the GitHub archive, calls `build-userland.ps1 -Only <name>`, and stages the ELF in `build\koblem-install`. `koblem source <name>` installs the same `.kb` manifest into the guest ramfs.
4. `tools/build.ps1` — builds userland/ports first, then the kernel; the ELFs are embedded via `include_bytes!` in `pkg/src/koblem.rs`.
5. `tools/iso.ps1` — packages `build/obsidian-os.iso` (Windows `grub-mkrescue`/xorriso, or Arch WSL2 fallback).
6. `tools/test-qemu.ps1` — boots the ISO headlessly and verifies install + exec of all five port ELFs, then PCI/network discovery and desktop launch/exit. Log: `build/qemu-test.log`.

`koblem` remains kernel-bootstrap code (`pkg/src/koblem.rs` is the source of truth); a standalone koblem ELF runtime is not implemented.

## Guest-side usage

```text
koblem ports
koblem source <name>
koblem install -P <name>
zlib-test
fastfetch.elf
openssl-info
curl-info
git-lite --version
git-lite init
git-lite status
```

## Remaining work (honest)

- Real upstream fastfetch / OpenSSL / curl / git builds: need broader libc/sysroot coverage, sysinfo/time/entropy/process support.
- Networking: no TCP/IP, sockets, DNS, TLS; M4 only scaffolds PCI-based network/Wi-Fi device discovery (no 802.11 association, firmware loading, or Wi-Fi support).
- Full POSIX process model (`fork`/`execve`/`wait`), richer fd semantics, and a standalone koblem ELF are still missing.

See [phase1-audit.md](phase1-audit.md) for the original ABI audit and [PORTS_STATUS.md](PORTS_STATUS.md) for current status.
