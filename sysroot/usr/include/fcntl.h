#ifndef OBS_FCNTL_H
#define OBS_FCNTL_H
#define O_RDONLY 0
#define O_WRONLY 1
#define O_RDWR 2
#define O_CREAT 0x40
#define O_EXCL 0x80
#define O_TRUNC 0x200
#define O_APPEND 0x400
#define O_READ O_RDONLY
#define O_WRITE O_WRONLY
int open(const char *path, int flags, ...);
#endif
