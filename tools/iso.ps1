param()

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Ensure kernel is built
$kernelElf = Join-Path $root "build/kernel/obsidian-kernel.elf"
if (-not (Test-Path $kernelElf)) {
    Write-Host "[obsidian] Kernel not found, building first..." -ForegroundColor Yellow
    & (Join-Path $root "tools/build.ps1")
    if ($LASTEXITCODE -ne 0) { throw "build failed" }
}

$isoRoot = Join-Path $root "build/iso-root"
$bootDir = Join-Path $isoRoot "boot"
$grubDir = Join-Path $bootDir "grub"

if (Test-Path $isoRoot) { Remove-Item -Recurse -Force $isoRoot }
New-Item -ItemType Directory -Force -Path $grubDir | Out-Null

Copy-Item -Force $kernelElf (Join-Path $bootDir "obsidian-kernel.elf")
Copy-Item -Force (Join-Path $root "boot/grub/grub.cfg") (Join-Path $grubDir "grub.cfg")

$outIso = Join-Path $root "build/obsidian-os.iso"
if (Test-Path $outIso) { Remove-Item -Force $outIso }

function Resolve-GrubMkrescue {
    if ($env:OBSIDIAN_GRUB_MKRESCUE -and (Test-Path $env:OBSIDIAN_GRUB_MKRESCUE)) {
        return $env:OBSIDIAN_GRUB_MKRESCUE
    }
    $cmd = Get-Command grub-mkrescue -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = @(
        "C:\msys64\usr\bin\grub-mkrescue",
        "C:\msys64\mingw64\bin\grub-mkrescue.exe",
        "C:\msys64\ucrt64\bin\grub-mkrescue.exe"
    )
    foreach ($c in $candidates) { if (Test-Path $c) { return $c } }
    return $null
}

$grub = Resolve-GrubMkrescue
if ($grub) {
    Write-Host "[obsidian] Creating ISO with grub-mkrescue: $grub" -ForegroundColor Cyan
    $grubDirBin = Split-Path $grub -Parent
    $env:PATH = "$grubDirBin;$env:PATH"
    & $grub -o $outIso $isoRoot
    if ($LASTEXITCODE -ne 0) { throw "grub-mkrescue failed" }
    Write-Host "[obsidian] ISO created: $outIso" -ForegroundColor Green
    exit 0
}

# Fallback: use WSL (Arch/Ubuntu/etc.) when grub-mkrescue isn't on Windows.
$wsl = Get-Command wsl.exe -ErrorAction SilentlyContinue
if ($wsl) {
    $distro = if ($env:OBSIDIAN_WSL_DISTRO) { $env:OBSIDIAN_WSL_DISTRO } else { "archlinux" }
    # Convert Windows path to WSL path manually (avoids wslpath quoting/backslash issues)
    $drive = $root.Substring(0,1).ToLower()
    $rest = $root.Substring(2).Replace('\','/')
    $wslRoot = "/mnt/$drive$rest"

    Write-Host "[obsidian] grub-mkrescue not found on Windows; using WSL ($distro) fallback..." -ForegroundColor Yellow
    Write-Host "  WSL path: $wslRoot"

    # Verify distro is available
    & wsl.exe -d $distro -- bash -lc "echo wsl-ok" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "WSL distro '$distro' not available. Set OBSIDIAN_WSL_DISTRO." }

    & wsl.exe -d $distro -- bash -lc "command -v grub-mkrescue >/dev/null 2>&1 && command -v xorriso >/dev/null 2>&1 && command -v mtools >/dev/null 2>&1"
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[obsidian] Installing grub/xorriso/mtools inside WSL ($distro)..." -ForegroundColor Yellow
        & wsl.exe -d $distro -u root -- bash -lc "pacman -Sy --noconfirm grub xorriso mtools dosfstools"
        if ($LASTEXITCODE -ne 0) { throw "Failed to install grub tools inside WSL distro '$distro'" }
    }

    $isoCmd = "set -e; cd '$wslRoot'; rm -f build/obsidian-os.iso; grub-mkrescue -o build/obsidian-os.iso build/iso-root"
    & wsl.exe -d $distro -- bash -lc $isoCmd
    if ($LASTEXITCODE -ne 0) { throw "grub-mkrescue failed inside WSL" }
    if (-not (Test-Path $outIso)) { throw "ISO was not created at $outIso" }
    Write-Host "[obsidian] ISO created: $outIso" -ForegroundColor Green
    exit 0
}

throw "grub-mkrescue not found. Install MSYS2 grub or set OBSIDIAN_GRUB_MKRESCUE, or use WSL (set OBSIDIAN_WSL_DISTRO)."
