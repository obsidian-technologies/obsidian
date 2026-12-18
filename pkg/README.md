# Obsidian packages

This folder is the source of truth for package-manager data and bootstrap package definitions.

## Current status (M2/M3 bootstrap)
- Active package manager module: `pkg/src/koblem.rs` (compiled into the kernel for now).
- Kernel bootstrap shell exposes `koblem ...` commands.
- Install target is in-memory ramfs (`/var/lib/koblem/installed`), not persistent disk yet.

## Layout
- `pkg/src/lib.rs` - package module exports
- `pkg/src/koblem.rs` - package manifest/registry + install logic (bootstrap)
- `pkg/packages/` - future on-disk package recipes/manifests (`.kob` build metadata)

## Planned (M3+)
- Real `.kob` package format (metadata + payload)
- `sudo koblem install -P fastfetch`
- `koblem search/install/remove/update/upgrade`
- disk-backed package database and cache
- signed packages / checksums
