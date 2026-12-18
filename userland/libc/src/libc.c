/* Minimal freestanding libc for ObsidianOS userland ports.
 * Implements the subset needed by zlib core and the M3 port smoke tests.
 * All syscalls use the Obsidian int 0x80 ABI.
 */

#include <stddef.h>
#include <stdarg.h>
#include <stdint.h>
#include <errno.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include <unistd.h>
#include <fcntl.h>
#include <time.h>
#include <sys/stat.h>
#include <sys/utsname.h>
#include <sys/ioctl.h>
#include <dirent.h>

#define SYS_WRITE 0
#define SYS_EXIT 1
#define SYS_GETPID 2
#define SYS_MKDIR 3
#define SYS_LIST 4
#define SYS_TICKS 5
#define SYS_SBRK 6
#define SYS_FBINFO 7
#define SYS_OPEN 8
#define SYS_READ 9
#define SYS_CLOSE 10
#define SYS_LSEEK 11
#define SYS_STAT 12
#define SYS_FSTAT 13
#define SYS_UNLINK 14
#define SYS_RENAME 15
#define SYS_GETCWD 16
#define SYS_CHDIR 17
#define SYS_IOCTL 18
#define SYS_UNAME 19
#define SYS_CLOCK_GETTIME 20
#define SYS_GETDENTS 34

int errno;

static long obs_syscall6(long n, long a1, long a2, long a3, long a4, long a5, long a6) {
    long ret;
    register long r10 __asm__("r10") = a4;
    register long r8 __asm__("r8") = a5;
    register long r9 __asm__("r9") = a6;
    __asm__ volatile (
        "int $0x80"
        : "=a"(ret)
        : "a"(n), "D"(a1), "S"(a2), "d"(a3), "r"(r10), "r"(r8), "r"(r9)
        : "memory"
    );
    return ret;
}

long sys_write(int fd, const void *buf, size_t len) {
    return obs_syscall6(SYS_WRITE, fd, (long)buf, (long)len, 0, 0, 0);
}
long sys_read(int fd, void *buf, size_t len) {
    return obs_syscall6(SYS_READ, fd, (long)buf, (long)len, 0, 0, 0);
}
long sys_open(const char *path, size_t len, unsigned int flags) {
    return obs_syscall6(SYS_OPEN, (long)path, (long)len, flags, 0, 0, 0);
}
long sys_close(int fd) { return obs_syscall6(SYS_CLOSE, fd, 0, 0, 0, 0, 0); }
long sys_lseek(int fd, long off, int whence) {
    return obs_syscall6(SYS_LSEEK, fd, off, whence, 0, 0, 0);
}
long sys_brk(long increment) { return obs_syscall6(SYS_SBRK, increment, 0, 0, 0, 0, 0); }
long sys_ticks(void) { return obs_syscall6(SYS_TICKS, 0, 0, 0, 0, 0, 0); }
long sys_getpid(void) { return obs_syscall6(SYS_GETPID, 0, 0, 0, 0, 0, 0); }
long sys_uname(void *out) { return obs_syscall6(SYS_UNAME, (long)out, 0, 0, 0, 0, 0); }
long sys_ioctl(int fd, unsigned long req, unsigned long arg) {
    return obs_syscall6(SYS_IOCTL, fd, (long)req, (long)arg, 0, 0, 0);
}
long sys_getdents(int fd, void *buf, unsigned int len) {
    return obs_syscall6(SYS_GETDENTS, fd, (long)buf, len, 0, 0, 0);
}
long sys_chdir(const char *path, size_t len) {
    return obs_syscall6(SYS_CHDIR, (long)path, (long)len, 0, 0, 0, 0);
}
long sys_getcwd(char *buf, size_t len) {
    return obs_syscall6(SYS_GETCWD, (long)buf, (long)len, 0, 0, 0, 0);
}
long sys_mkdir(const char *path, size_t len) {
    return obs_syscall6(SYS_MKDIR, (long)path, (long)len, 0, 0, 0, 0);
}
long sys_unlink(const char *path, size_t len) {
    return obs_syscall6(SYS_UNLINK, (long)path, (long)len, 0, 0, 0, 0);
}
long sys_rename(const char *old, size_t old_len, const char *newp, size_t new_len) {
    return obs_syscall6(SYS_RENAME, (long)old, (long)old_len, (long)newp, (long)new_len, 0, 0);
}
long sys_exit(int code) { return obs_syscall6(SYS_EXIT, code, 0, 0, 0, 0, 0); }

