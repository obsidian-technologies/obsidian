# Obsidian Drivers

Kernel driver modules (in `kernel/src/drivers/`) with a userland-visible manifest.

## Implemented (M2 bootstrap)
- `serial` (COM1): debug output + input fallback
- `keyboard` (PS/2): IRQ1 scancode buffer, ASCII decode, shift/caps
- `framebuffer` (Multiboot2 linear FB): pixel drawing + console backing
- `pit` / `pic` / `idt` (interrupt/timer stack)

## Stubs / next
- `pci`: bus enumeration
- `mouse`: PS/2 mouse packet handling
- `storage`: AHCI/NVMe/virtio-blk
- `usb`: xHCI + HID

The boot checklist and `koblem install drivers` publish a manifest into `/usr/share/obsidian/drivers.txt`.
