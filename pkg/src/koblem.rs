// Koblem package manager (M2/M3 bootstrap).
// Source of truth lives in /pkg/src and is compiled into the kernel for now
// (until userland ELF loading + process syscalls are ready).

use crate::console;
use crate::fs::ramfs;

#[derive(Clone, Copy)]
pub struct Pkg {
    pub name: &'static str,
    pub version: &'static str,
    pub desc: &'static str,
    pub files: &'static [(&'static str, &'static str)], // (path, contents)
}

#[derive(Clone, Copy)]
pub struct Port {
    pub name: &'static str,
    pub version: &'static str,
    pub depends: &'static str,
    pub build: &'static str,
    pub status: &'static str,
}

#[derive(Clone, Copy)]
pub struct PortBinary {
    pub name: &'static str,
    pub path: &'static str,
    pub bytes: &'static [u8],
    pub note: &'static str,
}

#[derive(Clone, Copy)]
pub struct KbPackage {
    pub name: &'static str,
    pub version: &'static str,
    pub manifest: &'static str,
}

// Built by tools/build-userland.ps1 before the kernel is compiled.
// Koblem writes these ELF images into ramfs on `install -P`.
pub static PORT_BINARIES: &[PortBinary] = &[
    PortBinary { name: "zlib", path: "/bin/zlib-test", bytes: include_bytes!("../../build/userland/zlib-test.elf"), note: "upstream zlib core smoke test" },
    PortBinary { name: "fastfetch", path: "/bin/fastfetch.elf", bytes: include_bytes!("../../build/userland/fastfetch.elf"), note: "native M3 syscall frontend" },
    PortBinary { name: "openssl", path: "/bin/openssl-info", bytes: include_bytes!("../../build/userland/openssl-info.elf"), note: "bootstrap ABI probe" },
    PortBinary { name: "curl", path: "/bin/curl-info", bytes: include_bytes!("../../build/userland/curl-info.elf"), note: "bootstrap ABI probe" },
    PortBinary { name: "git", path: "/bin/git-lite", bytes: include_bytes!("../../build/userland/git-lite.elf"), note: "git-lite bootstrap commands" },
];

// `.kb` source-package records. Host tool tools/koblem-source.ps1 reads the
// same files to fetch GitHub sources and build freestanding Obsidian ELFs.
pub static KB_PACKAGES: &[KbPackage] = &[
    KbPackage { name: "zlib", version: "1.3.1", manifest: include_str!("../packages/zlib.kb") },
    KbPackage { name: "fastfetch", version: "2.0.0", manifest: include_str!("../packages/fastfetch.kb") },
    KbPackage { name: "openssl", version: "3.3.1", manifest: include_str!("../packages/openssl.kb") },
    KbPackage { name: "curl", version: "8.9.1", manifest: include_str!("../packages/curl.kb") },
    KbPackage { name: "git", version: "2.46.0", manifest: include_str!("../packages/git.kb") },
];

pub const PORTS: &[Port] = &[
    Port { name: "zlib", version: "1.3.1", depends: "-", build: "clang+ld.lld (upstream core)", status: "upstream 1.3.1 ELF ready: exec /bin/zlib-test" },
    Port { name: "fastfetch", version: "2.0.0", depends: "zlib", build: "clang+ld.lld (native frontend)", status: "native ELF ready: exec /bin/fastfetch.elf (upstream pending)" },
    Port { name: "openssl", version: "3.3.1", depends: "zlib", build: "clang+ld.lld (ABI probe)", status: "bootstrap ELF ready: exec /bin/openssl-info (upstream pending)" },
    Port { name: "curl", version: "8.9.1", depends: "zlib,openssl", build: "clang+ld.lld (ABI probe)", status: "bootstrap ELF ready: exec /bin/curl-info (upstream pending)" },
    Port { name: "git", version: "2.46.0", depends: "zlib,openssl,curl", build: "clang+ld.lld (git-lite)", status: "git-lite ELF ready: exec /bin/git-lite (clone pending)" },
];

