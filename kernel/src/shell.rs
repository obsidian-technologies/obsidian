use crate::arch::x86_64::halt;
use crate::console;
use crate::drivers::{keyboard, serial};
use crate::fs::ramfs::{self, NodeKind};

pub fn run() -> ! {
    let mut cwd: usize = ramfs::root();
    let mut line = [0u8; 128];
    let mut len: usize = 0;

    prompt(cwd);

    loop {
        // Drain keyboard buffer (filled by IRQ1 handler)
        let mut got = false;
        while let Some(ch) = keyboard::pop_char() {
            got = true;
            handle_char(ch, &mut line, &mut len, &mut cwd);
        }

        // Also accept serial input (works with `qemu -serial stdio`, and is handy when GUI keyboard focus is flaky)
        while let Some(b) = serial::try_read_byte() {
            let ch = match b {
                b'\r' | b'\n' => b'\n',
                0x7f | 0x08 => 8,
                0x20..=0x7e => b,
                _ => continue,
            };
            got = true;
            handle_char(ch, &mut line, &mut len, &mut cwd);
        }

        if !got {
            halt(); // wait for next interrupt (timer/keyboard)
        }
    }
}

fn handle_char(ch: u8, line: &mut [u8; 128], len: &mut usize, cwd: &mut usize) {
    match ch {
        b'\n' => {
            console::putc(b'\n');
            execute_line(&line[..*len], cwd);
            *len = 0;
            prompt(*cwd);
        }
        8 => { // backspace
            if *len > 0 {
                *len -= 1;
                console::putc(8);
                console::putc(b' ');
                console::putc(8);
            }
        }
        b'\t' => { /* ignore for now */ }
        _ => {
            if *len + 1 < line.len() {
                line[*len] = ch;
                *len += 1;
                console::putc(ch);
            }
        }
    }
}

fn prompt(cwd: usize) {
    console::set_color(0xFF34D399, 0x000B0F14);
    console::print("obsidian");
    console::set_color(0x0094A3B8, 0x000B0F14);
    console::print(":");
    console::set_color(0x007DD3FC, 0x000B0F14);
    print_path(cwd);
    console::set_color(0x00E6EDF3, 0x000B0F14);
    console::print("$ ");
}

fn print_path(cwd: usize) {
    let mut buf = [0u8; 128];
    let n = ramfs::path_of(cwd, &mut buf);
    for b in &buf[..n] { console::putc(*b); }
}

fn execute_line(line: &[u8], cwd_mut: &mut usize) {
    let line = trim(line);
    if line.is_empty() { return; }
    let (cmd, args) = split_first(line);
    let (cmd, args) = if cmd == b"sudo" { split_first(args) } else { (cmd, args) };
    match cmd {
        b"help" => cmd_help(),
        b"clear" => { console::clear(); }
        b"echo" => { print_bytes(args); console::print_line(""); }
        b"pwd" => { print_path(*cwd_mut); console::print_line(""); }
        b"ls" => cmd_ls(*cwd_mut, args),
        b"cd" => cmd_cd(cwd_mut, args),
        b"mkdir" | b"omake" => cmd_omake(*cwd_mut, args),
        b"cat" => cmd_cat(*cwd_mut, args),
        b"write" => cmd_write(*cwd_mut, args),
        b"touch" => cmd_touch(*cwd_mut, args),
        b"rm" => { console::print_line("rm: not implemented yet (M2 ramfs minimal)"); }
        b"stat" => cmd_stat(*cwd_mut, args),
        b"uptime" => cmd_uptime(),
        b"ticks" => { print_u64(crate::interrupts::idt::ticks()); console::print_line(""); }
        b"mem" => cmd_mem(),
        b"pmm" => cmd_pmm(),
        b"heaptest" => cmd_heaptest(),
        b"syscall" => cmd_syscall(args),
        b"ps" | b"sched" => { crate::sched::dump_to_console(); }
        b"koblem" => crate::pkg::koblem::run(*cwd_mut, args),
        b"exec" => cmd_exec(*cwd_mut, args),
        b"zlib-test" | b"openssl-info" | b"curl-info" | b"git-lite" | b"fastfetch.elf" => {
            exec_port(*cwd_mut, cmd, args)
        }
        b"ports" => cmd_ports(args),
        b"fastfetch" => cmd_fastfetch(),
        b"uname" => cmd_uname(),
        b"gfxinfo" => cmd_gfxinfo(),
        b"gfxdemo" => cmd_gfxdemo(),
        b"drivers" => cmd_drivers(),
        b"pci" => cmd_pci(),
        b"net" | b"netstat" => crate::drivers::net::print_status(),
        b"desktop" | b"wm" => {
            crate::gui_desktop::run();
            console::clear();
        }
        b"version" => { console::print_line("Obsidian OS v0.4.0-m4-dev (Rust + C)"); }
        b"panic" => { panic!("manual panic requested from shell"); }
        _ => {
            console::print("unknown command: ");
            print_bytes(cmd);
            console::print_line(" (try 'help')");
        }
    }
}

