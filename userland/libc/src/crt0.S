/* ObsidianOS userland entry. Kernel prepares argc/argv on the user stack. */
.section .text
.global _start
.extern main
_start:
    movq (%rsp), %rdi
    leaq 8(%rsp), %rsi
    andq $-16, %rsp
    call main
    movl %eax, %edi
    movl $1, %eax
    int $0x80
1:
    hlt
    jmp 1b
