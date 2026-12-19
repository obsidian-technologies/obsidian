; ring3 transition helpers for ObsidianOS.
; NASM ELF64. Called from Rust `process` module.

BITS 64
section .text

; struct KernelCtx {
;   rsp: u64, rip: u64,
;   rbx: u64, rbp: u64, r12: u64, r13: u64, r14: u64, r15: u64,
;   kernel_stack: u64
; }

global obsidian_switch_to_user
global obsidian_restore_kernel
global obsidian_reload_cs

; Reload CS after LGDT. NASM keeps the far-return frame 64-bit.
obsidian_reload_cs:
    pop rax
    push qword 0x08
    push rax
    retfq

; rdi = &KernelCtx
; rsi = user entry
; rdx = user rsp
; rcx = kernel stack top for interrupt frames (TSS.rsp0 already set)
obsidian_switch_to_user:
    mov [rdi + 0], rsp
    lea rax, [rel .resume]
    mov [rdi + 8], rax
    mov [rdi + 16], rbx
    mov [rdi + 24], rbp
    mov [rdi + 32], r12
    mov [rdi + 40], r13
    mov [rdi + 48], r14
    mov [rdi + 56], r15

    ; Build a synthetic iretq frame on the dedicated kernel interrupt stack.
    mov rsp, [rdi + 64]
    push qword 0x23             ; user data selector (RPL3)
    push rdx                    ; user stack
    push qword 0x202            ; RFLAGS: IF=1, reserved bit 1
    push qword 0x1b             ; user code selector (RPL3)
    push rsi                    ; entry
    iretq

.resume:
    xor eax, eax
    ret

; rdi = &KernelCtx. Never returns to caller.
obsidian_restore_kernel:
    mov rbx, [rdi + 16]
    mov rbp, [rdi + 24]
    mov r12, [rdi + 32]
    mov r13, [rdi + 40]
    mov r14, [rdi + 48]
    mov r15, [rdi + 56]
    mov rsp, [rdi + 0]
    ; int 0x80 entered through an interrupt gate, which cleared IF. The abandoned
    ; interrupt frame held the user RFLAGS, so restore kernel interrupts here.
    sti
    push qword [rdi + 8]
    ret
