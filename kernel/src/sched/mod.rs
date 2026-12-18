// Minimal cooperative scheduler (M2 bootstrap).
// Single-core, kernel tasks only. Timer tick tracks runtime; tasks yield explicitly.
// (Full preemptive context switching comes after userland/process groundwork.)

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskState { Empty, Ready, Running }

#[derive(Clone, Copy)]
pub struct Task {
    pub used: bool,
    pub name: &'static str,
    pub state: TaskState,
    pub ticks: u64,
}

const MAX_TASKS: usize = 8;
static mut TASKS: [Task; MAX_TASKS] = [Task { used: false, name: "", state: TaskState::Empty, ticks: 0 }; MAX_TASKS];
static mut CURRENT: usize = 0;
static mut INIT: bool = false;

pub fn init() -> bool {
    unsafe {
        TASKS[0] = Task { used: true, name: "kernel/idle", state: TaskState::Running, ticks: 0 };
        TASKS[1] = Task { used: true, name: "kernel/shell", state: TaskState::Ready, ticks: 0 };
        CURRENT = 0;
        INIT = true;
    }
    true
}

pub fn on_timer_tick() {
    unsafe {
        if !INIT { return; }
        if let Some(t) = TASKS.get_mut(CURRENT) {
            t.ticks = t.ticks.wrapping_add(1);
        }
    }
}

/// Cooperative yield: rotate to next ready task (accounting only in M2 bootstrap).
pub fn yield_now() {
    unsafe {
        if !INIT { return; }
        let start = CURRENT;
        let mut i = (start + 1) % MAX_TASKS;
        loop {
            if TASKS[i].used && TASKS[i].state == TaskState::Ready {
                TASKS[CURRENT].state = TaskState::Ready;
                TASKS[i].state = TaskState::Running;
                CURRENT = i;
                return;
            }
            if i == start { return; }
            i = (i + 1) % MAX_TASKS;
        }
    }
}

pub fn current_name() -> &'static str {
    unsafe { if INIT { TASKS[CURRENT].name } else { "<none>" } }
}

pub fn task_count() -> usize {
    unsafe { TASKS.iter().filter(|t| t.used).count() }
}

pub fn dump_to_console() {
    use crate::console;
    console::print_line("Tasks (M2 cooperative scheduler):");
    unsafe {
        for i in 0..MAX_TASKS {
            let t = &TASKS[i];
            if !t.used { continue; }
            console::print(if i == CURRENT { "* " } else { "  " });
            console::print(t.name);
            console::print("  state=");
            console::print(match t.state { TaskState::Ready => "ready", TaskState::Running => "running", TaskState::Empty => "empty" });
            console::print("  ticks=");
            print_u64(t.ticks);
            console::print_line("");
        }
    }
}

fn print_u64(mut v: u64) {
    let mut buf = [0u8; 20]; let mut i = 20usize;
    if v == 0 { crate::console::putc(b'0'); return; }
    while v > 0 && i > 0 { i -= 1; buf[i] = b'0' + (v % 10) as u8; v /= 10; }
    while i < 20 { crate::console::putc(buf[i]); i += 1; }
}