pub const PKGS: &[Pkg] = &[
    Pkg { name: "coreutils", version: "0.2.0", desc: "Core utilities (userland source + builtin bootstrap)", files: &[
        ("/bin/echo", "userland:/userland/coreutils/echo.rs\n"),
        ("/bin/ls", "userland:/userland/coreutils/ls.rs\n"),
        ("/bin/cat", "userland:/userland/coreutils/cat.rs\n"),
        ("/bin/pwd", "userland:/userland/coreutils/pwd.rs\n"),
        ("/bin/mkdir", "userland:/userland/coreutils/mkdir.rs\n"),
        ("/bin/touch", "userland:/userland/coreutils/touch.rs\n"),
        ("/bin/stat", "userland:/userland/coreutils/stat.rs\n"),
        ("/usr/share/obsidian/coreutils.txt", "Obsidian coreutils: userland sources in /userland/coreutils.\n"),
    ]},
    Pkg { name: "shell", version: "0.2.0", desc: "Obsidian shell (userland source + bootstrap shell)", files: &[
        ("/etc/profile", "PATH=/bin\nSHELL=/bin/obsidian-sh\n"),
        ("/bin/obsidian-sh", "userland:/userland/shell/main.rs\n"),
        ("/usr/share/obsidian/shell.txt", "Obsidian shell userland source: /userland/shell/main.rs\n"),
    ]},
    Pkg { name: "libobsidian", version: "0.1.0", desc: "Obsidian core library (C/Rust ABI seed)", files: &[
        ("/usr/include/obsidian/lib.h", "#ifndef OBSIDIAN_LIB_H\n#define OBSIDIAN_LIB_H\n/* see /lib/obsidian.h in source */\n#endif\n"),
        ("/usr/lib/libobsidian.txt", "libobsidian bootstrap. Source: /lib/obsidian.h and /lib/libobsidian/src/lib.rs\n"),
        ("/usr/share/obsidian/libobsidian.txt", "libobsidian provides syscall wrappers and OS ABI definitions.\n"),
    ]},
    Pkg { name: "koblem", version: "0.3.0", desc: "Koblem package manager (userland source + kernel bootstrap)", files: &[
        ("/etc/koblem.conf", "repo=local-ramfs\nformat=kob-v0\narch=x86_64\n"),
        ("/usr/share/koblem/README", "Koblem v0.3.0 bootstrap. Source: /pkg/src/koblem.rs and /userland/koblem/main.rs\n"),
        ("/bin/koblem", "userland:/userland/koblem/main.rs\n"),
    ]},
    Pkg { name: "drivers", version: "0.2.0", desc: "Kernel driver registry (PS/2, framebuffer, serial, PCI, mouse, net discovery)", files: &[
        ("/usr/share/obsidian/drivers.txt", "Drivers: ps2-keyboard, serial-com1, framebuffer, pit, pic, pci(ok), mouse(ok), net(discovery-only)\n"),
    ]},
    Pkg { name: "gfx", version: "0.1.0", desc: "Framebuffer/gfx primitives", files: &[
        ("/usr/share/obsidian/gfx.txt", "Framebuffer is real (Multiboot2 linear FB). Use gfxinfo/gfxdemo in shell.\n"),
    ]},
    Pkg { name: "wm", version: "0.4.0", desc: "Framebuffer WM/desktop (M4: panels, windows, dock, mouse drag, themes)", files: &[
        ("/usr/share/obsidian/wm.txt", "WM: software framebuffer desktop. Shell command 'desktop' or 'wm'. Esc/F1/q exits.\n"),
        ("/usr/share/obsidian/keys.txt", "Mouse: drag title bars, click dock (W/S/P), click X to close.\nKeys: F2 System, F3 Ports, F4 cycle theme, Esc/F1 exit.\n"),
    ]},
    Pkg { name: "theme", version: "0.1.0", desc: "Desktop theme seeds (dark + light)", files: &[
        ("/usr/share/obsidian/theme.txt", "Themes: obsidian-dark (default), obsidian-light. Toggle with F4 in desktop.\n"),
    ]},
    // Port metadata packages (installable manifests; actual binaries require cross-compiled runtime)
    Pkg { name: "zlib", version: "1.3.1", desc: "zlib compression library (port manifest)", files: &[
        ("/usr/share/koblem/ports/zlib.toml", "name=zlib\nversion=1.3.1\nbuild=configure+make\ndepends=\nstatus=manifest-ready\n"),
        ("/usr/share/obsidian/ports/zlib.txt", "zlib port manifest installed. Build via tools/ports.ps1 on host; runtime needs libc/sysroot.\n"),
    ]},
    Pkg { name: "openssl", version: "3.3.1", desc: "OpenSSL/libcrypto/libssl (port manifest)", files: &[
        ("/usr/share/koblem/ports/openssl.toml", "name=openssl\nversion=3.3.1\nbuild=Configure+make\ndepends=zlib\nstatus=manifest-ready\n"),
        ("/usr/share/obsidian/ports/openssl.txt", "openssl port manifest installed. Needs libc, sockets, entropy, time.\n"),
    ]},
    Pkg { name: "curl", version: "8.9.1", desc: "curl HTTP(S) client (port manifest)", files: &[
        ("/usr/share/koblem/ports/curl.toml", "name=curl\nversion=8.9.1\nbuild=cmake\ndepends=zlib,openssl\nstatus=manifest-ready\n"),
        ("/usr/share/obsidian/ports/curl.txt", "curl port manifest installed. Needs sockets/DNS/TLS runtime.\n"),
    ]},
    Pkg { name: "git", version: "2.46.0", desc: "git SCM (port manifest)", files: &[
        ("/usr/share/koblem/ports/git.toml", "name=git\nversion=2.46.0\nbuild=make\ndepends=zlib,openssl,curl\nstatus=manifest-ready\n"),
        ("/usr/share/obsidian/ports/git.txt", "git port manifest installed. Needs full POSIX process/fs/net/TLS support.\n"),
    ]},
    Pkg { name: "fastfetch", version: "2.0.0", desc: "fastfetch system info (port manifest + builtin fallback)", files: &[
        ("/usr/share/koblem/ports/fastfetch.toml", "name=fastfetch\nversion=2.0.0\nbuild=cmake\ndepends=zlib\nstatus=manifest-ready\n"),
        ("/usr/share/obsidian/ports/fastfetch.txt", "fastfetch port manifest installed. Real binary pending libc/userland runtime; use builtin 'fastfetch' command now.\n"),
        ("/bin/fastfetch", "builtin:fastfetch\n"),
    ]},
];

