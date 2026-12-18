#ifndef OBS_DIRENT_H
#define OBS_DIRENT_H
#include <stdint.h>
struct dirent {
    uint64_t d_ino;
    unsigned char d_type;     /* 1=file, 2=dir */
    unsigned char name_len;
    char d_name[32];
};
int getdents(int fd, struct dirent *buf, unsigned int len);
#endif
