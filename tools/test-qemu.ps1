param(
    [string]$IsoPath,
    [int]$BootTimeoutSeconds = 40,
    [string]$LogPath
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

if (-not $IsoPath) { $IsoPath = Join-Path $root "build/obsidian-os.iso" }
if (-not (Test-Path $IsoPath)) { throw "ISO not found at $IsoPath. Run tools/iso.ps1 first." }
if (-not $LogPath) { $LogPath = Join-Path $root "build/qemu-test.log" }
$inPath = Join-Path $root "build/qemu-test.in"
$errPath = Join-Path $root "build/qemu-test.err"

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
if (-not $qemu) { throw "qemu-system-x86_64 not found. Install QEMU or set OBSIDIAN_QEMU." }

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $LogPath) | Out-Null
[IO.File]::WriteAllText($inPath, "")
[IO.File]::WriteAllText($LogPath, "")
[IO.File]::WriteAllText($errPath, "")

$inputStream = [IO.FileStream]::new($inPath, [IO.FileMode]::Open, [IO.FileAccess]::Write, [IO.FileShare]::ReadWrite)
$writer = [IO.StreamWriter]::new($inputStream)
$writer.AutoFlush = $true

function Read-Log {
    if (-not (Test-Path $LogPath)) { return "" }
    $fs = [IO.FileStream]::new($LogPath, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
    $reader = [IO.StreamReader]::new($fs)
    try { return $reader.ReadToEnd() } finally { $reader.Dispose(); $fs.Dispose() }
}

function Send-Command([string]$line, [int]$DelayMs = 650) {
    $writer.WriteLine($line)
    $writer.Flush()
    Start-Sleep -Milliseconds $DelayMs
}

$proc = $null
try {
    Write-Host "[obsidian] Starting QEMU test session..." -ForegroundColor Cyan
    $proc = Start-Process -FilePath $qemu -PassThru -WindowStyle Hidden `
        -RedirectStandardInput $inPath `
        -RedirectStandardOutput $LogPath `
        -RedirectStandardError $errPath `
        -ArgumentList @("-cdrom", $IsoPath, "-m", "512M", "-serial", "stdio", "-display", "none", "-no-reboot")
    Write-Host "  qemu pid: $($proc.Id)"

    $deadline = (Get-Date).AddSeconds($BootTimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        if ((Read-Log) -match "System ready") { break }
        Start-Sleep -Milliseconds 250
    }
    if ((Read-Log) -notmatch "System ready") {
        throw "Kernel did not reach shell within $BootTimeoutSeconds seconds."
    }

    Send-Command "koblem install -P zlib"
    Send-Command "zlib-test"
    Send-Command "koblem install -P fastfetch"
    Send-Command "fastfetch.elf"
    Send-Command "koblem install -P openssl"
    Send-Command "openssl-info"
    Send-Command "koblem install -P curl"
    Send-Command "curl-info"
    Send-Command "koblem install -P git"
    Send-Command "git-lite --version"
    Send-Command "git-lite init"
    Send-Command "git-lite status"
    Start-Sleep -Seconds 2
}
finally {
    if ($null -ne $proc -and -not $proc.HasExited) { $proc.Kill() }
    if ($null -ne $proc) { $proc.WaitForExit(3000) | Out-Null }
    $writer.Dispose()
    $inputStream.Dispose()
    Write-Host "[obsidian] QEMU log: $LogPath" -ForegroundColor Cyan
}

$text = Read-Log
$lines = $text -split "`r?`n"
$interesting = $lines | Where-Object {
    $_ -match "zlib|fastfetch|OpenSSL|curl|git|exec:|EXCEPTION|failed|FAIL|ELF64|Ports:"
}
$interesting | Select-Object -Last 140

if (-not $interesting) {
    Write-Host "[obsidian] No port-related output captured." -ForegroundColor Yellow
}
