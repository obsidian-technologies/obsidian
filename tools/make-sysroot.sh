#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SYSROOT="${SYSROOT:-$ROOT/sysroot}"
mkdir -p "$SYSROOT/usr/include" "$SYSROOT/usr/lib" "$SYSROOT/usr/bin" "$SYSROOT/etc"
cat > "$SYSROOT/etc/obsidian-sysroot.txt" <<EOF
ObsidianOS sysroot (bootstrap)
arch=x86_64
libc=none-yet
created_by=tools/sysroot.ps1
EOF
echo "[obsidian] sysroot ready: $SYSROOT"
