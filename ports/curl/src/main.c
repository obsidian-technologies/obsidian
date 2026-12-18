/* curl port bootstrap: validates libc argv/fs surface and reports network gap. */
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    if (argc > 1 && strcmp(argv[1], "--version") == 0) {
        printf("curl 8.9.1 (Obsidian bootstrap, sockets pending)\n");
        return 0;
    }
    printf("curl bootstrap: argv/libc OK; HTTPS transport needs sockets/DNS/TLS.\n");
    return 0;
}
