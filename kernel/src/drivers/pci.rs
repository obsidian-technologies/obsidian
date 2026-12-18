// PCI driver stub (M2/M3 bootstrap).
// Next: config-space access (0xCF8/0xCFC), bus scan, device table for AHCI/NVMe/NIC.

#[derive(Clone, Copy, Debug, Default)]
pub struct PciDevice {
    pub bus: u8,
    pub slot: u8,
    pub func: u8,
    pub vendor_id: u16,
    pub device_id: u16,
}

pub fn init() -> bool {
    // Stub: no enumeration yet.
    true
}
