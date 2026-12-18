#ifndef OBS_SYS_UTSNAME_H
#define OBS_SYS_UTSNAME_H
struct utsname {
    char sysname[32];
    char nodename[32];
    char release[32];
    char version[32];
    char machine[16];
};
int uname(struct utsname *buf);
#endif
