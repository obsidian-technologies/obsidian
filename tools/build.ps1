param(
    [string]$Configuration = "release"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Require-Cmd($name) {
    if (-not (Get-Command $name -ErrorAction SilentlyContinue)) {
        throw "Required tool '$name' not found on PATH. See docs/build-windows.md."
    }
}

Require-Cmd "nasm"
Require-Cmd "clang"
Require-Cmd "ld.lld"
Require-Cmd "cargo"
Require-Cmd "rustup"

$buildDir = Join-Path $root "build"
$kernelBuild = Join-Path $buildDir "kernel"
New-Item -ItemType Directory -Force -Path $buildDir | Out-Null
New-Item -ItemType Directory -Force -Path $kernelBuild | Out-Null

# 0) Build userland runtime + ports (their ELFs are embedded into the kernel image).
& (Join-Path $root "tools/build-userland.ps1")
if ($LASTEXITCODE -ne 0) { throw "userland/ports build failed" }

Write-Host "[obsidian] Ensuring Rust nightly + rust-src..." -ForegroundColor Cyan
& rustup toolchain install nightly --profile minimal | Out-Host
& rustup component add rust-src --toolchain nightly | Out-Host

# 1) Assemble boot stub
$asmFiles = @(
    @{ Src = (Join-Path $root "boot/arch/x86_64/boot.asm"); Obj = (Join-Path $buildDir "boot.o") },
    @{ Src = (Join-Path $root "kernel/src/arch/x86_64/switch.asm"); Obj = (Join-Path $buildDir "switch.o") }
)
$asmObjs = @()
foreach ($a in $asmFiles) {
    Write-Host "[obsidian] Assembling: $([IO.Path]::GetFileName($a.Src))..." -ForegroundColor Cyan
    & nasm -f elf64 $a.Src -o $a.Obj
    if ($LASTEXITCODE -ne 0) { throw "nasm failed for $($a.Src)" }
    $asmObjs += $a.Obj
}

# 2) Compile C freestanding support files
$cFiles = @(
    (Join-Path $root "kernel/src/arch/x86_64/mem.c"),
    (Join-Path $root "kernel/src/arch/x86_64/c_support.c")
)
$cObjs = @()
foreach ($c in $cFiles) {
    $base = [System.IO.Path]::GetFileNameWithoutExtension($c)
    $obj = Join-Path $buildDir ($base + ".o")
    Write-Host "[obsidian] Compiling C: $([IO.Path]::GetFileName($c))" -ForegroundColor Cyan
    & clang --target=x86_64-unknown-none -ffreestanding -fno-builtin -fno-stack-protector -fno-pic -mno-red-zone -mno-mmx -mno-sse -mno-sse2 -O2 -Wall -Wextra -c $c -o $obj
    if ($LASTEXITCODE -ne 0) { throw "clang failed for $c" }
    $cObjs += $obj
}

# 3) Build Rust kernel staticlib
Write-Host "[obsidian] Building Rust kernel ($Configuration)..." -ForegroundColor Cyan
$kernelDir = Join-Path $root "kernel"
Push-Location $kernelDir
try {
    $cargoArgs = @(
        "+nightly", "build",
        "--manifest-path", (Join-Path $kernelDir "Cargo.toml"),
        "--target", (Join-Path $kernelDir "x86_64-obsidian.json"),
        "-Zjson-target-spec",
        "-Zbuild-std=core,compiler_builtins,alloc",
        "-Zbuild-std-features=compiler-builtins-mem"
    )
    if ($Configuration -eq "release") { $cargoArgs += "--release" }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
    Pop-Location
}

$profileDir = if ($Configuration -eq "release") { "release" } else { "debug" }
$rustLib = Join-Path $kernelDir "target/x86_64-obsidian/$profileDir/libobsidian_kernel.a"
if (-not (Test-Path $rustLib)) {
    throw "Rust staticlib not found at $rustLib"
}

# 4) Link kernel ELF
$kernelElf = Join-Path $kernelBuild "obsidian-kernel.elf"
$linker = Join-Path $root "boot/linker.ld"
Write-Host "[obsidian] Linking kernel ELF..." -ForegroundColor Cyan

$linkArgs = @(
    "-n",
    "-nostdlib",
    "-static",
    "-T", $linker,
    "-o", $kernelElf
) + $asmObjs + $cObjs + @($rustLib)

& ld.lld @linkArgs
if ($LASTEXITCODE -ne 0) { throw "ld.lld link failed" }

# Copy to build root for convenience
Copy-Item -Force $kernelElf (Join-Path $buildDir "obsidian-kernel.elf")

Write-Host "[obsidian] Kernel built: $kernelElf" -ForegroundColor Green
