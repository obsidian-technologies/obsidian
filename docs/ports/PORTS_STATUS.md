# Obsidian Ports Status

## Goal

Run third-party C/C++ ports natively on ObsidianOS in dependency order:
`zlib → fastfetch → openssl → curl → git`.

## Current position (M3 validated end-to-end in QEMU)

The boot chain, kernel bootstrap services, ELF64 ring3 loader, minimal libc/crt0, and `koblem install -P` all work. All five port ELFs install and execute in QEMU via `tools/test-qemu.ps1`. Only **zlib** runs real upstream code; fastfetch/OpenSSL/curl/git are Obsidian-native bootstrap frontends/ABI probes. There is no network stack yet.

## Port matrix

| Port | Version | Guest binary | Runtime proof | Honest status |
|---|---|---|---|---|
| zlib | 1.3.1 | `/bin/zlib-test` | `zlib 1.3.1: OK (73 -> 75 bytes, round-trip=OK)` | **Real upstream zlib 1.3.1 core** (adler32/crc32/deflate/inflate/...), compiled with clang + `ld.lld` and linked into a static ELF |
| fastfetch | 2.0.0 | `/bin/fastfetch.elf` | Prints boot/ports info from syscalls | Native Obsidian bootstrap frontend; **upstream port pending** |
| openssl | 3.3.1 | `/bin/openssl-info` | `OpenSSL 3.3.1 bootstrap: libc/time ABI OK` | ABI/bootstrap probe; **upstream port pending** |
| curl | 8.9.1 | `/bin/curl-info` | `curl bootstrap: argv/libc OK; HTTPS transport needs sockets/DNS/TLS.` | ABI/bootstrap probe; **no sockets/DNS/TCP/TLS** |
| git | 2.46.0 | `/bin/git-lite` | `--version`, `init`, `status` run | git-lite bootstrap commands; **network clone and full objects/index pending** |

Verified zlib test output (exact):

```text
zlib 1.3.1: OK (73 -> 75 bytes, round-trip=OK)
```

## What is testable in the shell

After boot reaches the `obsidian:/$` prompt:

```text
koblem install -P zlib
zlib-test
koblem ports
koblem install -P fastfetch
fastfetch.elf
koblem install -P openssl
openssl-info
koblem install -P curl
curl-info
koblem install -P git
git-lite --version
git-lite init
git-lite status
ports
uname
koblem source zlib
pci
net
desktop
```

`desktop` launches the M4 framebuffer desktop; press `q`, `Esc`, or `F1` to return to the shell.

Bare binary names resolve to `/bin/...`; `exec /bin/<binary>` also works. `koblem list | grep -i zlib` is not available — use `koblem search zlib`. Koblem commands: `ports`, `search`, `info`, `deps`, `sync`, `list`, `installed`, `install -P <name>`, `remove`, `status`.

## Host-side pipeline

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\ports.ps1 -Name zlib -Fetch
powershell -ExecutionPolicy Bypass -File .\tools\build-userland.ps1
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -List
powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -Name zlib -Fetch -Build -Install
powershell -ExecutionPolicy Bypass -File .\tools\build.ps1
powershell -ExecutionPolicy Bypass -File .\tools\iso.ps1
powershell -ExecutionPolicy Bypass -File .\tools\test-qemu.ps1
```

- `tools/ports.ps1 -List` lists ports; `-Name <name> -Fetch` caches tarballs in `build/ports/src` (already-cached archives are reused).
- `tools/build-userland.ps1` populates the sysroot, extracts zlib, builds minimal libc/crt0 plus `hello`, `zlib-test`, `fastfetch`, `openssl-info`, `curl-info`, `git-lite` ELFs into `build/userland`, and writes `manifest.txt`.
- `tools/koblem-source.ps1` reads `pkg/packages/<name>.kb`, fetches GitHub sources, calls `build-userland.ps1 -Only <name>`, and stages the ELF in `build\koblem-install` for kernel embedding.
- `tools/build.ps1` calls `build-userland.ps1` first; the ELFs are embedded into the kernel via `include_bytes!` in `pkg/src/koblem.rs`.
- `tools/iso.ps1` packages `build/obsidian-os.iso`; `tools/test-qemu.ps1` boots it headlessly and drives the install/exec sequence.

## Authoritative files

- `ports/<name>/port.toml` — upstream URL, version, build/dependency metadata
- `pkg/packages/<name>.kob.toml` — koblem-facing package metadata
- `pkg/packages/<name>.kb` — source-package manifests used by `koblem source <name>` and the host fetch/build pipeline
- `pkg/src/koblem.rs` — port catalog, install records, embedded ELF images, `.kb` manifests (koblem source of truth, compiled into the kernel)
- `tools/ports.ps1`, `tools/build-userland.ps1`, `tools/koblem-source.ps1` — host fetch/cache, ELF build, and `.kb` source-install helpers

## Blockers and honest limitations

- **curl:** no TCP/IP stack, sockets, DNS resolver, or TLS; `curl-info` only verifies argv/libc/ABI.
- **git:** no full POSIX process/fd/errno-complete libc and no network transport; clone over HTTPS is not implemented.
- **openssl/fastfetch:** upstream builds need a fuller libc/sysroot, time/entropy/sysinfo/process support; current binaries are bootstrap forwarders.
- **koblem:** no standalone ELF runtime yet — it runs from kernel-bootstrap code in `pkg/src/koblem.rs`.
- M4 network/Wi-Fi work is PCI-device discovery scaffolding only; it does not provide connectivity.

## Runtime proof

`tools/test-qemu.ps1` waits for `System ready.` and the shell prompt, sends the commands above (including a scripted `desktop` launch and `q` exit), and filters the serial log for port/ELF/PCI/network/UI markers plus `EXCEPTION`/`FAIL`. Full log: `build/qemu-test.log` (stderr in `build/qemu-test.err`). A successful run shows `[OK] ELF64 userland loader`, installed ELF images, the exact zlib round-trip line above, PCI/network discovery output, and a returned shell prompt after desktop with no `EXCEPTION`/`FAIL`.
