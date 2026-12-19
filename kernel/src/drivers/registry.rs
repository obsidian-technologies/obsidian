use crate::console;

pub struct DriverInfo {
    pub name: &'static str,
    pub state: &'static str,
    pub note: &'static str,
}

pub fn registry() -> &'static [DriverInfo] {
    &[
        DriverInfo { name: "serial", state: "ok", note: "COM1 debug + input fallback" },
        DriverInfo { name: "keyboard", state: "ok", note: "PS/2 IRQ1 scancode buffer + raw UI queue" },
        DriverInfo { name: "framebuffer", state: "ok", note: "Multiboot2 linear framebuffer console/draw" },
        DriverInfo { name: "pic", state: "ok", note: "8259 PIC remap + IRQ unmask" },
        DriverInfo { name: "pit", state: "ok", note: "100Hz timer tick" },
        DriverInfo { name: "pci", state: "ok", note: "config-space scan (0xCF8/0xCFC)" },
        DriverInfo { name: "mouse", state: "ok", note: "PS/2 AUX + IRQ12 3-byte packet decoder" },
        DriverInfo { name: "net", state: "discovery", note: "PCI NIC/Wi-Fi detect; no data path yet" },
        DriverInfo { name: "storage", state: "stub", note: "AHCI/NVMe/virtio-blk pending" },
        DriverInfo { name: "usb", state: "stub", note: "xHCI/HID pending" },
        DriverInfo { name: "wm/de", state: "ok", note: "framebuffer WM/desktop (shell: desktop)" },
    ]
}

pub fn print_status() {
    console::print_line("Driver registry:");
    for d in registry() {
        console::set_color(if d.state == "ok" { 0xFF34D399 } else { 0xFFFBBF24 }, 0x000B0F14);
        console::print("  ["); console::print(d.state); console::print("] ");
        console::set_color(0x00E6EDF3, 0x000B0F14);
        console::print(d.name); console::print(" - "); console::print_line(d.note);
    }
    console::set_color(0x00E6EDF3, 0x000B0F14);
    console::print_line("See: /usr/share/obsidian/drivers.txt (after 'koblem install drivers')");
}
