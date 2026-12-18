/* Obsidian-native fastfetch frontend using the M3 syscall surface. */
#include <stdio.h>
#include <string.h>
#include <sys/utsname.h>
#include <sys/ioctl.h>
#include <unistd.h>

int main(int argc, char **argv) {
    (void)argc; (void)argv;
    struct utsname u;
    struct winsize ws;
    unsigned long long ticks = uptime_ticks();
    unsigned long long secs = ticks / 100;

    if (uname(&u) != 0) { printf("fastfetch: uname failed\n"); return 1; }
    ws.ws_row = 0; ws.ws_col = 0;
    ioctl(1, TIOCGWINSZ, (unsigned long)&ws);

    printf("        .--.        obsidian@obsidian\n");
    printf("       |o_o |       -------------------\n");
    printf("       |:_/ |       OS: %s %s\n", u.sysname, u.machine);
    printf("      //   \\ \\      Kernel: %s\n", u.release);
    printf("     (|     | )     Version: %s\n", u.version);
    printf("    /'\\_   _/`\\     Uptime: %llum %llus\n", secs / 60, secs % 60);
    printf("    \\___)=(___/     Shell: obsidian-sh (bootstrap)\n");
    printf("                    PkgMgr: koblem v0.3.0\n");
    printf("                    TTY: %ux%u\n", (unsigned)ws.ws_col, (unsigned)ws.ws_row);
    printf("                    Ports: zlib fastfetch openssl curl git\n");
    return 0;
}
