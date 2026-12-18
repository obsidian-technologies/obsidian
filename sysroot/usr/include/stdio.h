#ifndef OBS_STDIO_H
#define OBS_STDIO_H
#include <stddef.h>
#include <stdarg.h>

typedef struct {
    int fd;
    int eof;
    int error;
} FILE;

extern FILE __obs_stdin;
extern FILE __obs_stdout;
extern FILE __obs_stderr;
#define stdin (&__obs_stdin)
#define stdout (&__obs_stdout)
#define stderr (&__obs_stderr)

#define EOF (-1)
#define BUFSIZ 512

#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2

FILE *fopen(const char *path, const char *mode);
FILE *fdopen(int fd, const char *mode);
int fclose(FILE *stream);
int fileno(FILE *stream);
void clearerr(FILE *stream);
int feof(FILE *stream);
int ferror(FILE *stream);
int fflush(FILE *stream);
size_t fread(void *buf, size_t size, size_t count, FILE *stream);
size_t fwrite(const void *buf, size_t size, size_t count, FILE *stream);
int fgetc(FILE *stream);
int fputc(int c, FILE *stream);
int putc(int c, FILE *stream);
int putchar(int c);
int getchar(void);
int puts(const char *s);
int fputs(const char *s, FILE *stream);
int ungetc(int c, FILE *stream);
void perror(const char *s);

int printf(const char *fmt, ...);
int fprintf(FILE *stream, const char *fmt, ...);
int sprintf(char *buf, const char *fmt, ...);
int snprintf(char *buf, size_t size, const char *fmt, ...);
int vprintf(const char *fmt, va_list ap);
int vfprintf(FILE *stream, const char *fmt, va_list ap);
int vsnprintf(char *buf, size_t size, const char *fmt, va_list ap);
#endif
