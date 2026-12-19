param(
    [string]$IsoPath,
    [int]$BootTimeoutSeconds = 60,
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

function Wait-For([string]$Pattern, [int]$TimeoutSeconds) {
    $deadline = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        if ((Read-Log) -match $Pattern) { return $true }
        Start-Sleep -Milliseconds 100
    }
    return $false
}

function Send-Raw([string]$line) {
    # For full-screen apps that took over the console; no prompt is expected
    # until the app exits. Send the exit key, then wait for the shell prompt.
    Start-Sleep -Milliseconds 150
    foreach ($ch in $line.ToCharArray()) {
        $writer.Write($ch)
        $writer.Flush()
        Start-Sleep -Milliseconds 40
    }
    $writer.WriteLine("")
    $writer.Flush()
    if (-not (Wait-For '(?m)^obsidian:/\$\s*$' 25)) {
        throw "Raw input did not return to prompt: $line"
    }
    Start-Sleep -Milliseconds 150
}

function Send-CommandNoWait([string]$line) {
    # Send a command but do not wait for the prompt (used for full-screen apps).
    if (-not (Wait-For '(?m)^obsidian:/\$\s*$' 20)) {
        throw "Shell prompt not seen before command: $line"
    }
    Start-Sleep -Milliseconds 150
    foreach ($ch in $line.ToCharArray()) {
        $writer.Write($ch)
        $writer.Flush()
        Start-Sleep -Milliseconds 40
    }
    $writer.WriteLine("")
    $writer.Flush()
    if (-not (Wait-For ([regex]::Escape($line)) 10)) {
        throw "Command echo not seen: $line"
    }
}

function Send-Command([string]$line) {
    if (-not (Wait-For '(?m)^obsidian:/\$\s*$' 20)) {
        throw "Shell prompt not seen before command: $line"
    }
    Start-Sleep -Milliseconds 150
    foreach ($ch in $line.ToCharArray()) {
        $writer.Write($ch)
        $writer.Flush()
        Start-Sleep -Milliseconds 40
    }
    $writer.WriteLine("")
    $writer.Flush()
    if (-not (Wait-For ([regex]::Escape($line)) 10)) {
        throw "Command echo not seen: $line"
    }
    if (-not (Wait-For '(?m)^obsidian:/\$\s*$' 20)) {
        throw "Command did not finish: $line"
    }
    Start-Sleep -Milliseconds 150
}

$proc = $null
try {
    Write-Host "[obsidian] Starting QEMU port test..." -ForegroundColor Cyan
    $proc = Start-Process -FilePath $qemu -PassThru -WindowStyle Hidden `
        -RedirectStandardInput $inPath `
        -RedirectStandardOutput $LogPath `
        -RedirectStandardError $errPath `
        -ArgumentList @("-cdrom", $IsoPath, "-m", "512M", "-serial", "stdio", "-display", "none", "-no-reboot")
    Write-Host "  qemu pid: $($proc.Id)"

    if (-not (Wait-For "System ready" $BootTimeoutSeconds)) {
        throw "Kernel did not reach shell within $BootTimeoutSeconds seconds."
    }
    if (-not (Wait-For '(?m)^obsidian:/\$\s*$' 20)) {
        throw "Shell prompt did not appear."
    }

    Send-Command "koblem install -P zlib"
    Send-Command "zlib-test"
    Send-Command "koblem ports"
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
    Send-Command "pci"
    Send-Command "net"
    Send-Command "koblem source zlib"
    Send-CommandNoWait "desktop"
    Start-Sleep -Seconds 2
    Send-Raw "q"
    Start-Sleep -Seconds 2
}
catch {
    Write-Host "[obsidian] TEST ERROR: $($_.Exception.Message)" -ForegroundColor Red
    throw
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
    $_ -match "zlib|fastfetch|OpenSSL|curl|git|exec:|EXCEPTION|failed|FAIL|ELF64|Ports:|install|PCI|Network|ethernet|wifi|\\.kb|desktop"
}
$interesting | Select-Object -Last 160

if (-not $interesting) {
    Write-Host "[obsidian] No port-related output captured." -ForegroundColor Yellow
}
