// Minimal PCI config-space enumeration (M4 input/network foundation).
// Uses the legacy 0xCF8/0xCFC mechanism on bus 0. Enough to discover
// onboard NICs and input controllers in QEMU and most real machines.

use crate::arch::x86_64::io_wait;

const CONFIG_ADDR: u16 = 0xCF8;
const CONFIG_DATA: u16 = 0xCFC;

const MAX_DEVICES: usize = 32;

#[derive(Clone, Copy, Debug, Default)]
pub struct PciDevice {
    pub bus: u8,
    pub slot: u8,
    pub func: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class: u8,
    pub subclass: u8,
    pub prog_if: u8,
}

static mut DEVICES: [PciDevice; MAX_DEVICES] = [PciDevice::empty(); MAX_DEVICES];
static mut COUNT: usize = 0;

impl PciDevice {
    const fn empty() -> Self {
        Self {
            bus: 0, slot: 0, func: 0,
            vendor_id: 0, device_id: 0,
            class: 0, subclass: 0, prog_if: 0,
        }
    }
}

unsafe fn read_u32(bus: u8, slot: u8, func: u8, offset: u8) -> u32 {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset & 0xFC) as u32);
    // The outb wrapper only writes bytes; write the full DWORD directly.
    core::arch::asm!("out dx, eax", in("dx") CONFIG_ADDR, in("eax") addr, options(nomem, nostack, preserves_flags));
    io_wait();
    let value: u32;
    core::arch::asm!("in eax, dx", in("dx") CONFIG_DATA, out("eax") value, options(nomem, nostack, preserves_flags));
    value
}

pub fn init() -> bool {
    unsafe {
        COUNT = 0;
        for bus in 0..=0u8 {
            for slot in 0..32u8 {
                for func in 0..8u8 {
                    let id = read_u32(bus, slot, func, 0x00);
                    if id == 0xFFFF_FFFF || (id & 0xFFFF) == 0xFFFF {
                        if func == 0 { break; }
                        continue;
                    }
                    if COUNT >= MAX_DEVICES { return true; }
                    let class_dword = read_u32(bus, slot, func, 0x08);
                    DEVICES[COUNT] = PciDevice {
                        bus,
                        slot,
                        func,
                        vendor_id: (id & 0xFFFF) as u16,
                        device_id: ((id >> 16) & 0xFFFF) as u16,
                        class: ((class_dword >> 24) & 0xFF) as u8,
                        subclass: ((class_dword >> 16) & 0xFF) as u8,
                        prog_if: ((class_dword >> 8) & 0xFF) as u8,
                    };
                    COUNT += 1;
                    // Single-function devices return 0 in the multi-function bit.
                    if func == 0 && (read_u32(bus, slot, func, 0x0C) & (1 << 23)) == 0 {
                        break;
                    }
                }
            }
        }
    }
    true
}

pub fn count() -> usize { unsafe { COUNT } }

pub fn get(index: usize) -> Option<PciDevice> {
    if index < unsafe { COUNT } { Some(unsafe { DEVICES[index] }) } else { None }
}

pub fn find(class: u8, subclass: Option<u8>) -> Option<PciDevice> {
    for i in 0..count() {
        let d = get(i)?;
        if d.class == class && subclass.map_or(true, |s| d.subclass == s) {
            return Some(d);
        }
    }
    None
}

pub fn class_name(class: u8, subclass: u8) -> &'static str {
    match (class, subclass) {
        (0x00, _) => "unclassified",
        (0x01, 0x00) => "SCSI storage",
        (0x01, 0x06) => "SATA/AHCI storage",
        (0x01, 0x08) => "NVMe storage",
        (0x02, 0x00) => "Ethernet",
        (0x02, 0x80) => "network/Wi-Fi",
        (0x03, _) => "display",
        (0x04, _) => "multimedia",
        (0x06, 0x00) => "host bridge",
        (0x06, 0x04) => "PCI bridge",
        (0x0C, 0x03) => "USB controller",
        _ => "other",
    }
}
