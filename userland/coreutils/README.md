# Obsidian coreutils (userland)

Userland core utilities for Obsidian OS.

Current status:
- Sources are in this folder.
- During M2 bootstrap, kernel shell provides builtins for these commands.
- As M3 lands (ELF loader + syscalls + libobsidian runtime), these become real `/bin/*` programs.

Commands:
- echo, ls, cat, pwd, mkdir, touch, stat
