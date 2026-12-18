//! Simple VFS/ramfs layer (M2). Static in-memory nodes.
//! Designed to be replaced by a real VFS + block-backed FS later.

pub const MAX_NODES: usize = 128;
pub const MAX_NAME: usize = 32;
pub const MAX_DATA: usize = 512;
pub const MAX_CHILDREN: usize = 16;

// Large files (embedded port ELFs) live in separate blobs so Node stays small.
pub const MAX_BLOBS: usize = 12;
pub const BLOB_CAP: usize = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeKind { None, Dir, File }

#[derive(Clone, Copy)]
pub struct Node {
    pub used: bool,
    pub kind: NodeKind,
    pub name_len: u8,
    pub name: [u8; MAX_NAME],
    pub parent: u16, // MAX_NODES = none
    pub child_count: u8,
    pub children: [u16; MAX_CHILDREN],
    pub data_len: u32,
    pub data: [u8; MAX_DATA],
    pub blob: u16, // MAX_BLOBS = none
}

impl Node {
    const fn empty() -> Self {
        Self {
            used: false, kind: NodeKind::None, name_len: 0, name: [0; MAX_NAME],
            parent: MAX_NODES as u16, child_count: 0, children: [MAX_NODES as u16; MAX_CHILDREN],
            data_len: 0, data: [0; MAX_DATA], blob: MAX_BLOBS as u16,
        }
    }
    pub fn name_bytes(&self) -> &[u8] { &self.name[..self.name_len as usize] }
}

#[derive(Clone, Copy)]
struct Blob {
    used: bool,
    len: usize,
    data: [u8; BLOB_CAP],
}
impl Blob {
    const fn empty() -> Self { Self { used: false, len: 0, data: [0; BLOB_CAP] } }
}

static mut NODES: [Node; MAX_NODES] = [Node::empty(); MAX_NODES];
static mut BLOBS: [Blob; MAX_BLOBS] = [Blob::empty(); MAX_BLOBS];
static mut INIT: bool = false;

pub fn init() -> bool {
    unsafe {
        for i in 0..MAX_NODES { NODES[i] = Node::empty(); }
        for i in 0..MAX_BLOBS { BLOBS[i].used = false; BLOBS[i].len = 0; }
        // root
        NODES[0].used = true;
        NODES[0].kind = NodeKind::Dir;
        NODES[0].name_len = 1;
        NODES[0].name[0] = b'/';
        NODES[0].parent = MAX_NODES as u16;
        // seed dirs
        let _ = mkdir(0, b"home");
        let _ = mkdir(0, b"tmp");
        let _ = mkdir(0, b"etc");
        let _ = mkdir(0, b"bin");
        let _ = mkdir(0, b"var");
        let _ = mkdir(0, b"pkg");
        let _ = mkdir(0, b"dev");
        let _ = mkdir(0, b"usr");
        let _ = mkdir(0, b"lib");
        let _ = mkdir(0, b"drivers");
        let home = resolve(0, b"/home").unwrap_or(0);
        let _ = mkdir(home, b"notandi");
        let _ = write_seed_file(b"/etc/os-release", b"NAME=ObsidianOS\nVERSION=0.2.0-m2\nID=obsidian\n");
        let _ = write_seed_file(b"/etc/motd", b"Welcome to Obsidian OS (M2). Type 'help' or 'koblem list'.\n");
        INIT = true;
    }
    true
}

pub fn is_init() -> bool { unsafe { INIT } }
pub fn root() -> usize { 0 }

unsafe fn clear_node(idx: usize) {
    let n = &mut NODES[idx];
    n.used = false;
    n.kind = NodeKind::None;
    n.name_len = 0;
    n.parent = MAX_NODES as u16;
    n.child_count = 0;
    n.data_len = 0;
    n.blob = MAX_BLOBS as u16;
    let mut i = 0;
    while i < MAX_NAME { n.name[i] = 0; i += 1; }
    i = 0;
    while i < MAX_CHILDREN { n.children[i] = MAX_NODES as u16; i += 1; }
    i = 0;
    while i < MAX_DATA { n.data[i] = 0; i += 1; }
}

unsafe fn free_node(idx: usize) {
    let b = NODES[idx].blob as usize;
    if b < MAX_BLOBS { BLOBS[b].used = false; BLOBS[b].len = 0; }
    clear_node(idx);
}

fn alloc_node() -> Option<usize> {
    unsafe {
        for i in 0..MAX_NODES {
            if !NODES[i].used { clear_node(i); NODES[i].used = true; NODES[i].blob = MAX_BLOBS as u16; return Some(i); }
        }
    }
    None
}

