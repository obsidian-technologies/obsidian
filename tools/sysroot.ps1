param([string]$Sysroot = (Join-Path (Split-Path -Parent $PSScriptRoot) "sysroot"))
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $Sysroot, (Join-Path $Sysroot "usr/include"), (Join-Path $Sysroot "usr/lib"), (Join-Path $Sysroot "usr/bin"), (Join-Path $Sysroot "etc") | Out-Null
@"
ObsidianOS sysroot (bootstrap)
arch=x86_64
libc=none-yet
created_by=tools/sysroot.ps1
"@ | Set-Content -Path (Join-Path $Sysroot "etc/obsidian-sysroot.txt") -Encoding ASCII
Write-Host "[obsidian] sysroot ready: $Sysroot" -ForegroundColor Green