/* ---- string ---- */
void *memcpy(void *dst, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dst;
    const unsigned char *s = (const unsigned char *)src;
    for (size_t i = 0; i < n; i++) d[i] = s[i];
    return dst;
}
void *memmove(void *dst, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dst;
    const unsigned char *s = (const unsigned char *)src;
    if (d == s || n == 0) return dst;
    if (d < s) { for (size_t i = 0; i < n; i++) d[i] = s[i]; }
    else { for (size_t i = n; i > 0; i--) d[i - 1] = s[i - 1]; }
    return dst;
}
void *memset(void *s, int c, size_t n) {
    unsigned char *p = (unsigned char *)s;
    for (size_t i = 0; i < n; i++) p[i] = (unsigned char)c;
    return s;
}
int memcmp(const void *a, const void *b, size_t n) {
    const unsigned char *x = (const unsigned char *)a;
    const unsigned char *y = (const unsigned char *)b;
    for (size_t i = 0; i < n; i++) if (x[i] != y[i]) return (int)x[i] - (int)y[i];
    return 0;
}
size_t strlen(const char *s) { size_t n = 0; while (s[n]) n++; return n; }
char *strcpy(char *dst, const char *src) { size_t i = 0; while ((dst[i] = src[i]) != 0) i++; return dst; }
char *strncpy(char *dst, const char *src, size_t n) {
    size_t i = 0;
    while (i < n && src[i]) { dst[i] = src[i]; i++; }
    while (i < n) { dst[i] = 0; i++; }
    return dst;
}
int strcmp(const char *a, const char *b) {
    while (*a && *a == *b) { a++; b++; }
    return (int)(unsigned char)*a - (int)(unsigned char)*b;
}
int strncmp(const char *a, const char *b, size_t n) {
    for (size_t i = 0; i < n; i++) {
        if (a[i] != b[i]) return (int)(unsigned char)a[i] - (int)(unsigned char)b[i];
        if (!a[i]) break;
    }
    return 0;
}
char *strchr(const char *s, int c) { while (*s) { if (*s == (char)c) return (char *)s; s++; } return c == 0 ? (char *)s : NULL; }
char *strrchr(const char *s, int c) {
    char *found = NULL;
    while (*s) { if (*s == (char)c) found = (char *)s; s++; }
    if (c == 0) return (char *)s;
    return found;
}

const char *strerror(int err) {
    switch (err) {
        case ENOENT: return "no such file or directory";
        case EIO: return "I/O error";
        case ENOMEM: return "out of memory";
        case EACCES: return "permission denied";
        case EFAULT: return "bad address";
        case EEXIST: return "file exists";
        case ENODEV: return "no such device";
        case ENOTDIR: return "not a directory";
        case EISDIR: return "is a directory";
        case EINVAL: return "invalid argument";
        case ENOSYS: return "function not implemented";
        case EBADF: return "bad file descriptor";
        case ENOTEMPTY: return "directory not empty";
        default: return "unknown error";
    }
}

/* ---- allocator ---- */
struct block { size_t size; int used; struct block *next; };
static struct block *blocks;
static char *brk_cur;

static struct block *find_fit(size_t need) {
    struct block *b = blocks;
    while (b) { if (!b->used && b->size >= need) return b; b = b->next; }
    return NULL;
}

