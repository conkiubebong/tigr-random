# Runs every test of tigr_random from a clean checkout.
#   powershell -NoProfile -ExecutionPolicy Bypass -File tests\run_tests.ps1 [-Daomai path] [-Linux]
# Windows: integer golden vectors, float golden vectors, OS random smoke test.
# -Linux: cross-builds for linux-x64 and runs the integer golden vectors and the OS test in WSL Debian
# (the Linux build of Tigr 0.2.4 has no float support, so the float test is Windows only).
param([string]$Daomai = 'e:\github\Tigr\work\release\v0.2.4\payload\daomai.exe', [switch]$Linux, [string]$Distro = 'Debian')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
New-Item -ItemType Directory -Force out | Out-Null
$failed = 0
function Build([string]$source, [string]$output, [string[]]$extra = @()) {
  & $Daomai build --release @extra --path . $source -o $output
  if ($LASTEXITCODE -ne 0) { throw "build failed: $source" }
}
if ($Linux) {
  $wslRoot = '/mnt/' + $root.Substring(0,1).ToLower() + $root.Substring(2).Replace('\','/')
  Build 'tests/test_golden.tg' 'out/test_golden.elf' @('--target','linux-x64')
  Build 'tests/test_os_linux.tg' 'out/test_os_linux.elf' @('--target','linux-x64')
  foreach ($t in 'test_golden','test_os_linux') {
    "== linux-x64 $t"
    wsl -d $Distro -- bash -c "cd $wslRoot && ./out/$t.elf"
    if ($LASTEXITCODE -ne 0) { $failed++ }
  }
} else {
  Build 'tests/test_golden.tg' 'out/test_golden.exe'
  Build 'tests/test_floats.tg' 'out/test_floats.exe'
  Build 'tests/test_os_windows.tg' 'out/test_os_windows.exe'
  foreach ($t in 'test_golden','test_floats','test_os_windows') {
    "== windows-x64 $t"
    & ".\out\$t.exe"
    if ($LASTEXITCODE -ne 0) { $failed++ }
  }
}
if ($failed -gt 0) { "FAILED: $failed test program(s)"; exit 1 }
'all tests passed'