fn eq_name(node: &Node, name: &[u8]) -> bool {
    node.used && node.name_len as usize == name.len() && &node.name[..name.len()] == name
}

pub fn lookup_child(dir: usize, name: &[u8]) -> Option<usize> {
    unsafe {
        if dir >= MAX_NODES || !NODES[dir].used || NODES[dir].kind != NodeKind::Dir { return None; }
        let n = NODES[dir].child_count as usize;
        for i in 0..n {
            let c = NODES[dir].children[i] as usize;
            if c < MAX_NODES && eq_name(&NODES[c], name) { return Some(c); }
        }
    }
    None
}

pub fn mkdir(parent: usize, name: &[u8]) -> Result<usize, &'static str> {
    if name.is_empty() || name.len() > MAX_NAME { return Err("bad name"); }
    if name == b"." || name == b".." { return Err("invalid name"); }
    unsafe {
        if parent >= MAX_NODES || !NODES[parent].used || NODES[parent].kind != NodeKind::Dir { return Err("not a dir"); }
        if lookup_child(parent, name).is_some() { return Err("already exists"); }
        if NODES[parent].child_count as usize >= MAX_CHILDREN { return Err("dir full"); }
        let idx = alloc_node().ok_or("no space")?;
        NODES[idx].kind = NodeKind::Dir;
        NODES[idx].parent = parent as u16;
        NODES[idx].name_len = name.len() as u8;
        NODES[idx].name[..name.len()].copy_from_slice(name);
        let cc = NODES[parent].child_count as usize;
        NODES[parent].children[cc] = idx as u16;
        NODES[parent].child_count += 1;
        Ok(idx)
    }
}

pub fn touch(parent: usize, name: &[u8]) -> Result<usize, &'static str> {
    if name.is_empty() || name.len() > MAX_NAME { return Err("bad name"); }
    unsafe {
        if parent >= MAX_NODES || !NODES[parent].used || NODES[parent].kind != NodeKind::Dir { return Err("not a dir"); }
        if let Some(existing) = lookup_child(parent, name) { return Ok(existing); }
        if NODES[parent].child_count as usize >= MAX_CHILDREN { return Err("dir full"); }
        let idx = alloc_node().ok_or("no space")?;
        NODES[idx].kind = NodeKind::File;
        NODES[idx].parent = parent as u16;
        NODES[idx].name_len = name.len() as u8;
        NODES[idx].name[..name.len()].copy_from_slice(name);
        let cc = NODES[parent].child_count as usize;
        NODES[parent].children[cc] = idx as u16;
        NODES[parent].child_count += 1;
        Ok(idx)
    }
}

pub fn write_file(idx: usize, data: &[u8]) -> Result<(), &'static str> {
    if idx >= MAX_NODES || data.len() > BLOB_CAP { return Err("file too large"); }
    unsafe {
        if !NODES[idx].used || NODES[idx].kind != NodeKind::File { return Err("not a file"); }
        let old_blob = NODES[idx].blob as usize;
        if data.len() <= MAX_DATA {
            if old_blob < MAX_BLOBS { BLOBS[old_blob].used = false; BLOBS[old_blob].len = 0; NODES[idx].blob = MAX_BLOBS as u16; }
            let mut i = 0;
            while i < MAX_DATA { NODES[idx].data[i] = 0; i += 1; }
            NODES[idx].data[..data.len()].copy_from_slice(data);
            NODES[idx].data_len = data.len() as u32;
            return Ok(());
        }
        let mut blob_idx = None;
        for i in 0..MAX_BLOBS { if !BLOBS[i].used { blob_idx = Some(i); break; } }
        let bi = blob_idx.ok_or("no blob space")?;
        if old_blob < MAX_BLOBS { BLOBS[old_blob].used = false; BLOBS[old_blob].len = 0; }
        let mut i = 0;
        while i < data.len() { BLOBS[bi].data[i] = data[i]; i += 1; }
        BLOBS[bi].len = data.len();
        BLOBS[bi].used = true;
        NODES[idx].blob = bi as u16;
        NODES[idx].data_len = data.len() as u32;
        let mut i = 0;
        while i < MAX_DATA { NODES[idx].data[i] = 0; i += 1; }
        Ok(())
    }
}

pub fn read_file(idx: usize) -> Option<&'static [u8]> {
    unsafe {
        if idx >= MAX_NODES || !NODES[idx].used || NODES[idx].kind != NodeKind::File { return None; }
        let n = NODES[idx].data_len as usize;
        let b = NODES[idx].blob as usize;
        if b < MAX_BLOBS { Some(&BLOBS[b].data[..n]) } else { Some(&NODES[idx].data[..n]) }
    }
}

