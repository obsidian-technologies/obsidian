#ifndef OBS_SYS_STAT_H
#define OBS_SYS_STAT_H
#include <sys/types.h>

/* Matches the kernel's bootstrap Stat ABI. */
struct stat {
    unsigned short st_kind;   /* 1=file, 2=dir */
    unsigned short st_mode;
    unsigned long long st_size;
    unsigned long long st_ino;
};

#define S_IFMT 0xF000
#define S_IFREG 0x8000
#define S_IFDIR 0x4000
#define S_IRUSR 0400
#define S_IWUSR 0200
#define S_IXUSR 0100
#define S_IRGRP 0040
#define S_IWGRP 0020
#define S_IXGRP 0010
#define S_IROTH 0004
#define S_IWOTH 0002
#define S_IXOTH 0001

int stat(const char *path, struct stat *buf);
int fstat(int fd, struct stat *buf);
int mkdir(const char *path, mode_t mode);
int unlink(const char *path);
int rename(const char *old, const char *new);
#endif
