/* libobsidian (M2/M3 bootstrap ABI) */
#ifndef OBSIDIAN_LIB_H
#define OBSIDIAN_LIB_H

#include <stdint.h>

#define SYS_WRITE   0
#define SYS_EXIT    1
#define SYS_GETPID  2
#define SYS_MKDIR   3
#define SYS_LIST    4
#define SYS_TICKS   5
#define SYS_SBRK    6
#define SYS_FBINFO  7
#define SYS_OPEN    8
#define SYS_READ    9
#define SYS_CLOSE   10
#define SYS_LSEEK   11
#define SYS_STAT    12
#define SYS_FSTAT   13
#define SYS_UNLINK  14
#define SYS_RENAME  15
#define SYS_GETCWD  16
#define SYS_CHDIR   17
#define SYS_IOCTL   18
#define SYS_UNAME   19
#define SYS_CLOCK_GETTIME 20
#define SYS_PIPE    21
#define SYS_DUP2    22
#define SYS_GETDENTS 34
#define SYS_ACCESS  35

#define O_READ  0
#define O_WRITE 1
#define O_RDWR  2
#define O_CREAT 0x40
#define O_TRUNC 0x200

#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2

struct obsidian_fb_info {
    uint64_t addr;
    uint32_t pitch;
    uint32_t width;
    uint32_t height;
    uint8_t  bpp;
    uint8_t  pad[3];
};

struct obsidian_stat {
    uint16_t st_kind;
    uint16_t st_mode;
    uint64_t st_size;
    uint64_t st_ino;
};

struct obsidian_utsname {
    char sysname[32];
    char nodename[32];
    char release[32];
    char version[32];
    char machine[16];
};

struct obsidian_timespec {
    int64_t tv_sec;
    int64_t tv_nsec;
};

static inline int64_t obsidian_syscall6(uint64_t n, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5, uint64_t a6) {
    int64_t ret;
    __asm__ volatile (
        "int $0x80"
        : "=a"(ret)
        : "a"(n), "D"(a1), "S"(a2), "d"(a3), "r"((uint64_t)a4), "r"((uint64_t)a5), "r"((uint64_t)a6)
        : "memory"
    );
    return ret;
}

static inline int64_t obsidian_write(int fd, const void* buf, uint64_t len) { return obsidian_syscall6(SYS_WRITE, (uint64_t)fd, (uint64_t)buf, len, 0, 0, 0); }
static inline int64_t obsidian_read(int fd, void* buf, uint64_t len) { return obsidian_syscall6(SYS_READ, (uint64_t)fd, (uint64_t)buf, len, 0, 0, 0); }
static inline int64_t obsidian_open(const char* path, uint64_t len, uint32_t flags) { return obsidian_syscall6(SYS_OPEN, (uint64_t)path, len, flags, 0, 0, 0); }
static inline int64_t obsidian_close(int fd) { return obsidian_syscall6(SYS_CLOSE, (uint64_t)fd, 0, 0, 0, 0, 0); }
static inline int64_t obsidian_exit(int code) { return obsidian_syscall6(SYS_EXIT, (uint64_t)code, 0, 0, 0, 0, 0); }
static inline int64_t obsidian_getpid(void) { return obsidian_syscall6(SYS_GETPID, 0, 0, 0, 0, 0, 0); }

#endif
