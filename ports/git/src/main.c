/* git-lite bootstrap: real argv/fs syscalls; full git clone pending network. */
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

static int make_dir(const char *path) {
    return mkdir(path, 0755);
}

int main(int argc, char **argv) {
    if (argc < 2) { printf("usage: git-lite <version|init|status>\n"); return 1; }
    if (strcmp(argv[1], "--version") == 0 || strcmp(argv[1], "version") == 0) {
        printf("git version 2.46.0 (Obsidian bootstrap)\n");
        return 0;
    }
    if (strcmp(argv[1], "init") == 0) {
        if (make_dir(".git") != 0 || make_dir(".git/objects") != 0 || make_dir(".git/refs") != 0) {
            printf("git-lite: init failed\n"); return 2;
        }
        printf("[ok] Initialized empty Git repository in .git/\n");
        printf("note: bootstrap repository; full git objects/index pending.\n");
        return 0;
    }
    if (strcmp(argv[1], "status") == 0) {
        struct stat st;
        if (stat(".git", &st) != 0) { printf("fatal: not a git repository\n"); return 3; }
        printf("On branch main\n\nNo commits yet (bootstrap)\n");
        return 0;
    }
    if (strcmp(argv[1], "clone") == 0) {
        printf("git clone: network stack/DNS/TLS not available in M3 bootstrap.\n");
        return 4;
    }
    printf("git-lite: unsupported command '%s'\n", argv[1]);
    return 5;
}
