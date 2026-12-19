param(
    [string]$Only = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$clang = if ($env:OBSIDIAN_CLANG) { $env:OBSIDIAN_CLANG } else { "clang" }
$lld = if ($env:OBSIDIAN_LLD) { $env:OBSIDIAN_LLD } else { "ld.lld" }
$sysroot = Join-Path $root "sysroot"
$include = Join-Path $sysroot "usr/include"
$outDir = Join-Path $root "build/userland"
$objDir = Join-Path $outDir "obj"
$portsSrc = Join-Path $root "build/ports/src"
$zlibSrc = Join-Path $portsSrc "zlib-1.3.1"
$zlibArchive = Join-Path $portsSrc "zlib-1.3.1.tar.gz"
$zlibInclude = Join-Path $root "build/ports/include/zlib"

New-Item -ItemType Directory -Force -Path $outDir, $objDir, $portsSrc, $zlibInclude | Out-Null

function Wanted([string]$name) {
    return ($Only -eq "" -or $Only -eq $name)
}

& (Join-Path $root "tools/sysroot.ps1") | Out-Host

function Invoke-Clang([string[]]$CommandArgs) {
    & $clang @CommandArgs
    if ($LASTEXITCODE -ne 0) { throw "clang failed: $($CommandArgs -join ' ')" }
}

function Invoke-Lld([string[]]$CommandArgs) {
    & $lld @CommandArgs
    if ($LASTEXITCODE -ne 0) { throw "ld.lld failed: $($CommandArgs -join ' ')" }
}

# --- upstream zlib source cache/extract ---
if (Wanted "zlib") {
    if (-not (Test-Path $zlibArchive)) {
        Write-Host "[userland] Fetching upstream zlib..." -ForegroundColor Cyan
        & (Join-Path $root "tools/ports.ps1") -Name zlib -Fetch | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "zlib fetch failed" }
    }
    if (-not (Test-Path $zlibSrc)) {
        Write-Host "[userland] Extracting upstream zlib..." -ForegroundColor Cyan
        & tar -xzf $zlibArchive -C $portsSrc
        if ($LASTEXITCODE -ne 0) { throw "zlib extract failed" }
    }

    Copy-Item -Force (Join-Path $root "lib/obsidian.h") (Join-Path $include "obsidian.h")
    Copy-Item -Force (Join-Path $zlibSrc "zlib.h") (Join-Path $zlibInclude "zlib.h")
    Copy-Item -Force (Join-Path $zlibSrc "zconf.h.in") (Join-Path $zlibInclude "zconf.h")
}

$common = @(
    "--target=x86_64-unknown-none-elf",
    "-ffreestanding", "-fno-builtin", "-fno-stack-protector", "-fno-pic",
    "-mno-red-zone", "-mno-mmx", "-mno-sse", "-mno-sse2",
    "-nostdlib", "-O2", "-Wall", "-Wextra",
    "-isystem", $include
)

$libcSrc = Join-Path $root "userland/libc/src/libc.c"
$crt0Src = Join-Path $root "userland/libc/src/crt0.S"
$libcObj = Join-Path $objDir "libc.o"
$crt0Obj = Join-Path $objDir "crt0.o"

Write-Host "[userland] Building obsidian libc..." -ForegroundColor Cyan
Invoke-Clang -CommandArgs ($common + @("-c", $libcSrc, "-o", $libcObj))
Invoke-Clang -CommandArgs ($common + @("-c", $crt0Src, "-o", $crt0Obj))

$userLink = Join-Path $root "userland/user.ld"

function Build-UserElf {
    param(
        [string]$Name,
        [string[]]$Sources,
        [string[]]$ExtraInclude = @(),
        [string[]]$Defines = @()
    )

    Write-Host "[userland] Building $Name.elf..." -ForegroundColor Cyan
    $objs = @()
    $incArgs = @()
    foreach ($dir in $ExtraInclude) { $incArgs += @("-I", $dir) }
    foreach ($src in $Sources) {
        $base = [IO.Path]::GetFileNameWithoutExtension($src)
        $obj = Join-Path $objDir ("$Name-$base.o")
        Invoke-Clang -CommandArgs ($common + $incArgs + $Defines + @("-c", $src, "-o", $obj))
        $objs += $obj
    }
    $elf = Join-Path $outDir "$Name.elf"
    Invoke-Lld -CommandArgs (@("-static", "-nostdlib", "-T", $userLink, "-o", $elf, $crt0Obj, $libcObj) + $objs)
    Write-Host ("[userland]   {0} ({1} bytes)" -f $elf, (Get-Item $elf).Length) -ForegroundColor DarkGray
}

if (Wanted "hello") {
    Build-UserElf -Name "hello" -Sources @((Join-Path $root "userland/hello.c"))
}

if (Wanted "zlib") {
    $zlibCore = @(
        "adler32.c", "compress.c", "crc32.c", "deflate.c",
        "infback.c", "inffast.c", "inflate.c", "inftrees.c",
        "trees.c", "uncompr.c", "zutil.c"
    ) | ForEach-Object { Join-Path $zlibSrc $_ }

    Build-UserElf -Name "zlib-test" `
        -Sources (@((Join-Path $root "ports/zlib/src/main.c")) + $zlibCore) `
        -ExtraInclude @($zlibInclude, $zlibSrc) `
        -Defines @("-DSTDC=1", "-DHAVE_STDARG_H=1", "-DZ_U4=unsigned int")
}

if (Wanted "fastfetch") {
    Build-UserElf -Name "fastfetch" -Sources @((Join-Path $root "ports/fastfetch/src/main.c"))
}
if (Wanted "openssl") {
    Build-UserElf -Name "openssl-info" -Sources @((Join-Path $root "ports/openssl/src/main.c"))
}
if (Wanted "curl") {
    Build-UserElf -Name "curl-info" -Sources @((Join-Path $root "ports/curl/src/main.c"))
}
if (Wanted "git") {
    Build-UserElf -Name "git-lite" -Sources @((Join-Path $root "ports/git/src/main.c"))
}

$manifest = @"
ObsidianOS userland/ports build manifest
zlib: upstream 1.3.1 core (deflate/inflate) -> zlib-test.elf
fastfetch: native M3 frontend -> fastfetch.elf
openssl: bootstrap info frontend -> openssl-info.elf
curl: bootstrap info frontend -> curl-info.elf
git: git-lite bootstrap frontend -> git-lite.elf
"@
$manifest | Set-Content -Path (Join-Path $outDir "manifest.txt") -Encoding ASCII

Write-Host "[userland] All userland binaries built in $outDir" -ForegroundColor Green
exit 0