void *malloc(size_t n) {
    if (n == 0) return NULL;
    size_t need = (n + 15) & ~(size_t)15;
    struct block *b = find_fit(need);
    if (b) { b->used = 1; return (char *)(b + 1); }
    if (!brk_cur) brk_cur = (char *)sys_brk(0);
    long old = (long)brk_cur;
    if (sys_brk((long)(sizeof(struct block) + need)) < 0) { errno = ENOMEM; return NULL; }
    b = (struct block *)old;
    b->size = need;
    b->used = 1;
    b->next = NULL;
    struct block **tail = &blocks;
    while (*tail) tail = &(*tail)->next;
    *tail = b;
    brk_cur = (char *)(b + 1) + need;
    return (char *)(b + 1);
}
void free(void *p) {
    if (!p) return;
    struct block *b = ((struct block *)p) - 1;
    b->used = 0;
}
void *calloc(size_t n, size_t size) {
    size_t total = n * size;
    void *p = malloc(total);
    if (p) memset(p, 0, total);
    return p;
}
void *realloc(void *p, size_t n) {
    if (!p) return malloc(n);
    struct block *b = ((struct block *)p) - 1;
    void *q = malloc(n);
    if (!q) return NULL;
    size_t copy = b->size < n ? b->size : n;
    memcpy(q, p, copy);
    free(p);
    return q;
}

void qsort(void *base, size_t n, size_t size, int (*cmp)(const void *, const void *)) {
    char *a = (char *)base;
    char *tmp = (char *)malloc(size);
    if (!tmp) return;
    for (size_t i = 1; i < n; i++) {
        for (size_t j = i; j > 0; j--) {
            if (cmp(a + (j - 1) * size, a + j * size) <= 0) break;
            memcpy(tmp, a + (j - 1) * size, size);
            memcpy(a + (j - 1) * size, a + j * size, size);
            memcpy(a + j * size, tmp, size);
        }
    }
    free(tmp);
}
int abs(int v) { return v < 0 ? -v : v; }
long labs(long v) { return v < 0 ? -v : v; }

void exit(int status) { sys_exit(status); for (;;) {} }
void abort(void) { exit(134); }
char *getenv(const char *name) { (void)name; return NULL; }
int atexit(void (*fn)(void)) { (void)fn; return 0; }
void __obs_assert_fail(const char *expr, const char *file, int line) {
    printf("assertion failed: %s at %s:%d\n", expr, file, line);
    abort();
}

/* ---- formatted output ---- */
struct emitter {
    int (*put)(void *ctx, char c);
    void *ctx;
};

static int emit_str(struct emitter *e, const char *s, size_t n) {
    size_t i = 0;
    while (i < n) { e->put(e->ctx, s[i]); i++; }
    return 0;
}

#define PARSE_UINT(ap, out) do { \
    if (is_longlong) (out) = va_arg(ap, unsigned long long); \
    else if (is_long) (out) = va_arg(ap, unsigned long); \
    else if (is_short) (out) = (unsigned short)va_arg(ap, unsigned int); \
    else (out) = va_arg(ap, unsigned int); \
} while (0)

static void format_uint(struct emitter *e, unsigned long long v, unsigned base, int upper, int width, int zero, int left) {
    const char *digits = upper ? "0123456789ABCDEF" : "0123456789abcdef";
    char tmp[32];
    int n = 0;
    if (v == 0) tmp[n++] = '0';
    while (v) { tmp[n++] = digits[v % base]; v /= base; }
    int pad = width > n ? width - n : 0;
    if (!left && zero) { for (int i = 0; i < pad; i++) e->put(e->ctx, '0'); }
    else if (!left) { for (int i = 0; i < pad; i++) e->put(e->ctx, ' '); }
    for (int i = n - 1; i >= 0; i--) e->put(e->ctx, tmp[i]);
    if (left) { for (int i = 0; i < pad; i++) e->put(e->ctx, ' '); }
}