fn cmd_help() {
    console::print_line("Obsidian shell (M2) - commands:");
    console::print_line("  help                 Show this help");
    console::print_line("  clear                Clear screen");
    console::print_line("  echo <text>          Print text");
    console::print_line("  pwd                  Print current directory");
    console::print_line("  ls [path]            List directory");
    console::print_line("  cd <path>            Change directory");
    console::print_line("  mkdir <path>         Create directory (alias: omake)");
    console::print_line("  touch <path>         Create empty file");
    console::print_line("  cat <path>           Show file contents");
    console::print_line("  write <path> <text>  Write text to a file");
    console::print_line("  stat <path>          Show node info");
    console::print_line("  uptime               Show PIT ticks/seconds");
    console::print_line("  mem / pmm            Memory info");
    console::print_line("  heaptest             Test kernel heap (Box/Vec)");
    console::print_line("  ps                   Show scheduler tasks");
    console::print_line("  syscall <n>          Test syscall dispatcher (0,3,5,6,7)");
    console::print_line("  koblem <cmd>         Package manager (list/install/info/ports)");
    console::print_line("  exec <path> [args]   Run an installed ELF in ring3 (int 0x80 syscalls)");
    console::print_line("  zlib-test            Shortcut for exec /bin/zlib-test (after koblem install -P zlib)");
    console::print_line("  fastfetch.elf        Shortcut for exec /bin/fastfetch.elf");
    console::print_line("  openssl-info         Shortcut for exec /bin/openssl-info");
    console::print_line("  curl-info            Shortcut for exec /bin/curl-info");
    console::print_line("  git-lite [cmd]       Shortcut for exec /bin/git-lite (version/init/status)");
    console::print_line("  ports                Show port status (zlib/fastfetch/openssl/curl/git)");
    console::print_line("  fastfetch            System info (builtin; port manifest tracked by koblem)");
    console::print_line("  uname                Show kernel/system info");
    console::print_line("  gfxinfo              Show framebuffer info");
    console::print_line("  gfxdemo              Draw framebuffer demo (real FB)");
    console::print_line("  drivers              Show driver status");
    console::print_line("  pci                  List enumerated PCI devices");
    console::print_line("  net / netstat        Show PCI NIC/Wi-Fi discovery status");
    console::print_line("  desktop / wm         Launch framebuffer WM/desktop (Esc/F1 to exit)");
    console::print_line("  version / panic      Version / debug panic");
}

fn cmd_ls(cwd: usize, args: &[u8]) {
    let target = if args.is_empty() { cwd } else {
        match ramfs::resolve(cwd, args) { Some(i) => i, None => { console::print_line("ls: not found"); return; } }
    };
    match ramfs::node_kind(target) {
        NodeKind::Dir => {
            if let Some(it) = ramfs::list_dir(target) {
                for idx in it {
                    let name = ramfs::node_name(idx);
                    match ramfs::node_kind(idx) {
                        NodeKind::Dir => { console::set_color(0x007DD3FC, 0x000B0F14); print_bytes(name); console::print_line("/"); console::set_color(0x00E6EDF3, 0x000B0F14); }
                        NodeKind::File => { print_bytes(name); console::print_line(""); }
                        NodeKind::None => {}
                    }
                }
            }
        }
        NodeKind::File => { print_bytes(ramfs::node_name(target)); console::print_line(""); }
        NodeKind::None => { console::print_line("ls: not found"); }
    }
}

