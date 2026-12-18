/* kernel/src/arch/x86_64/c_support.c
 * Small C helper module linked into the kernel to demonstrate a clean C ABI
 * boundary (Rust <-> C) from Milestone 1 onward.
 */
#include <stdint.h>
#include <stddef.h>

/* Implemented in Rust (kernel/src/console.rs) */
void obsidian_console_putc(char c);

void obsidian_c_puts(const char *s) {
    if (!s) return;
    for (size_t i = 0; s[i] != 0; i++) {
        obsidian_console_putc(s[i]);
    }
}

void obsidian_c_put_u64(uint64_t value) {
    char buf[21];
    int i = 20;
    buf[i] = 0;
    if (value == 0) {
        obsidian_console_putc('0');
        return;
    }
    while (value > 0 && i > 0) {
        i--;
        buf[i] = (char)('0' + (value % 10));
        value /= 10;
    }
    obsidian_c_puts(&buf[i]);
}

void obsidian_c_put_hex64(uint64_t value) {
    static const char *hex = "0123456789ABCDEF";
    char buf[19];
    buf[0] = '0';
    buf[1] = 'x';
    for (int i = 0; i < 16; i++) {
        uint32_t shift = (uint32_t)((15 - i) * 4);
        buf[2 + i] = hex[(value >> shift) & 0xF];
    }
    buf[18] = 0;
    obsidian_c_puts(buf);
}

/* Simple checksum used as a C-side smoke test */
uint32_t obsidian_c_checksum32(const uint8_t *data, size_t len) {
    uint32_t sum = 0;
    if (!data) return 0;
    for (size_t i = 0; i < len; i++) {
        sum = (sum * 16777619u) ^ data[i]; /* FNV-1a-like mix */
    }
    return sum;
}