pub fn file_size(idx: usize) -> usize {
    unsafe { if idx < MAX_NODES && NODES[idx].used && NODES[idx].kind == NodeKind::File { NODES[idx].data_len as usize } else { 0 } }
}

pub fn node_kind(idx: usize) -> NodeKind {
    unsafe { if idx < MAX_NODES && NODES[idx].used { NODES[idx].kind } else { NodeKind::None } }
}

pub fn node_name(idx: usize) -> &'static [u8] {
    unsafe { if idx < MAX_NODES && NODES[idx].used { &NODES[idx].name[..NODES[idx].name_len as usize] } else { b"" } }
}

pub fn list_dir(idx: usize) -> Option<impl Iterator<Item = usize>> {
    struct Iter { items: [u16; MAX_CHILDREN], len: usize, pos: usize }
    impl Iterator for Iter {
        type Item = usize;
        fn next(&mut self) -> Option<Self::Item> { if self.pos < self.len { let v = self.items[self.pos] as usize; self.pos += 1; Some(v) } else { None } }
    }
    unsafe {
        if idx >= MAX_NODES || !NODES[idx].used || NODES[idx].kind != NodeKind::Dir { return None; }
        let mut it = Iter { items: [MAX_NODES as u16; MAX_CHILDREN], len: NODES[idx].child_count as usize, pos: 0 };
        let mut i = 0; while i < it.len { it.items[i] = NODES[idx].children[i]; i += 1; }
        Some(it)
    }
}

/// Resolve a path like `/home/foo` or `foo/bar` relative to `cwd`. Supports `.` and `..`.
pub fn resolve(cwd: usize, path: &[u8]) -> Option<usize> {
    if path.is_empty() { return Some(cwd); }
    let mut cur = if path[0] == b'/' { 0 } else { cwd };
    let mut i: usize = if path[0] == b'/' { 1 } else { 0 };
    while i < path.len() {
        while i < path.len() && path[i] == b'/' { i += 1; }
        if i >= path.len() { break; }
        let start = i;
        while i < path.len() && path[i] != b'/' { i += 1; }
        let part = &path[start..i];
        if part.is_empty() || part == b"." { continue; }
        if part == b".." {
            unsafe { if cur != 0 { let p = NODES[cur].parent as usize; if p < MAX_NODES { cur = p; } } }
            continue;
        }
        cur = lookup_child(cur, part)?;
    }
    Some(cur)
}

/// mkdir -p style: create all components, returns final dir index.
pub fn mkdir_p(cwd: usize, path: &[u8]) -> Result<usize, &'static str> {
    if path.is_empty() { return Err("empty path"); }
    let mut cur = if path[0] == b'/' { 0 } else { cwd };
    let mut i: usize = if path[0] == b'/' { 1 } else { 0 };
    while i < path.len() {
        while i < path.len() && path[i] == b'/' { i += 1; }
        if i >= path.len() { break; }
        let start = i;
        while i < path.len() && path[i] != b'/' { i += 1; }
        let part = &path[start..i];
        if part.is_empty() || part == b"." { continue; }
        if part == b".." { return Err("'..' not supported in mkdir_p"); }
        match lookup_child(cur, part) {
            Some(existing) => {
                if node_kind(existing) != NodeKind::Dir { return Err("path component exists as file"); }
                cur = existing;
            }
            None => { cur = mkdir(cur, part)?; }
        }
    }
    Ok(cur)
}

/// Create or overwrite a file at absolute/relative path (creates parent dirs).
pub fn write_path(cwd: usize, path: &[u8], data: &[u8]) -> Result<usize, &'static str> {
    let (parent_path, name) = split_parent(path);
    let parent = if parent_path.is_empty() { cwd } else { mkdir_p(cwd, parent_path)? };
    let idx = touch(parent, name)?;
    write_file(idx, data)?;
    Ok(idx)
}

fn split_parent(path: &[u8]) -> (&[u8], &[u8]) {
    let mut last: Option<usize> = None;
    let mut i = 0usize;
    while i < path.len() { if path[i] == b'/' { last = Some(i); } i += 1; }
    match last {
        None => (b".", path),
        Some(0) => (b"/", &path[1..]),
        Some(pos) => (&path[..pos], &path[pos+1..]),
    }
}