fn cmd_cd(cwd: &mut usize, args: &[u8]) {
    let path = if args.is_empty() { b"/" } else { args };
    match ramfs::resolve(*cwd, path) {
        Some(idx) if ramfs::node_kind(idx) == NodeKind::Dir => *cwd = idx,
        Some(_) => console::print_line("cd: not a directory"),
        None => console::print_line("cd: not found"),
    }
}

fn cmd_omake(cwd: usize, args: &[u8]) {
    if args.is_empty() { console::print_line("usage: omake <path>"); return; }
    match ramfs::mkdir_p(cwd, args) {
        Ok(_) => { console::print("[ok] created "); print_bytes(args); console::print_line(""); }
        Err(e) => { console::print("omake: "); console::print_line(e); }
    }
}

fn cmd_touch(cwd: usize, args: &[u8]) {
    if args.is_empty() { console::print_line("usage: touch <path>"); return; }
    let (parent, name) = split_parent(args);
    let parent_idx = match ramfs::resolve(cwd, parent) { Some(i) => i, None => { console::print_line("touch: parent not found"); return; } };
    let name = if name.is_empty() { args } else { name };
    match ramfs::touch(parent_idx, name) {
        Ok(_) => console::print_line("[ok] touched"),
        Err(e) => { console::print("touch: "); console::print_line(e); }
    }
}

fn cmd_cat(cwd: usize, args: &[u8]) {
    if args.is_empty() { console::print_line("usage: cat <path>"); return; }
    match ramfs::resolve(cwd, args) {
        Some(idx) => match ramfs::node_kind(idx) {
            NodeKind::File => {
                if let Some(data) = ramfs::read_file(idx) { for &b in data { console::putc(b); } console::print_line(""); }
            }
            NodeKind::Dir => console::print_line("cat: is a directory"),
            NodeKind::None => console::print_line("cat: not found"),
        },
        None => console::print_line("cat: not found"),
    }
}

fn cmd_write(cwd: usize, args: &[u8]) {
    let (path, text) = split_first(args);
    if path.is_empty() || text.is_empty() { console::print_line("usage: write <path> <text>"); return; }
    let (parent, name) = split_parent(path);
    let parent_idx = match ramfs::resolve(cwd, parent) { Some(i) => i, None => { console::print_line("write: parent not found"); return; } };
    if ramfs::node_kind(parent_idx) != NodeKind::Dir { console::print_line("write: parent not a directory"); return; }
    let name = if name.is_empty() { path } else { name };
    match ramfs::touch(parent_idx, name) {
        Ok(idx) => match ramfs::write_file(idx, text) {
            Ok(_) => console::print_line("[ok] written"),
            Err(e) => { console::print("write: "); console::print_line(e); }
        },
        Err(e) => { console::print("write: "); console::print_line(e); }
    }
}

fn cmd_stat(cwd: usize, args: &[u8]) {
    if args.is_empty() { console::print_line("usage: stat <path>"); return; }
    match ramfs::resolve(cwd, args) {
        Some(idx) => {
            console::print("path: "); print_bytes(args); console::print_line("");
            console::print("kind: "); console::print_line(match ramfs::node_kind(idx) { NodeKind::Dir => "dir", NodeKind::File => "file", NodeKind::None => "none" });
            console::print("name: "); print_bytes(ramfs::node_name(idx)); console::print_line("");
            if ramfs::node_kind(idx) == NodeKind::File {
                console::print("size: "); print_u64(ramfs::file_size(idx) as u64); console::print_line(" bytes");
            }
        }
        None => console::print_line("stat: not found"),
    }
}

fn cmd_uptime() {
    let t = crate::interrupts::idt::ticks();
    console::print("ticks: "); print_u64(t);
    console::print(" (100Hz ~= "); print_u64(t / 100); console::print_line("s)");
}

fn cmd_mem() {
    console::print("heap start: 0x"); print_hex(crate::mm::heap::heap_start() as u64); console::print_line("");
    console::print_line("heap size: 1 MiB (bump, static, M2 bootstrap)");
    console::print("pmm free pages (tracked 512MiB): "); print_u64(crate::mm::pmm::total_free_pages() as u64); console::print_line("");
}