static int format_core(struct emitter *e, const char *fmt, va_list ap) {
    int count = 0;
    while (*fmt) {
        if (*fmt != '%') { e->put(e->ctx, *fmt++); count++; continue; }
        fmt++;
        if (*fmt == '%') { e->put(e->ctx, '%'); count++; fmt++; continue; }
        int left = 0, zero = 0;
        while (*fmt == '-' || *fmt == '0') { if (*fmt == '-') left = 1; else zero = 1; fmt++; }
        int width = 0;
        while (*fmt >= '0' && *fmt <= '9') { width = width * 10 + (*fmt - '0'); fmt++; }
        if (*fmt == '.') {
            fmt++;
            while (*fmt >= '0' && *fmt <= '9') fmt++;
        }
        int is_long = 0, is_longlong = 0, is_short = 0;
        if (*fmt == 'l') { is_long = 1; fmt++; if (*fmt == 'l') { is_longlong = 1; is_long = 0; fmt++; } }
        else if (*fmt == 'h') { is_short = 1; fmt++; if (*fmt == 'h') fmt++; }
        else if (*fmt == 'z' || *fmt == 'j' || *fmt == 't') { is_long = 1; fmt++; }

        char conv = *fmt++;
        if (conv == 's') {
            const char *s = va_arg(ap, const char *);
            if (!s) s = "(null)";
            emit_str(e, s, strlen(s));
            count += (int)strlen(s);
        } else if (conv == 'c') {
            e->put(e->ctx, (char)va_arg(ap, int));
            count++;
        } else if (conv == 'p') {
            unsigned long long v = (unsigned long long)(uintptr_t)va_arg(ap, void *);
            e->put(e->ctx, '0'); e->put(e->ctx, 'x'); count += 2;
            char tmp[32]; int n = 0;
            if (!v) tmp[n++] = '0';
            while (v) { tmp[n++] = "0123456789abcdef"[v % 16]; v /= 16; }
            while (n) { e->put(e->ctx, tmp[--n]); count++; }
        } else if (conv == 'd' || conv == 'i') {
            long long sv;
            if (is_longlong) sv = va_arg(ap, long long);
            else if (is_long) sv = va_arg(ap, long);
            else if (is_short) sv = (short)va_arg(ap, int);
            else sv = va_arg(ap, int);
            unsigned long long v;
            if (sv < 0) { e->put(e->ctx, '-'); count++; v = (unsigned long long)(-(sv + 1)) + 1; }
            else v = (unsigned long long)sv;
            format_uint(e, v, 10, 0, width, zero, left);
            count += width > 0 ? width : 1;
        } else if (conv == 'u' || conv == 'x' || conv == 'X' || conv == 'o') {
            unsigned long long v = 0;
            PARSE_UINT(ap, v);
            format_uint(e, v, conv == 'o' ? 8 : (conv == 'u' ? 10 : 16), conv == 'X', width, zero, left);
            count += width > 0 ? width : 1;
        } else if (conv == 'n') {
            (void)va_arg(ap, int *);
        } else {
            e->put(e->ctx, '%'); e->put(e->ctx, conv); count += 2;
        }
    }
    return count;
}

static int put_file_ctx(void *ctx, char c) {
    FILE *f = (FILE *)ctx;
    sys_write(f->fd, &c, 1);
    return 1;
}
struct snprintf_ctx { char *buf; size_t size; size_t pos; };
static int put_buf_ctx(void *ctx, char c) {
    struct snprintf_ctx *s = (struct snprintf_ctx *)ctx;
    if (s->size && s->pos + 1 < s->size) s->buf[s->pos] = c;
    s->pos++;
    return 1;
}

