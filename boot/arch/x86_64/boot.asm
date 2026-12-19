; boot/arch/x86_64/boot.asm
; Obsidian OS - Multiboot2 entry + 32-bit -> 64-bit long mode trampoline
; Assembled with: nasm -f elf64 boot/arch/x86_64/boot.asm -o build/boot.o

BITS 32

section .multiboot2
align 8
mb2_header_start:
    dd 0xE85250D6                ; Multiboot2 magic
    dd 0                         ; architecture: i386 protected mode
    dd mb2_header_end - mb2_header_start
    dd -(0xE85250D6 + 0 + (mb2_header_end - mb2_header_start))

    ; Framebuffer tag (type 5) - request 1024x768x32 (GRUB may choose closest)
    align 8
    dw 5                         ; type = framebuffer
    dw 0                         ; flags
    dd 20                        ; size
    dd 1024                      ; width
    dd 768                       ; height
    dd 32                        ; depth (bpp)

    ; End tag
    align 8
    dw 0                         ; type
    dw 0                         ; flags
    dd 8                         ; size
mb2_header_end:

section .bss
align 16
stack_bottom:
    resb 16384                   ; 16 KiB kernel boot stack
stack_top:

align 4096
pml4_table:
    resb 4096
pdpt_table:
    resb 4096
; Four PD tables identity-map the first 4 GiB using 2 MiB huge pages.
; This covers low memory and MMIO/linear-framebuffer regions (e.g. 0xFD000000)
; provided by GRUB, without hardcoding a framebuffer address.
pd_table_0:
    resb 4096                    ; 0x00000000 - 0x3FFFFFFF
pd_table_1:
    resb 4096                    ; 0x40000000 - 0x7FFFFFFF
pd_table_2:
    resb 4096                    ; 0x80000000 - 0xBFFFFFFF
pd_table_3:
    resb 4096                    ; 0xC0000000 - 0xFFFFFFFF

section .text
global _start
extern kmain

_start:
    cli
    mov esp, stack_top

    ; Save Multiboot2 info pointer (EBX) and magic (EAX)
    mov edi, ebx                 ; arg0 = mb_info_ptr (zero-extended to rdi in long mode)
    mov esi, eax                 ; save magic

    ; Check Multiboot2 magic
    cmp esi, 0x36D76289
    jne .no_multiboot

    ; Build identity-mapped page tables for the first 4 GiB using 2 MiB pages.
    ; PML4[0] -> PDPT
    mov eax, pdpt_table
    or eax, 0x7                  ; present + writable + user
    mov [pml4_table + 0], eax
    mov dword [pml4_table + 4], 0
    ; Zero the rest of PML4[0] high dword was done by BSS zeroing; other entries remain 0.

    ; PDPT[0..3] -> pd_table_0..3
    mov eax, pd_table_0
    or eax, 0x7                  ; present + writable + user
    mov [pdpt_table + 0], eax
    mov dword [pdpt_table + 4], 0

    mov eax, pd_table_1
    or eax, 0x7                  ; present + writable + user
    mov [pdpt_table + 8], eax
    mov dword [pdpt_table + 12], 0

    mov eax, pd_table_2
    or eax, 0x7                  ; present + writable + user
    mov [pdpt_table + 16], eax
    mov dword [pdpt_table + 20], 0

    mov eax, pd_table_3
    or eax, 0x7                  ; present + writable + user
    mov [pdpt_table + 24], eax
    mov dword [pdpt_table + 28], 0

    ; Fill PD tables: ebx = table index (0..3), ecx = entry index (0..511)
    ; physical address = ebx*1GiB + ecx*2MiB
    xor ebx, ebx
.map_pd_table:
    xor ecx, ecx
.map_pd_entry:
    mov eax, ebx
    shl eax, 30                  ; ebx * 1 GiB (low 32 bits)
    mov edx, ecx
    shl edx, 21                  ; ecx * 2 MiB
    add eax, edx
    or eax, 0x87                 ; present + writable + user + huge (PS)

    ; entry address = pd_table_0 + (ebx * 4096) + (ecx * 8)
    mov esi, ebx
    shl esi, 12                  ; ebx * 4096
    lea esi, [esi + ecx*8]
    add esi, pd_table_0
    mov [esi], eax
    mov dword [esi + 4], 0       ; high 32 bits (phys < 4GiB)

    inc ecx
    cmp ecx, 512
    jne .map_pd_entry

    inc ebx
    cmp ebx, 4
    jne .map_pd_table

    ; Load PML4
    mov eax, pml4_table
    mov cr3, eax

    ; Enable PAE (CR4.PAE = bit 5)
    mov eax, cr4
    or eax, 1 << 5
    mov cr4, eax

    ; Enable long mode (EFER.LME = bit 8)
    mov ecx, 0xC0000080          ; IA32_EFER
    rdmsr
    or eax, 1 << 8
    wrmsr

    ; Enable paging (CR0.PG = bit 31)
    mov eax, cr0
    or eax, 1 << 31
    mov cr0, eax

    ; Load 64-bit GDT
    lgdt [gdt64.pointer]

    ; Far jump to 64-bit code segment
    jmp gdt64.code:long_mode_start

.no_multiboot:
    ; Write "MB!?" to VGA text buffer and halt
    mov dword [0xB8000], 0x4F424F4D ; "MB"
    mov dword [0xB8004], 0x4F3F4F21 ; "!?"
.halt:
    hlt
    jmp .halt

; 64-bit GDT
section .rodata
align 8
gdt64:
    dq 0                         ; null
.code: equ $ - gdt64
    dq (1<<43) | (1<<44) | (1<<47) | (1<<53) ; exec, descriptor, present, 64-bit
.data: equ $ - gdt64
    dq (1<<41) | (1<<44) | (1<<47)             ; writable, descriptor, present
.pointer:
    dw $ - gdt64 - 1
    dq gdt64

section .text
BITS 64
long_mode_start:
    ; Load data segments
    mov ax, gdt64.data
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov fs, ax
    mov gs, ax

    ; Set up 64-bit stack
    mov rsp, stack_top
    xor rbp, rbp

    ; Clear direction flag (SysV ABI expectation)
    cld

    ; rdi already holds Multiboot2 info pointer (zero-extended from edi)
    call kmain

.hang:
    cli
    hlt
    jmp .hang