fn cmd_pmm() {
    console::print("PMM initialized: "); console::print_line(if crate::mm::pmm::is_initialized() { "yes" } else { "no" });
    console::print_line("Tracked range: first 512 MiB, 4KiB pages");
    console::print("Free pages: "); print_u64(crate::mm::pmm::total_free_pages() as u64);
    console::print(" ("); print_u64((crate::mm::pmm::total_free_pages() * 4) as u64); console::print_line(" KiB)");
}

fn cmd_heaptest() {
    use alloc::boxed::Box;
    use alloc::vec::Vec;
    let b = Box::new(0xDEADBEEFu64);
    console::print("Box<u64> = 0x"); print_hex(*b); console::print_line("");
    let mut v: Vec<u32> = Vec::new();
    for i in 0..8 { v.push(i * 10); }
    console::print("Vec<u32> len="); print_u64(v.len() as u64); console::print(" values:");
    for n in v.iter() { console::print(" "); print_u64(*n as u64); }
    console::print_line("");
    console::print_line("[ok] heap allocation works");
}

fn cmd_syscall(args: &[u8]) {
    let (n_s, _rest) = split_first(args);
    if n_s.is_empty() { console::print_line("usage: syscall <num>  (0=write,3=mkdir,5=ticks,6=sbrk,7=fbinfo)"); return; }
    let Some(n) = parse_u64(n_s) else { console::print_line("syscall: bad number"); return; };
    match n {
        0 => { let msg = "syscall(0,write): hello from int 0x80 path\n"; let r = crate::syscall::ksys_write(msg); console::print("ret="); print_i64(r); console::print_line(""); }
        3 => { let path = "/tmp/syscall-dir"; let r = crate::syscall::ksys_mkdir(path); console::print("mkdir ret="); print_i64(r); console::print_line(""); }
        5 => { let r = crate::syscall::ksys_ticks(); console::print("ticks="); print_i64(r); console::print_line(""); }
        6 => { let before = crate::syscall::ksys_sbrk(0); let after = crate::syscall::ksys_sbrk(4096); console::print("sbrk before=0x"); print_hex(before as u64); console::print(" after=0x"); print_hex(after as u64); console::print_line(""); }
        7 => {
            let mut info = crate::syscall::FbInfo { addr:0, pitch:0, width:0, height:0, bpp:0, _pad:[0;3] };
            let r = crate::syscall::ksys_fbinfo((&mut info as *mut crate::syscall::FbInfo) as usize);
            console::print("ret="); print_i64(r); console::print(" fb="); print_u32(info.width); console::print("x"); print_u32(info.height); console::print(" bpp="); print_u64(info.bpp as u64); console::print_line("");
        }
        _ => { console::print("syscall: unhandled test number "); print_u64(n); console::print_line(""); }
    }
}

fn cmd_exec(cwd: usize, args: &[u8]) {
    let (path, rest) = split_first(args);
    if path.is_empty() {
        console::print_line("usage: exec <path> [args...]");
        return;
    }
    exec_file(cwd, path, path, rest);
}

fn exec_port(cwd: usize, name: &[u8], args: &[u8]) {
    let mut path = [0u8; 40];
    let prefix = b"/bin/";
    path[..prefix.len()].copy_from_slice(prefix);
    let mut n = prefix.len();
    for &b in name {
        if n >= path.len() { break; }
        path[n] = b;
        n += 1;
    }
    exec_file(cwd, &path[..n], name, args);
}

fn exec_file(cwd: usize, path: &[u8], argv0: &[u8], args: &[u8]) {
    let Some(idx) = ramfs::resolve(cwd, path) else {
        console::print("exec: not found: "); print_bytes(path); console::print_line("");
        return;
    };
    if ramfs::node_kind(idx) != NodeKind::File {
        console::print_line("exec: not a file");
        return;
    }
    let Some(elf) = ramfs::read_file(idx) else {
        console::print_line("exec: cannot read file");
        return;
    };

    let mut argv: [&[u8]; 16] = [b""; 16];
    let mut count = 0usize;
    argv[count] = argv0;
    count += 1;
    let mut rest = args;
    while count < argv.len() {
        let (tok, next) = split_first(rest);
        if tok.is_empty() { break; }
        argv[count] = tok;
        count += 1;
        rest = next;
    }

    console::print("exec: starting "); print_bytes(path); console::print_line("");
    match crate::process::exec(elf, &argv[..count]) {
        Ok(code) => {
            console::print("exec: exited with code "); print_i64(code); console::print_line("");
        }
        Err(e) => {
            console::print("exec: failed: "); console::print_line(e);
        }
    }
}

