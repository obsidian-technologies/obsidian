/* boot/linker.ld - Obsidian OS kernel linker script (x86_64 ELF) */
ENTRY(_start)

PHDRS
{
    text    PT_LOAD    FLAGS((1 << 0) | (1 << 2)); /* RX */
    rodata  PT_LOAD    FLAGS((1 << 2));            /* R  */
    data    PT_LOAD    FLAGS((1 << 1) | (1 << 2)); /* RW */
}

SECTIONS
{
    /* Loaded at 1MiB by GRUB */
    . = 1M;
    __kernel_start = .;

    . = ALIGN(8);
    .multiboot2 : {
        KEEP(*(.multiboot2))
    } :text

    .text : ALIGN(4K) {
        *(.text .text.*)
    } :text

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    } :rodata

    .data : ALIGN(4K) {
        *(.data .data.*)
    } :data

    .bss : ALIGN(4K) {
        *(COMMON)
        *(.bss .bss.*)
    } :data

    __kernel_end = .;

    /DISCARD/ : {
        *(.eh_frame)
        *(.note .note.*)
        *(.comment)
    }
}
