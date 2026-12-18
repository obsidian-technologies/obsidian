# koblem (userland)

Userland CLI for the Obsidian package manager.

Status:
- Package manager source of truth: `pkg/src/koblem.rs`
- Kernel bootstrap command: `koblem ...` (works now in shell)
- This binary will become the real `/bin/koblem` once userland exec/syscalls are ready.

Planned commands:
- `sudo koblem install -P fastfetch`
- `koblem search <name>`
- `koblem remove <name>`
- `koblem update`
