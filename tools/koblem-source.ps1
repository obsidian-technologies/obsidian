param(
    [string]$Name,
    [switch]$List,
    [switch]$Fetch,
    [switch]$Build,
    [switch]$Install
)

# Host-side half of the koblem ".kb" source-package workflow.
# Reads pkg/packages/<name>.kb, fetches GitHub sources, compiles a freestanding
# Obsidian ELF, and stages it for embedding by the next kernel build.

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$packagesDir = Join-Path $root "pkg/packages"
$cacheDir = Join-Path $root "build/ports/src"
$stageDir = Join-Path $root "build/koblem-install"
New-Item -ItemType Directory -Force -Path $cacheDir, $stageDir | Out-Null

function Read-Kb([string]$Path) {
    $map = @{}
    $section = ""
    foreach ($line in (Get-Content $Path)) {
        $text = $line.Trim()
        if ($text -eq "" -or $text.StartsWith("#")) { continue }
        if ($text.StartsWith("[") -and $text.EndsWith("]")) {
            $section = $text.Trim('[', ']')
            continue
        }
        $eq = $text.IndexOf('=')
        if ($eq -lt 0) { continue }
        $key = "{0}.{1}" -f $section, $text.Substring(0, $eq).Trim()
        $map[$key] = $text.Substring($eq + 1).Trim().Trim('"')
    }
    return $map
}

function Get-KbPackages {
    foreach ($file in (Get-ChildItem -Path $packagesDir -Filter "*.kb" -File | Sort-Object Name)) {
        Read-Kb $file.FullName
    }
}

function Show-Kb($map) {
    Write-Host ("[koblem] {0} {1} ({2})" -f $map['package.name'], $map['package.version'], $map['package.type']) -ForegroundColor Cyan
    Write-Host ("  source : {0}" -f $map['package.source'])
    Write-Host ("  depends: {0}" -f $map['package.depends'])
    Write-Host ("  build  : {0}" -f $map['build.method'])
    Write-Host ("  install: {0}" -f $map['install.binary'])
    Write-Host ("  note   : {0}" -f $map['package.note'])
}

if ($List -or -not $Name) {
    Write-Host "[koblem] Available .kb source packages:" -ForegroundColor Cyan
    foreach ($kb in Get-KbPackages) {
        Write-Host (" - {0} {1}" -f $kb['package.name'], $kb['package.version'])
    }
    Write-Host "[koblem] Example: powershell -ExecutionPolicy Bypass -File .\tools\koblem-source.ps1 -Name zlib -Fetch -Build -Install"
    exit 0
}

$pkg = Get-KbPackages | Where-Object { $_['package.name'] -eq $Name } | Select-Object -First 1
if (-not $pkg) { throw "No .kb package named '$Name'. Run with -List." }
Show-Kb $pkg

if ($Fetch) {
    $source = $pkg['package.source']
    $file = [IO.Path]::GetFileName($source)
    $out = Join-Path $cacheDir $file
    if (-not (Test-Path $out)) {
        Write-Host "[koblem] Fetching $source" -ForegroundColor Yellow
        Invoke-WebRequest -Uri $source -OutFile $out
    } else {
        Write-Host "[koblem] Source already cached: $out" -ForegroundColor DarkGray
    }
    Write-Host "[koblem] Cached at: $out" -ForegroundColor Green
}

if ($Build) {
    $tool = Join-Path $root $pkg['build.tool']
    $filter = $pkg['build.filter']
    Write-Host "[koblem] Building $Name via $tool -Only $filter" -ForegroundColor Cyan
    & $tool -Only $filter
    if ($LASTEXITCODE -ne 0) { throw "source build failed for $Name" }
}

if ($Install) {
    $target = Join-Path $root $pkg['install.target']
    if (-not (Test-Path $target)) { throw "Built binary not found: $target. Run with -Build first." }
    $binary = [IO.Path]::GetFileName($pkg['install.binary'])
    $staged = Join-Path $stageDir $binary
    Copy-Item -Force $target $staged
    Write-Host "[koblem] Staged $staged" -ForegroundColor Green
    Write-Host "[koblem] Next: rebuild the kernel to embed the ELF, then in the guest run:" -ForegroundColor Green
    Write-Host ("           koblem install -P {0}" -f $Name)
}

if (-not ($Fetch -or $Build -or $Install)) {
    Write-Host "[koblem] Inspection only. Add -Fetch, -Build, and/or -Install to run the pipeline." -ForegroundColor Yellow
}
