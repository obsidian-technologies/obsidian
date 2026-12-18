use crate::multiboot2::{MemoryMapEntry, MemoryMapInfo};

extern "C" {
    static __kernel_start: u8;
    static __kernel_end: u8;
}

const PAGE_SIZE: usize = 4096;
const MAX_PHYS_BYTES: usize = 512 * 1024 * 1024; // track first 512 MiB (bootstrap)
const MAX_PAGES: usize = MAX_PHYS_BYTES / PAGE_SIZE;
const BITMAP_WORDS: usize = MAX_PAGES / 64;

static mut BITMAP: [u64; BITMAP_WORDS] = [0; BITMAP_WORDS];
static mut TOTAL_FREE_PAGES: usize = 0;
static mut INITIALIZED: bool = false;

pub fn init(mmap: Option<MemoryMapInfo>, mb_info_addr: usize, mb_info_size: usize) -> bool {
    unsafe {
        // Default to "used" for tracked range, then free usable regions from mmap.
        for i in 0..BITMAP_WORDS { BITMAP[i] = 0; }

        if let Some(mm) = mmap {
            let mut i: u32 = 0;
            while i < mm.entry_count {
                let e = &*((mm.entries_ptr + (i as usize) * mm.entry_size) as *const MemoryMapEntry);
                if e.typ == 1 {
                    let start = e.base_addr as usize;
                    let end = (e.base_addr.saturating_add(e.length)) as usize;
                    mark_range_free(start, end);
                }
                i += 1;
            }
        } else {
            // Fallback: assume tracked memory is free.
            for i in 0..BITMAP_WORDS { BITMAP[i] = u64::MAX; }
        }

        // Reserve low memory, BIOS/bootloader areas, and kernel image.
        mark_range_used(0, 0x100000); // first 1MiB
        let kstart = core::ptr::addr_of!(__kernel_start) as usize;
        let kend = core::ptr::addr_of!(__kernel_end) as usize;
        if kend > kstart {
            mark_range_used(kstart, kend);
        }
        // Reserve multiboot info structure itself.
        if mb_info_addr != 0 && mb_info_size != 0 {
            mark_range_used(mb_info_addr, mb_info_addr.saturating_add(mb_info_size));
        }
        // Never hand out page 0.
        mark_range_used(0, PAGE_SIZE);

        TOTAL_FREE_PAGES = count_free();
        INITIALIZED = true;
    }
    true
}

pub fn is_initialized() -> bool { unsafe { INITIALIZED } }
pub fn total_free_pages() -> usize { unsafe { TOTAL_FREE_PAGES } }

unsafe fn mark_range_used(start: usize, end: usize) {
    if end <= start { return; }
    let s = start / PAGE_SIZE;
    let e = (end + PAGE_SIZE - 1) / PAGE_SIZE;
    let mut p = s;
    while p < e && p < MAX_PAGES {
        let w = p / 64; let b = p % 64;
        BITMAP[w] &= !(1u64 << b);
        p += 1;
    }
}

unsafe fn mark_range_free(start: usize, end: usize) {
    if end <= start { return; }
    let mut s = (start + PAGE_SIZE - 1) / PAGE_SIZE; // round up
    let mut e = end / PAGE_SIZE; // round down
    if e > MAX_PAGES { e = MAX_PAGES; }
    while s < e {
        let w = s / 64; let b = s % 64;
        BITMAP[w] |= 1u64 << b;
        s += 1;
    }
}

unsafe fn count_free() -> usize {
    let mut n = 0usize;
    let mut w = 0;
    while w < BITMAP_WORDS { n += BITMAP[w].count_ones() as usize; w += 1; }
    n
}

pub fn alloc_page() -> Option<usize> {
    unsafe {
        if !INITIALIZED { return None; }
        let mut w = 0;
        while w < BITMAP_WORDS {
            let bits = BITMAP[w];
            if bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                BITMAP[w] &= !(1u64 << bit);
                if TOTAL_FREE_PAGES > 0 { TOTAL_FREE_PAGES -= 1; }
                return Some((w * 64 + bit) * PAGE_SIZE);
            }
            w += 1;
        }
        None
    }
}

#[allow(dead_code)]
pub fn free_page(addr: usize) {
    unsafe {
        if !INITIALIZED { return; }
        let page = addr / PAGE_SIZE;
        if page >= MAX_PAGES { return; }
        let w = page / 64; let b = page % 64;
        let mask = 1u64 << b;
        if (BITMAP[w] & mask) == 0 {
            BITMAP[w] |= mask;
            TOTAL_FREE_PAGES += 1;
        }
    }
}
