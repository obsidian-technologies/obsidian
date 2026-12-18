#ifndef OBS_UNISTD_H
#define OBS_UNISTD_H
#include <sys/types.h>

#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2

long sys_write(int fd, const void *buf, size_t len);
long sys_read(int fd, void *buf, size_t len);
long sys_open(const char *path, size_t len, unsigned int flags);
long sys_close(int fd);
long sys_lseek(int fd, long off, int whence);
long sys_brk(long increment);
long sys_uname(void *out);
long sys_ioctl(int fd, unsigned long req, unsigned long arg);
long sys_getdents(int fd, void *buf, unsigned int len);
long sys_ticks(void);
long sys_getpid(void);
long sys_chdir(const char *path, size_t len);
long sys_getcwd(char *buf, size_t len);
long sys_mkdir(const char *path, size_t len);
long sys_unlink(const char *path, size_t len);
long sys_rename(const char *old, size_t old_len, const char *newp, size_t new_len);
long sys_exit(int code);

ssize_t write(int fd, const void *buf, size_t len);
ssize_t read(int fd, void *buf, size_t len);
int close(int fd);
off_t lseek(int fd, off_t off, int whence);
void *sbrk(long increment);
unsigned long long uptime_ticks(void);
#endif