pub fn bootstrap() -> bool {
    let _ = ramfs::mkdir_p(0, b"/var/lib/koblem/installed");
    let _ = ramfs::mkdir_p(0, b"/var/lib/koblem/manifests");
    let _ = ramfs::mkdir_p(0, b"/usr/share/obsidian");
    let _ = ramfs::mkdir_p(0, b"/usr/share/obsidian/ports");
    let _ = ramfs::mkdir_p(0, b"/usr/share/koblem/ports");
    let _ = ramfs::mkdir_p(0, b"/usr/share/koblem/packages");
    let _ = ramfs::mkdir_p(0, b"/usr/include/obsidian");
    let _ = ramfs::mkdir_p(0, b"/usr/lib");
    let _ = ramfs::mkdir_p(0, b"/bin");
    // Seed core packages (idempotent)
    let _ = install_silent("libobsidian");
    let _ = install_silent("drivers");
    let _ = install_silent("coreutils");
    let _ = install_silent("shell");
    let _ = install_silent("koblem");
    let _ = install_silent("wm");
    let _ = install_silent("theme");
    let _ = sync_port_manifests();
    let _ = sync_kb_manifests();
    true
}

fn sync_kb_manifests() -> bool {
    let mut ok = true;
    for kb in KB_PACKAGES {
        let mut path = [0u8; 96];
        let prefix = b"/usr/share/koblem/packages/";
        path[..prefix.len()].copy_from_slice(prefix);
        let mut n = prefix.len();
        for &b in kb.name.as_bytes() { if n < path.len() { path[n] = b; n += 1; } }
        for &b in b".kb" { if n < path.len() { path[n] = b; n += 1; } }
        if ramfs::write_path(0, &path[..n], kb.manifest.as_bytes()).is_err() { ok = false; }
    }
    ok
}

fn sync_port_manifests() -> bool {
    let mut ok = true;
    for p in PORTS {
        let mut path = [0u8; 96];
        let prefix = b"/usr/share/koblem/ports/";
        path[..prefix.len()].copy_from_slice(prefix);
        let mut n = prefix.len();
        for &b in p.name.as_bytes() { if n + 5 < path.len() { path[n]=b; n+=1; } }
        for &b in b".toml" { if n < path.len() { path[n]=b; n+=1; } }
        let mut data = [0u8; 256]; let mut m=0usize;
        for s in [b"name=", p.name.as_bytes(), b"\nversion=", p.version.as_bytes(), b"\ndepends=", p.depends.as_bytes(), b"\nbuild=", p.build.as_bytes(), b"\nstatus=", p.status.as_bytes(), b"\n"].iter() {
            for &bb in *s { if m < data.len() { data[m]=bb; m+=1; } }
        }
        if ramfs::write_path(0, &path[..n], &data[..m]).is_err() { ok = false; }
    }
    ok
}