fn cmd_gfxinfo() {
    if let Some(fb) = crate::framebuffer::info() {
        console::print("fb: "); print_u32(fb.width); console::print("x"); print_u32(fb.height); console::print("x"); print_u32(fb.bpp as u32);
        console::print(" pitch="); print_u32(fb.pitch);
        console::print(" addr=0x"); print_hex(fb.addr);
        console::print(" type="); print_u64(fb.fb_type as u64);
        console::print_line("");
    } else {
        console::print_line("gfxinfo: no framebuffer (VGA text fallback)");
    }
}

fn cmd_gfxdemo() {
    if crate::framebuffer::info().is_none() { console::print_line("gfxdemo: no linear framebuffer"); return; }
    let fb = crate::framebuffer::info().unwrap();
    let w = fb.width; let h = fb.height;
    let panel_w = 260u32.min(w.saturating_sub(40));
    let panel_h = 120u32.min(h.saturating_sub(40));
    let x0 = w.saturating_sub(panel_w + 20);
    let y0 = 20u32;
    crate::framebuffer::fill_rect(x0, y0, panel_w, panel_h, crate::framebuffer::Color(0x00111A24));
    crate::framebuffer::draw_rect(x0, y0, panel_w, panel_h, crate::framebuffer::Color(0x0038BDF8));
    let mut x = 0u32;
    while x < panel_w.saturating_sub(20) {
        let c = 0x00202020 + (x & 0xFF) + ((x & 0xFF) << 8);
        crate::framebuffer::fill_rect(x0 + 10 + x, y0 + 40, 1, 20, crate::framebuffer::Color(c));
        x += 1;
    }
    crate::framebuffer::fill_rect(x0 + 10, y0 + 70, 28, 28, crate::framebuffer::Color(0x00F87171));
    crate::framebuffer::fill_rect(x0 + 46, y0 + 70, 28, 28, crate::framebuffer::Color(0x0034D399));
    crate::framebuffer::fill_rect(x0 + 82, y0 + 70, 28, 28, crate::framebuffer::Color(0x007DD3FC));
    crate::framebuffer::fill_rect(x0 + 118, y0 + 70, 28, 28, crate::framebuffer::Color(0xFFFBBF24));
    console::print_line("[ok] framebuffer demo drawn (top-right).");
}

fn cmd_drivers() {
    crate::drivers::registry::print_status();
}

fn cmd_pci() {
    let count = crate::drivers::pci::count();
    console::print("PCI devices: "); print_u32(count as u32); console::print_line("");
    for i in 0..count {
        let Some(d) = crate::drivers::pci::get(i) else { continue };
        console::print("  "); print_u32(d.bus as u32); console::print(":"); print_u32(d.slot as u32);
        console::print("."); print_u32(d.func as u32);
        console::print("  vendor=0x"); print_hex(d.vendor_id as u64);
        console::print(" device=0x"); print_hex(d.device_id as u64);
        console::print("  "); console::print_line(crate::drivers::pci::class_name(d.class, d.subclass));
    }
    if count == 0 { console::print_line("  (no devices enumerated)"); }
}

fn split_parent(path: &[u8]) -> (&[u8], &[u8]) {
    let mut last_slash: Option<usize> = None;
    let mut i = 0;
    while i < path.len() { if path[i] == b'/' { last_slash = Some(i); } i += 1; }
    match last_slash { None => (b".", path), Some(0) => (b"/", &path[1..]), Some(pos) => (&path[..pos], &path[pos+1..]) }
}

fn trim(s: &[u8]) -> &[u8] {
    let mut start = 0; let mut end = s.len();
    while start < end && (s[start] == b' ' || s[start] == b'\t') { start += 1; }
    while end > start && (s[end-1] == b' ' || s[end-1] == b'\t' || s[end-1] == b'\r') { end -= 1; }
    &s[start..end]
}

fn split_first(s: &[u8]) -> (&[u8], &[u8]) {
    let mut i = 0;
    while i < s.len() && s[i] != b' ' && s[i] != b'\t' { i += 1; }
    let cmd = &s[..i];
    while i < s.len() && (s[i] == b' ' || s[i] == b'\t') { i += 1; }
    (cmd, &s[i..])
}