int vprintf(const char *fmt, va_list ap) { return vfprintf(stdout, fmt, ap); }
int vfprintf(FILE *stream, const char *fmt, va_list ap) {
    struct emitter e = { put_file_ctx, stream };
    return format_core(&e, fmt, ap);
}
int vsnprintf(char *buf, size_t size, const char *fmt, va_list ap) {
    struct snprintf_ctx ctx = { buf, size, 0 };
    struct emitter e = { put_buf_ctx, &ctx };
    int n = format_core(&e, fmt, ap);
    if (size) buf[ctx.pos < size ? ctx.pos : size - 1] = 0;
    return n;
}
int printf(const char *fmt, ...) { va_list ap; va_start(ap, fmt); int n = vprintf(fmt, ap); va_end(ap); return n; }
int fprintf(FILE *stream, const char *fmt, ...) { va_list ap; va_start(ap, fmt); int n = vfprintf(stream, fmt, ap); va_end(ap); return n; }
int snprintf(char *buf, size_t size, const char *fmt, ...) { va_list ap; va_start(ap, fmt); int n = vsnprintf(buf, size, fmt, ap); va_end(ap); return n; }
int sprintf(char *buf, const char *fmt, ...) { va_list ap; va_start(ap, fmt); int n = vsnprintf(buf, (size_t)-1, fmt, ap); va_end(ap); return n; }

/* ---- stdio ---- */
FILE __obs_stdin = { 0, 0, 0 };
FILE __obs_stdout = { 1, 0, 0 };
FILE __obs_stderr = { 2, 0, 0 };
static int unget_char = EOF;

FILE *fopen(const char *path, const char *mode) {
    unsigned int flags = O_RDONLY;
    if (mode[0] == 'w') flags = O_WRONLY | O_CREAT | O_TRUNC;
    else if (mode[0] == 'a') flags = O_WRONLY | O_CREAT;
    else if (mode[0] == 'r' && mode[1] == '+') flags = O_RDWR;
    long fd = sys_open(path, strlen(path), flags);
    if (fd < 0) { errno = (int)-fd; return NULL; }
    if (mode[0] == 'a') sys_lseek((int)fd, 0, SEEK_END);
    FILE *f = (FILE *)malloc(sizeof(FILE));
    if (!f) { sys_close((int)fd); return NULL; }
    f->fd = (int)fd; f->eof = 0; f->error = 0;
    return f;
}
FILE *fdopen(int fd, const char *mode) {
    (void)mode;
    FILE *f = (FILE *)malloc(sizeof(FILE));
    if (!f) return NULL;
    f->fd = fd; f->eof = 0; f->error = 0;
    return f;
}
int fclose(FILE *stream) {
    if (!stream || stream == stdin || stream == stdout || stream == stderr) return 0;
    sys_close(stream->fd);
    return 0;
}
int fileno(FILE *stream) { return stream ? stream->fd : -1; }
void clearerr(FILE *stream) { if (stream) { stream->eof = 0; stream->error = 0; } }
int feof(FILE *stream) { return stream ? stream->eof : 0; }
int ferror(FILE *stream) { return stream ? stream->error : 0; }
int fflush(FILE *stream) { (void)stream; return 0; }

size_t fread(void *buf, size_t size, size_t count, FILE *stream) {
    if (!size || !count) return 0;
    size_t want = size * count;
    size_t got = 0;
    unsigned char *p = (unsigned char *)buf;
    while (got < want) {
        if (unget_char != EOF) { p[got++] = (unsigned char)unget_char; unget_char = EOF; continue; }
        long n = sys_read(stream->fd, p + got, want - got);
        if (n <= 0) { stream->eof = 1; break; }
        got += (size_t)n;
    }
    return got / size;
}
size_t fwrite(const void *buf, size_t size, size_t count, FILE *stream) {
    if (!size || !count) return 0;
    size_t want = size * count;
    size_t done = 0;
    const unsigned char *p = (const unsigned char *)buf;
    while (done < want) {
        long n = sys_write(stream->fd, p + done, want - done);
        if (n <= 0) { stream->error = 1; break; }
        done += (size_t)n;
    }
    return done / size;
}
int fgetc(FILE *stream) {
    if (unget_char != EOF) { int c = unget_char; unget_char = EOF; return c; }
    unsigned char c;
    long n = sys_read(stream->fd, &c, 1);
    if (n <= 0) { stream->eof = 1; return EOF; }
    return c;
}
int getchar(void) { return fgetc(stdin); }
int ungetc(int c, FILE *stream) { (void)stream; unget_char = c & 0xFF; return c; }
int fputc(int c, FILE *stream) { unsigned char b = (unsigned char)c; return sys_write(stream->fd, &b, 1) == 1 ? b : EOF; }
int putc(int c, FILE *stream) { return fputc(c, stream); }
int putchar(int c) { return fputc(c, stdout); }
int fputs(const char *s, FILE *stream) { size_t n = strlen(s); return fwrite(s, 1, n, stream) == n ? (int)n : EOF; }
int puts(const char *s) { int n = fputs(s, stdout); return fputc('\n', stdout) == EOF ? EOF : n; }
void perror(const char *s) { if (s) fprintf(stderr, "%s: %s\n", s, strerror(errno)); else fprintf(stderr, "%s\n", strerror(errno)); }

