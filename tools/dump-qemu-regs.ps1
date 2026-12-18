param(
    [string]$IsoPath,
    [int]$WaitSeconds = 10,
    [int]$Port = 4555
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $IsoPath) { $IsoPath = Join-Path $root "build/obsidian-os.iso" }

$qemu = $env:OBSIDIAN_QEMU
if (-not $qemu) {
    $cmd = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
    if ($cmd) { $qemu = $cmd.Source }
}
if (-not $qemu) { $qemu = "C:\Program Files\qemu\qemu-system-x86_64.exe" }
if (-not (Test-Path $qemu)) { throw "qemu not found: $qemu" }

$proc = Start-Process -FilePath $qemu -PassThru -WindowStyle Hidden -ArgumentList @(
    "-cdrom", $IsoPath,
    "-m", "512M",
    "-display", "none",
    "-no-reboot",
    "-serial", "file:build/qemu-monitor-serial.log",
    "-monitor", "tcp:127.0.0.1:$Port,server,nowait"
)

try {
    Start-Sleep -Seconds $WaitSeconds
    $client = [Net.Sockets.TcpClient]::new()
    $client.Connect("127.0.0.1", $Port)
    $stream = $client.GetStream()

    $buf = [byte[]]::new(8192)
    $deadline = (Get-Date).AddSeconds(2)
    while ((Get-Date) -lt $deadline -and $stream.DataAvailable) {
        [void]$stream.Read($buf, 0, $buf.Length)
    }

    $cmd = [Text.Encoding]::ASCII.GetBytes("info registers`n")
    $stream.Write($cmd, 0, $cmd.Length)
    $stream.Flush()

    $text = [Text.StringBuilder]::new()
    $deadline = (Get-Date).AddSeconds(3)
    while ((Get-Date) -lt $deadline) {
        if ($stream.DataAvailable) {
            $n = $stream.Read($buf, 0, $buf.Length)
            if ($n -gt 0) { [void]$text.Append([Text.Encoding]::ASCII.GetString($buf, 0, $n)) }
        } else {
            Start-Sleep -Milliseconds 50
        }
    }
    Write-Output $text.ToString()

    $client.Dispose()
}
finally {
    if (-not $proc.HasExited) { $proc.Kill() }
    $proc.WaitForExit(3000) | Out-Null
}
