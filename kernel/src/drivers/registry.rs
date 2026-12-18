use crate::console;

pub struct DriverInfo {
    pub name: &'static str,
    pub state: &'static str,
    pub note: &'static str,
}

pub fn registry() -> &'static [DriverInfo] {
    &[
        DriverInfo { name: "serial", state: "ok", note: "COM1 debug + input fallback" },
        DriverInfo { name: "keyboard", state: "ok", note: "PS/2 IRQ1 scancode buffer (set1)" },
        DriverInfo { name: "framebuffer", state: "ok", note: "Multiboot2 linear framebuffer console/draw" },
        DriverInfo { name: "pic", state: "ok", note: "8259 PIC remap + IRQ unmask" },
        DriverInfo { name: "pit", state: "ok", note: "100Hz timer tick" },
        DriverInfo { name: "pci", state: "stub", note: "config-space scan pending" },
        DriverInfo { name: "mouse", state: "stub", note: "PS/2 AUX/IRQ12 pending" },
        DriverInfo { name: "storage", state: "stub", note: "AHCI/NVMe/virtio-blk pending" },
        DriverInfo { name: "usb", state: "stub", note: "xHCI/HID pending" },
        DriverInfo { name: "net", state: "stub", note: "e1000/virtio-net pending" },
    ]
}

pub fn print_status() {
    console::print_line("Drivers (M2/M3 bootstrap):");
    for d in registry() {
        console::print("  ["); console::print(d.state); console::print("] ");
        // pad name roughly
        console::print(d.name);
        let mut n = d.name.len();
        while n < 12 { console::print(" "); n += 1; }
        console::print_line(d.note);
    }
    console::print_line("See: /usr/share/obsidian/drivers.txt (after 'koblem install drivers')");
}