/* ---- unistd / sys wrappers ---- */
ssize_t write(int fd, const void *buf, size_t len) {
    long r = sys_write(fd, buf, len);
    if (r < 0) { errno = (int)-r; return -1; }
    return (ssize_t)r;
}
ssize_t read(int fd, void *buf, size_t len) {
    long r = sys_read(fd, buf, len);
    if (r < 0) { errno = (int)-r; return -1; }
    return (ssize_t)r;
}
int close(int fd) {
    long r = sys_close(fd);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
off_t lseek(int fd, off_t off, int whence) {
    long r = sys_lseek(fd, off, whence);
    if (r < 0) { errno = (int)-r; return -1; }
    return (off_t)r;
}
void *sbrk(long increment) {
    long r = sys_brk(increment);
    if (r < 0) { errno = ENOMEM; return (void *)-1; }
    return (void *)r;
}
unsigned long long uptime_ticks(void) { return (unsigned long long)sys_ticks(); }
int open(const char *path, int flags, ...) {
    long r = sys_open(path, strlen(path), (unsigned int)flags);
    if (r < 0) { errno = (int)-r; return -1; }
    return (int)r;
}
int mkdir(const char *path, mode_t mode) {
    (void)mode;
    long r = sys_mkdir(path, strlen(path));
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int unlink(const char *path) {
    long r = sys_unlink(path, strlen(path));
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int rename(const char *old, const char *newp) {
    long r = sys_rename(old, strlen(old), newp, strlen(newp));
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int chdir(const char *path) {
    long r = sys_chdir(path, strlen(path));
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
char *getcwd(char *buf, size_t len) {
    long r = sys_getcwd(buf, len);
    if (r < 0) { errno = (int)-r; return NULL; }
    return buf;
}
int stat(const char *path, struct stat *buf) {
    long r = obs_syscall6(SYS_STAT, (long)path, (long)strlen(path), (long)buf, 0, 0, 0);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int fstat(int fd, struct stat *buf) {
    long r = obs_syscall6(SYS_FSTAT, fd, (long)buf, 0, 0, 0, 0);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int uname(struct utsname *buf) {
    long r = sys_uname(buf);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int ioctl(int fd, unsigned long request, ...) {
    va_list ap; va_start(ap, request);
    unsigned long arg = va_arg(ap, unsigned long);
    va_end(ap);
    long r = sys_ioctl(fd, request, arg);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
int getdents(int fd, struct dirent *buf, unsigned int len) {
    long r = sys_getdents(fd, buf, len);
    if (r < 0) { errno = (int)-r; return -1; }
    return (int)r;
}
time_t time(time_t *out) {
    time_t now = (time_t)(sys_ticks() / 100);
    if (out) *out = now;
    return now;
}
int clock_gettime(int clock_id, struct timespec *ts) {
    long r = obs_syscall6(SYS_CLOCK_GETTIME, clock_id, (long)ts, 0, 0, 0, 0);
    if (r < 0) { errno = (int)-r; return -1; }
    return 0;
}