pub fn run(_cwd: usize, args: &[u8]) {
    let (sub, rest) = split_first(args);
    match sub {
        b"" | b"help" => help(),
        b"list" => list(),
        b"info" => info(rest),
        b"install" => install_cmd(rest),
        b"installed" => installed(),
        b"status" => status(),
        b"search" => search(rest),
        b"remove" => remove_cmd(rest),
        b"ports" => ports(),
        b"source" => source_cmd(rest),
        b"sync" => {
            let a = sync_port_manifests();
            let b = sync_kb_manifests();
            if a && b { console::print_line("[ok] manifests synced to /usr/share/koblem/{ports,packages}"); }
            else { console::print_line("koblem: sync partially failed"); }
        }
        b"deps" => deps(rest),
        _ => { console::print("koblem: unknown command '"); print_bytes(sub); console::print_line("'. Try: koblem help"); }
    }
}

fn help() {
    console::print_line("koblem - Obsidian package manager (v0.3.0 bootstrap)");
    console::print_line("Usage:");
    console::print_line("  koblem list                 List available packages");
    console::print_line("  koblem search <text>        Search packages");
    console::print_line("  koblem info <name>          Show package details");
    console::print_line("  koblem install <name>       Install package into ramfs");
    console::print_line("  koblem install -P <name>    Install port metadata + embedded ELF (with deps)");
    console::print_line("  koblem source <name>        Install .kb source manifest into ramfs");
    console::print_line("  koblem remove <name>        Remove install record (bootstrap mode)");
    console::print_line("  koblem installed            Show installed package records");
    console::print_line("  koblem ports                Show third-party port manifests");
    console::print_line("  koblem deps <name>          Show port dependencies");
    console::print_line("  koblem sync                 Sync port manifests to /usr/share/koblem/ports");
    console::print_line("  koblem status               Show koblem status");
}

fn status() {
    console::print_line("koblem status: bootstrap mode (ramfs-backed)");
    console::print_line("source: /pkg/src/koblem.rs (pkg folder is package manager source of truth)");
    console::print_line("repo: local-ramfs (embedded manifest)");
    console::print_line("install db: /var/lib/koblem/installed");
    console::print_line("ports: zlib, fastfetch, openssl, curl, git (manifests tracked)");
    console::print_line("note: 'install -P' writes host-cross-compiled ELF images into ramfs; exec them from the shell.");
    console::print_line(".kb source packages: tools/koblem-source.ps1 -Name <name> -Fetch -Build -Install");
}

fn list() {
    console::print_line("Available packages:");
    for p in PKGS {
        console::print("  - "); console::print(p.name); console::print(" "); console::print(p.version);
        console::print("  - "); console::print_line(p.desc);
    }
}

fn ports() {
    console::print_line("Ports (dependency order):");
    for p in PORTS {
        console::print("  - "); console::print(p.name); console::print(" "); console::print(p.version);
        console::print("  deps="); console::print(p.depends);
        console::print("  build="); console::print(p.build);
        console::print("  ["); console::print(p.status); console::print_line("]");
    }
    console::print_line("Installed ELF images (after 'koblem install -P <name>'):");
    for bin in PORT_BINARIES {
        console::print("  - "); console::print(bin.path);
        if ramfs::resolve(0, bin.path.as_bytes()).is_some() {
            console::print_line(" [installed]");
        } else {
            console::print_line(" [not installed]");
        }
    }
    console::print_line("Run with: exec /bin/zlib-test  |  exec /bin/git-lite --version");
}

fn source_cmd(args: &[u8]) {
    let (name, _) = split_first(args);
    if name.is_empty() { console::print_line("usage: koblem source <name>"); return; }
    let Some(kb) = KB_PACKAGES.iter().find(|k| k.name.as_bytes() == name) else {
        console::print_line("koblem: no .kb package with that name"); return;
    };
    let _ = ramfs::mkdir_p(0, b"/usr/share/koblem/packages");
    let mut path = [0u8; 96];
    let prefix = b"/usr/share/koblem/packages/";
    path[..prefix.len()].copy_from_slice(prefix);
    let mut n = prefix.len();
    for &b in kb.name.as_bytes() { if n < path.len() { path[n] = b; n += 1; } }
    for &b in b".kb" { if n < path.len() { path[n] = b; n += 1; } }
    match ramfs::write_path(0, &path[..n], kb.manifest.as_bytes()) {
        Ok(_) => {
            console::print("[ok] installed "); print_bytes(&path[..n]); console::print_line("");
            console::print_line("host build: powershell -ExecutionPolicy Bypass -File .\\tools\\koblem-source.ps1 -Name ");
            print_bytes(name); console::print_line(" -Fetch -Build -Install");
        }
        Err(_) => console::print_line("koblem: .kb manifest install failed"),
    }
}