fn parse_u64(s: &[u8]) -> Option<u64> {
    if s.is_empty() { return None; }
    let mut v: u64 = 0;
    for &b in s { if b < b'0' || b > b'9' { return None; } v = v.checked_mul(10)?.checked_add((b - b'0') as u64)?; }
    Some(v)
}

fn print_bytes(b: &[u8]) { for &c in b { console::putc(c); } }

fn print_u32(v: u32) { print_u64(v as u64); }
fn print_u64(mut v: u64) {
    let mut buf = [0u8; 20]; let mut i = 20usize;
    if v == 0 { console::putc(b'0'); return; }
    while v > 0 && i > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    while i < 20 { console::putc(buf[i]); i += 1; }
}
fn print_i64(v: i64) {
    if v < 0 { console::putc(b'-'); print_u64((-(v as i128)) as u64); } else { print_u64(v as u64); }
}
fn print_hex(v: u64) {
    let hex = b"0123456789ABCDEF";
    let mut started = false;
    let mut i = 60i32;
    while i >= 0 { let nib = ((v >> i) & 0xF) as usize; if nib != 0 || started || i == 0 { started = true; console::putc(hex[nib]); } i -= 4; }
}




fn cmd_uname() {
    let mut u = crate::syscall::UtsName::default();
    let r = crate::syscall::dispatch(crate::syscall::SYS_UNAME, (&mut u as *mut _ as u64), 0, 0, 0, 0);
    if r < 0 { console::print_line("uname: failed"); return; }
    fn pz(b: &[u8]) { for &c in b { if c == 0 { break; } console::putc(c); } }
    pz(&u.sysname); console::putc(b' '); pz(&u.nodename); console::putc(b' '); pz(&u.release); console::putc(b' '); pz(&u.version); console::putc(b' '); pz(&u.machine); console::print_line("");
}

fn cmd_ports(_args: &[u8]) {
    console::print_line("Ports (koblem source-of-truth):");
    console::print_line("  1. zlib      1.3.1   [upstream core]  exec /bin/zlib-test");
    console::print_line("  2. fastfetch 2.0.0   [native frontend, upstream pending]");
    console::print_line("  3. openssl   3.3.1   [bootstrap probe, upstream pending]");
    console::print_line("  4. curl      8.9.1   [bootstrap probe; no sockets/DNS/TLS yet]");
    console::print_line("  5. git       2.46.0  [git-lite; network clone pending]");
    console::print_line("Use: koblem ports | koblem source zlib | koblem install -P zlib");
    console::print_line("Host source build: powershell -ExecutionPolicy Bypass -File .\\tools\\koblem-source.ps1 -Name zlib -Fetch -Build -Install");
}

fn cmd_fastfetch() {
    let mut u = crate::syscall::UtsName::default();
    let _ = crate::syscall::dispatch(crate::syscall::SYS_UNAME, (&mut u as *mut _ as u64), 0, 0, 0, 0);
    fn pz(b: &[u8]) { for &c in b { if c == 0 { break; } console::putc(c); } }
    console::print_line("        .--.        obsidian@obsidian");
    console::print_line("       |o_o |       -------------------");
    console::print("       |:_/ |       OS: "); pz(&u.sysname); console::print(" "); pz(&u.machine); console::print_line("");
    console::print("      //   \\ \\      Kernel: "); pz(&u.release); console::print_line("");
    console::print("     (|     | )     Version: "); pz(&u.version); console::print_line("");
    console::print("    /'\\_   _/\\     Uptime: "); cmd_uptime_inline(); console::print_line("");
    console::print("    \\___)=(___/     Shell: obsidian-sh (bootstrap)");
    console::print_line("");
    console::print("                    PkgMgr: koblem v0.3.0 (ports tracked)");
    console::print_line("");
    console::print_line("                    Memory: see 'mem' / 'pmm'");
    console::print_line("                    Display: use 'gfxinfo'");
    console::print_line("                    Ports: zlib fastfetch openssl curl git (manifests)");
}

fn cmd_uptime_inline() {
    let ticks = crate::interrupts::idt::ticks();
    let secs = ticks / 100;
    let mins = secs / 60;
    let rem = secs % 60;
    print_u64(mins); console::print("m "); print_u64(rem); console::print("s");
}
