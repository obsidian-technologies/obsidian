// Network driver discovery (M4 foundation).
// PCI NIC detection is real; full Ethernet/Wi-Fi data-path, firmware loading,
// 802.11 association, and TCP/IP are still planned. No support is claimed
// until a link is proven in QEMU or on hardware.

use crate::console;
use crate::drivers::pci::{self, PciDevice};

/// PCI enumeration is performed once by `drivers::pci::init()` during boot.
/// This registers the network discovery layer without rescanning the bus.
pub fn init() -> bool { true }

pub fn ethernet() -> Option<PciDevice> { pci::find(0x02, Some(0x00)) }

pub fn wireless() -> Option<PciDevice> { pci::find(0x02, Some(0x80)) }

pub fn print_status() {
    console::print_line("Network stack: discovery/bootstrap only");
    console::print("PCI devices: "); print_usize(pci::count()); console::print_line("");

    if let Some(d) = ethernet() {
        console::print("  ethernet: ");
        print_device(d);
    } else {
        console::print_line("  ethernet: none found");
    }

    if let Some(d) = wireless() {
        console::print("  wifi:     ");
        print_device(d);
        console::print_line("    needs firmware + 802.11/WPA supplicant (not implemented)");
    } else {
        console::print_line("  wifi:     no PCI Wi-Fi adapter found (USB Wi-Fi not scanned yet)");
    }

    console::print_line("  sockets/DNS/TCP/TLS: not implemented (curl/git network ports blocked)");
}

fn print_device(d: PciDevice) {
    console::print("bus "); print_u8(d.bus);
    console::print(" slot "); print_u8(d.slot);
    console::print(" func "); print_u8(d.func);
    console::print(" vendor 0x"); print_hex16(d.vendor_id);
    console::print(" device 0x"); print_hex16(d.device_id);
    console::print(" ["); console::print(pci::class_name(d.class, d.subclass)); console::print_line("]");
}

fn print_usize(mut v: usize) {
    if v == 0 { console::putc(b'0'); return; }
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    while v > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    for &b in &buf[i..] { console::putc(b); }
}

fn print_u8(mut v: u8) {
    if v == 0 { console::putc(b'0'); return; }
    let mut buf = [0u8; 3];
    let mut i = buf.len();
    while v > 0 { i -= 1; buf[i] = b'0' + (v % 10); v /= 10; }
    for &b in &buf[i..] { console::putc(b); }
}

fn print_hex16(v: u16) {
    let hex = b"0123456789ABCDEF";
    for shift in [12i32, 8, 4, 0] {
        console::putc(hex[((v >> shift) & 0xF) as usize]);
    }
}
