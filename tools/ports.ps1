param(
  [string]$Name,
  [switch]$List,
  [switch]$Fetch
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$portsDir = Join-Path $root "ports"
$cacheDir = Join-Path $root "build/ports/src"
New-Item -ItemType Directory -Force -Path $cacheDir | Out-Null

function Get-PortNames {
  Get-ChildItem -Directory $portsDir | Where-Object { Test-Path (Join-Path $_.FullName 'port.toml') } | Select-Object -ExpandProperty Name
}

function Read-PortField([string]$PortName, [string]$Field) {
  $manifest = Join-Path $portsDir "$PortName/port.toml"
  if (-not (Test-Path $manifest)) { throw "Port not found: $PortName" }
  $prefix = $Field + " = "
  foreach ($line in (Get-Content $manifest)) {
    if ($line.StartsWith($prefix)) {
      return $line.Substring($prefix.Length).Trim().Trim('"')
    }
  }
  return $null
}

function Show-Port([string]$PortName) {
  $manifest = Join-Path $portsDir "$PortName/port.toml"
  Write-Host "[ports] $PortName" -ForegroundColor Cyan
  Get-Content $manifest | ForEach-Object { Write-Host "  $_" }
}

if ($List -or -not $Name) {
  Write-Host "Available ports (dependency order target): zlib, fastfetch, openssl, curl, git" -ForegroundColor Cyan
  foreach ($n in Get-PortNames) {
    $ver = Read-PortField $n 'version'
    Write-Host (" - {0} {1}" -f $n, $ver)
  }
  exit 0
}

$manifest = Join-Path $portsDir "$Name/port.toml"
if (-not (Test-Path $manifest)) { throw "Port not found: $Name" }
Show-Port $Name

$src = Read-PortField $Name 'source'
if ($Fetch -and $src) {
  $file = Split-Path $src -Leaf
  $out = Join-Path $cacheDir $file
  if (-not (Test-Path $out)) {
    Write-Host "[ports] Downloading $src" -ForegroundColor Yellow
    Invoke-WebRequest -Uri $src -OutFile $out
  } else {
    Write-Host "[ports] Source already cached: $out" -ForegroundColor DarkGray
  }
  Write-Host "[ports] Cached at: $out" -ForegroundColor Green
}

Write-Host "[ports] Source cache only. Use tools/koblem-source.ps1 -Name <name> -Fetch -Build -Install for a .kb-driven build." -ForegroundColor Cyan
Write-Host "[ports] zlib uses real upstream core sources. fastfetch/openssl/curl/git guest ELFs are bootstrap frontends; upstream ports still pending." -ForegroundColor Yellow