fn deps(args: &[u8]) {
    let (name, _) = split_first(args);
    if name.is_empty() { console::print_line("usage: koblem deps <name>"); return; }
    for p in PORTS {
        if p.name.as_bytes() == name {
            console::print(p.name); console::print(" deps: "); console::print_line(p.depends);
            console::print("build: "); console::print_line(p.build);
            console::print("status: "); console::print_line(p.status);
            return;
        }
    }
    console::print_line("koblem: port not found");
}

fn search(args: &[u8]) {
    let (needle, _) = split_first(args);
    if needle.is_empty() { list(); ports(); return; }
    console::print("Search results for: "); print_bytes(needle); console::print_line("");
    let mut found = false;
    for p in PKGS {
        if contains(p.name.as_bytes(), needle) || contains(p.desc.as_bytes(), needle) {
            found = true;
            console::print("  [pkg] "); console::print(p.name); console::print(" "); console::print(p.version);
            console::print(" - "); console::print_line(p.desc);
        }
    }
    for p in PORTS {
        if contains(p.name.as_bytes(), needle) || contains(p.status.as_bytes(), needle) || contains(p.depends.as_bytes(), needle) {
            found = true;
            console::print("  [port] "); console::print(p.name); console::print(" "); console::print_line(p.version);
        }
    }
    if !found { console::print_line("  (no matches)"); }
}

fn info(args: &[u8]) {
    let (name, _) = split_first(args);
    if name.is_empty() { console::print_line("usage: koblem info <name>"); return; }
    if let Some(p) = find_pkg(name) {
        console::print("Name: "); console::print_line(p.name);
        console::print("Version: "); console::print_line(p.version);
        console::print("Description: "); console::print_line(p.desc);
        console::print_line("Files:");
        for (path, _) in p.files { console::print("  - "); console::print_line(path); }
        return;
    }
    for p in PORTS { if p.name.as_bytes() == name { console::print("Port: "); console::print_line(p.name); console::print("Version: "); console::print_line(p.version); console::print("Depends: "); console::print_line(p.depends); console::print("Build: "); console::print_line(p.build); console::print("Status: "); console::print_line(p.status); return; } }
    console::print_line("koblem: package not found");
}

fn install_cmd(args: &[u8]) {
    let (name, rest) = split_first(args);
    if name == b"-S" || name == b"--source" {
        source_cmd(rest);
        return;
    }
    let actual = if name == b"-P" || name == b"--port" { let (n, _) = split_first(rest); n } else { name };
    if actual.is_empty() { console::print_line("usage: koblem install [-P] <name>"); return; }
    let name_str = match core::str::from_utf8(actual) { Ok(s) => s, Err(_) => { console::print_line("koblem: bad name"); return; } };
    let Some(p) = PKGS.iter().find(|p| p.name == name_str) else {
        // port manifest may exist without package entry
        for port in PORTS { if port.name == name_str { console::print_line("koblem: port manifest exists but no installable package record; run 'koblem sync' and check host build scripts."); return; } }
        console::print_line("koblem: package not found"); return;
    };
    if install_silent(name_str) {
        console::print("[ok] installed "); console::print(p.name); console::print(" "); console::print_line(p.version);
        if is_port(name_str) {
            if install_port_binary(name_str, 0) {
                console::print_line("note: dependency records + ELF binaries installed; use 'exec /bin/<binary>'.");
            } else {
                console::print_line("warning: package metadata installed but ELF install failed (ramfs/blob capacity).");
            }
        }
    } else {
        console::print_line("koblem: install failed");
    }
}

fn is_port(name: &str) -> bool { PORTS.iter().any(|p| p.name == name) }

