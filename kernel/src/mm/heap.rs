use core::alloc::{GlobalAlloc, Layout};

const HEAP_SIZE: usize = 1024 * 1024; // 1 MiB

#[repr(align(16))]
struct HeapMem([u8; HEAP_SIZE]);

static mut HEAP_MEM: HeapMem = HeapMem([0; HEAP_SIZE]);
static mut BUMP_NEXT: usize = 0;
static mut HEAP_READY: bool = false;

struct BumpAllocator;
unsafe impl Sync for BumpAllocator {}

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !HEAP_READY {
            return core::ptr::null_mut();
        }
        let base = core::ptr::addr_of!(HEAP_MEM.0) as usize;
        let mut cur = base + BUMP_NEXT;
        let align = layout.align().max(1);
        cur = (cur + align - 1) & !(align - 1);
        let end = match cur.checked_add(layout.size()) {
            Some(e) => e,
            None => return core::ptr::null_mut(),
        };
        if end > base + HEAP_SIZE {
            return core::ptr::null_mut();
        }
        BUMP_NEXT = end - base;
        cur as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocator (M2 bootstrap): no-op.
    }
}

#[global_allocator]
static ALLOC: BumpAllocator = BumpAllocator;

pub fn init() -> bool {
    unsafe {
        BUMP_NEXT = 0;
        HEAP_READY = true;
    }
    true
}

pub fn heap_start() -> usize {
    unsafe { core::ptr::addr_of!(HEAP_MEM.0) as usize }
}

pub fn heap_end() -> usize {
    heap_start() + HEAP_SIZE
}

pub fn break_ptr() -> usize {
    unsafe { heap_start() + BUMP_NEXT }
}

pub fn set_break(new_break: usize) -> bool {
    let start = heap_start();
    let end = heap_end();
    if new_break < start || new_break > end { return false; }
    unsafe { BUMP_NEXT = new_break - start; }
    true
}
