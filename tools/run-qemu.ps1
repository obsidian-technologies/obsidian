param(
    [string]$IsoPath,
    [switch]$Headless
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

if (-not $IsoPath) { $IsoPath = Join-Path $root "build/obsidian-os.iso" }
if (-not (Test-Path $IsoPath)) { throw "ISO not found at $IsoPath. Run tools/iso.ps1 first." }

$qemu = $env:OBSIDIAN_QEMU
if (-not $qemu) {
    $cmd = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
    if ($cmd) { $qemu = $cmd.Source }
}
if (-not $qemu) {
    foreach ($c in @(
        "C:\Program Files\qemu\qemu-system-x86_64.exe",
        "C:\Program Files (x86)\qemu\qemu-system-x86_64.exe"
    )) { if (Test-Path $c) { $qemu = $c; break } }
}
if (-not $qemu) { throw "qemu-system-x86_64 not found. Install QEMU for Windows or set OBSIDIAN_QEMU." }

$args = @(
    "-cdrom", $IsoPath,
    "-m", "512M",
    "-serial", "stdio",
    "-no-reboot"
)
if ($Headless) { $args += @("-display", "none") }

Write-Host "[obsidian] Launching QEMU..." -ForegroundColor Cyan
Write-Host "  ISO: $IsoPath"
& $qemu @args