/// Build an absolute path string for a node into `out`, returns length.
pub fn path_of(idx: usize, out: &mut [u8; 128]) -> usize {
    if idx == 0 { out[0] = b'/'; return 1; }
    let mut segs: [[u8; MAX_NAME]; 16] = [[0; MAX_NAME]; 16];
    let mut lens: [u8; 16] = [0; 16];
    let mut count: usize = 0;
    let mut cur = idx;
    unsafe {
        while cur != 0 && cur < MAX_NODES && count < 16 {
            let n = &NODES[cur];
            let l = n.name_len as usize;
            segs[count][..l].copy_from_slice(&n.name[..l]);
            lens[count] = l as u8;
            count += 1;
            cur = n.parent as usize;
        }
    }
    let mut pos = 0usize;
    let mut i = count;
    while i > 0 {
        i -= 1;
        if pos < out.len() { out[pos] = b'/'; pos += 1; }
        let l = lens[i] as usize;
        let mut j = 0;
        while j < l && pos < out.len() { out[pos] = segs[i][j]; pos += 1; j += 1; }
    }
    if pos == 0 { out[0] = b'/'; pos = 1; }
    pos
}

fn write_seed_file(path: &[u8], data: &[u8]) -> Result<(), &'static str> {
    let _ = write_path(0, path, data)?;
    Ok(())
}



pub fn unlink_path(cwd: usize, path: &[u8]) -> Result<(), &'static str> {
    let (parent_path, name) = split_parent(path);
    if name.is_empty() || name == b"." || name == b".." { return Err("bad name"); }
    let parent = if parent_path.is_empty() || parent_path == b"." { cwd } else { ramfs_resolve_or_err(cwd, parent_path)? };
    unsafe {
        if parent >= MAX_NODES || !NODES[parent].used || NODES[parent].kind != NodeKind::Dir { return Err("not dir"); }
        let mut pos: Option<usize> = None;
        let mut child_idx: usize = 0;
        let n = NODES[parent].child_count as usize;
        for i in 0..n {
            let c = NODES[parent].children[i] as usize;
            if c < MAX_NODES && eq_name(&NODES[c], name) { pos = Some(i); child_idx = c; break; }
        }
        let Some(p) = pos else { return Err("not found"); };
        if NODES[child_idx].kind == NodeKind::Dir && NODES[child_idx].child_count > 0 { return Err("not empty"); }
        // remove from parent list
        let last = n - 1;
        NODES[parent].children[p] = NODES[parent].children[last];
        NODES[parent].children[last] = MAX_NODES as u16;
        NODES[parent].child_count -= 1;
        // free node (and any large-file blob behind it)
        free_node(child_idx);
        Ok(())
    }
}

pub fn rename_path(cwd: usize, old_path: &[u8], new_path: &[u8]) -> Result<(), &'static str> {
    let Some(src) = resolve(cwd, old_path) else { return Err("not found"); };
    let (new_parent_path, new_name) = split_parent(new_path);
    if new_name.is_empty() || new_name == b"." || new_name == b".." { return Err("bad name"); }
    let new_parent = if new_parent_path.is_empty() || new_parent_path == b"." { cwd } else { mkdir_p(cwd, new_parent_path)? };
    if let Some(dst) = lookup_child(new_parent, new_name) {
        if dst == src { return Ok(()); }
        // allow replace only for files (atomic-ish enough for bootstrap)
        if node_kind(dst) == NodeKind::Dir || node_kind(src) == NodeKind::Dir { return Err("exists"); }
        let _ = unlink_path(cwd, new_path);
    }
    // detach src from old parent
    unsafe {
        let old_parent = NODES[src].parent as usize;
        if old_parent < MAX_NODES {
            let mut pidx: Option<usize> = None;
            let n = NODES[old_parent].child_count as usize;
            for i in 0..n { if NODES[old_parent].children[i] as usize == src { pidx = Some(i); break; } }
            if let Some(p) = pidx {
                let last = n - 1;
                NODES[old_parent].children[p] = NODES[old_parent].children[last];
                NODES[old_parent].children[last] = MAX_NODES as u16;
                NODES[old_parent].child_count -= 1;
            }
        }
        // attach to new parent
        if NODES[new_parent].child_count as usize >= MAX_CHILDREN { return Err("dir full"); }
        NODES[src].parent = new_parent as u16;
        let l = core::cmp::min(new_name.len(), MAX_NAME);
        NODES[src].name = [0; MAX_NAME];
        NODES[src].name[..l].copy_from_slice(&new_name[..l]);
        NODES[src].name_len = l as u8;
        let cc = NODES[new_parent].child_count as usize;
        NODES[new_parent].children[cc] = src as u16;
        NODES[new_parent].child_count += 1;
    }
    Ok(())
}

fn ramfs_resolve_or_err(cwd: usize, path: &[u8]) -> Result<usize, &'static str> {
    resolve(cwd, path).ok_or("not found")
}
