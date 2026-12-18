param(
  [Parameter(ValueFromRemainingArguments=$true)][string[]]$Args
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$sysroot = if ($env:OBSIDIAN_SYSROOT) { $env:OBSIDIAN_SYSROOT } else { Join-Path $root "sysroot" }
$clang = if ($env:OBSIDIAN_CLANG) { $env:OBSIDIAN_CLANG } else { "clang" }
$common = @(
  "--target=x86_64-unknown-none-elf",
  "-ffreestanding", "-fno-builtin", "-fno-stack-protector", "-fno-pic",
  "-mno-red-zone", "-nostdlib",
  "-isystem", (Join-Path $sysroot "usr/include"),
  "-L", (Join-Path $sysroot "usr/lib")
)
& $clang @common @Args
exit $LASTEXITCODE
