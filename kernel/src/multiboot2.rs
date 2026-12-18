use core::fmt;

#[repr(C)]
#[derive(Clone, Copy)]
struct Mb2InfoHeader { total_size: u32, reserved: u32 }

#[repr(C)]
#[derive(Clone, Copy)]
struct Mb2Tag { typ: u32, size: u32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FramebufferTag {
    pub typ: u32,
    pub size: u32,
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub fb_type: u8,
    pub reserved: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct FramebufferInfo {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub fb_type: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MemoryMapEntry {
    pub base_addr: u64,
    pub length: u64,
    pub typ: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MemoryMapTagHeader {
    typ: u32,
    size: u32,
    entry_size: u32,
    entry_version: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryMapInfo {
    pub entries_ptr: usize,
    pub entry_size: usize,
    pub entry_count: u32,
    pub total_usable_bytes: u64,
}

static mut FRAMEBUFFER: Option<FramebufferInfo> = None;

pub fn framebuffer() -> Option<FramebufferInfo> { unsafe { FRAMEBUFFER } }

pub unsafe fn init_from_info(mb_info_addr: usize) -> bool {
    if mb_info_addr == 0 { return false; }
    let header = &*(mb_info_addr as *const Mb2InfoHeader);
    let total = header.total_size as usize;
    if total < 16 { return false; }
    let mut offset = 8usize;
    while offset + core::mem::size_of::<Mb2Tag>() <= total {
        let tag = &*((mb_info_addr + offset) as *const Mb2Tag);
        if tag.typ == 0 { break; }
        if tag.typ == 8 && (tag.size as usize) >= core::mem::size_of::<FramebufferTag>() {
            let fb = &*((mb_info_addr + offset) as *const FramebufferTag);
            FRAMEBUFFER = Some(FramebufferInfo {
                addr: fb.addr, pitch: fb.pitch, width: fb.width, height: fb.height, bpp: fb.bpp, fb_type: fb.fb_type,
            });
            return true;
        }
        offset += ((tag.size as usize) + 7) & !7;
    }
    false
}

pub unsafe fn memory_map(mb_info_addr: usize) -> Option<MemoryMapInfo> {
    if mb_info_addr == 0 { return None; }
    let header = &*(mb_info_addr as *const Mb2InfoHeader);
    let total = header.total_size as usize;
    if total < 16 { return None; }
    let mut offset = 8usize;
    while offset + core::mem::size_of::<Mb2Tag>() <= total {
        let tag = &*((mb_info_addr + offset) as *const Mb2Tag);
        if tag.typ == 0 { break; }
        if tag.typ == 6 && (tag.size as usize) >= core::mem::size_of::<MemoryMapTagHeader>() {
            let mmap = &*((mb_info_addr + offset) as *const MemoryMapTagHeader);
            let entry_size = mmap.entry_size as usize;
            if entry_size == 0 { return None; }
            let entries_start = mb_info_addr + offset + core::mem::size_of::<MemoryMapTagHeader>();
            let entries_end = mb_info_addr + offset + (tag.size as usize);
            if entries_end < entries_start { return None; }
            let bytes = entries_end - entries_start;
            let count = (bytes / entry_size) as u32;
            let mut usable: u64 = 0;
            let mut i: u32 = 0;
            while i < count {
                let e = &*((entries_start + (i as usize) * entry_size) as *const MemoryMapEntry);
                if e.typ == 1 { usable = usable.saturating_add(e.length); }
                i += 1;
            }
            return Some(MemoryMapInfo { entries_ptr: entries_start, entry_size, entry_count: count, total_usable_bytes: usable });
        }
        offset += ((tag.size as usize) + 7) & !7;
    }
    None
}

impl fmt::Display for FramebufferInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}x{} pitch={} addr=0x{:x} type={}", self.width, self.height, self.bpp, self.pitch, self.addr, self.fb_type)
    }
}