fn install_port_binary(name: &str, depth: usize) -> bool {
    if depth > 8 { return false; }
    if let Some(port) = PORTS.iter().find(|p| p.name == name) {
        if port.depends != "-" {
            for dep in port.depends.split(',') {
                let dep = dep.trim();
                if !dep.is_empty() {
                    let _ = install_silent(dep);
                    if !install_port_binary(dep, depth + 1) { return false; }
                }
            }
        }
    }
    let Some(bin) = PORT_BINARIES.iter().find(|b| b.name == name) else { return true; };
    match ramfs::write_path(0, bin.path.as_bytes(), bin.bytes) {
        Ok(_) => {
            console::print("  [ok] "); console::print(bin.path);
            console::print(" ("); console::print(bin.note); console::print_line(")");
            true
        }
        Err(_) => false,
    }
}

fn remove_cmd(args: &[u8]) {
    let (name, _) = split_first(args);
    if name.is_empty() { console::print_line("usage: koblem remove <name>"); return; }
    let mut path = [0u8; 96];
    let prefix = b"/var/lib/koblem/installed/";
    path[..prefix.len()].copy_from_slice(prefix);
    let mut n = prefix.len();
    for &b in name { if n + 1 < path.len() { path[n] = b; n += 1; } }
    let rec = &path[..n];
    match ramfs::write_path(0, rec, b"removed\n") {
        Ok(_) => { console::print("[ok] removed record "); print_bytes(name); console::print_line(" (bootstrap mode)"); }
        Err(_) => { console::print_line("koblem: package record not found"); }
    }
}

fn install_silent(name: &str) -> bool {
    let Some(p) = PKGS.iter().find(|p| p.name == name) else { return false; };
    let _ = ramfs::mkdir_p(0, b"/var/lib/koblem/installed");
    let _ = ramfs::mkdir_p(0, b"/usr/share/obsidian");
    let _ = ramfs::mkdir_p(0, b"/usr/include/obsidian");
    let _ = ramfs::mkdir_p(0, b"/usr/lib");
    let _ = ramfs::mkdir_p(0, b"/bin");

    for (path, content) in p.files {
        if ramfs::write_path(0, path.as_bytes(), content.as_bytes()).is_err() { return false; }
    }

    let mut rec_path = [0u8; 96];
    let prefix = b"/var/lib/koblem/installed/";
    rec_path[..prefix.len()].copy_from_slice(prefix);
    let mut n = prefix.len();
    for &b in p.name.as_bytes() { if n + 1 < rec_path.len() { rec_path[n] = b; n += 1; } }
    let rec = &rec_path[..n];
    let mut data = [0u8; 160];
    let mut m = 0usize;
    for s in [b"name=", p.name.as_bytes(), b"\nversion=", p.version.as_bytes(), b"\nstatus=installed\n"].iter() {
        for &b in *s { if m < data.len() { data[m] = b; m += 1; } }
    }
    let _ = ramfs::write_path(0, rec, &data[..m]);
    true
}

fn installed() {
    let path = b"/var/lib/koblem/installed";
    let Some(idx) = ramfs::resolve(0, path) else { console::print_line("(no packages installed)"); return; };
    if ramfs::node_kind(idx) != ramfs::NodeKind::Dir { console::print_line("(install db missing)"); return; }
    let mut any = false;
    if let Some(it) = ramfs::list_dir(idx) {
        for child in it {
            any = true;
            let name = ramfs::node_name(child);
            console::print("- "); print_bytes(name);
            if let Some(data) = ramfs::read_file(child) {
                console::print("  [");
                let mut shown = 0usize;
                for &b in data { if b == b'\n' { break; } console::putc(b); shown += 1; if shown > 40 { break; } }
                console::print_line("]");
            } else { console::print_line(""); }
        }
    }
    if !any { console::print_line("(no packages installed)"); }
}

fn find_pkg(name: &[u8]) -> Option<&'static Pkg> {
    for p in PKGS { if p.name.as_bytes() == name { return Some(p); } }
    None
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() { return true; }
    if needle.len() > hay.len() { return false; }
    let mut i = 0usize;
    while i + needle.len() <= hay.len() {
        if &hay[i..i+needle.len()] == needle { return true; }
        i += 1;
    }
    false
}

fn split_first(s: &[u8]) -> (&[u8], &[u8]) {
    let mut i = 0;
    while i < s.len() && s[i] != b' ' && s[i] != b'\t' { i += 1; }
    let cmd = &s[..i];
    while i < s.len() && (s[i] == b' ' || s[i] == b'\t') { i += 1; }
    (cmd, &s[i..])
}
fn print_bytes(b: &[u8]) { for &c in b { console::putc(c); } }
