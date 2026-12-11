# Times tests/bench_work.tg per generator and algorithm on Windows (release build).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File tests\bench.ps1 [-Daomai path] [-Linux]
# With -Linux the program is cross-built for linux-x64 and run in WSL Debian (bash `date` timing).
param([string]$Daomai = 'e:\github\Tigr\work\release\v0.2.4\payload\daomai.exe', [switch]$Linux)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
New-Item -ItemType Directory -Force out | Out-Null
$jobs = @(
  @('splitmix', 4000000), @('pcg32', 4000000), @('pcg64', 2000000), @('pcg64mcg', 2000000), @('pcg64cm', 2000000),
  @('xoshiro256pp', 4000000), @('xoshiro256ss', 4000000), @('xoshiro128pp', 4000000),
  @('chacha8', 2000000), @('chacha12', 2000000), @('chacha20', 1000000), @('gopcg', 2000000), @('gochacha8', 2000000),
  @('range32', 2000000), @('range64', 1000000), @('gointn', 1000000), @('shuffle', 1000000), @('bytes', 8000000))
if ($Linux) {
  & $Daomai build --release --target linux-x64 --path . tests/bench_work.tg -o out/bench_work.elf | Out-Null
  $wslRoot = '/mnt/' + $root.Substring(0,1).ToLower() + $root.Substring(2).Replace('\','/')
} else {
  & $Daomai build --release --path . tests/bench_work.tg -o out/bench_work.exe | Out-Null
}
if ($Linux) {
  wsl -d Debian -- bash $wslRoot/tests/bench.sh
  return
}
foreach ($j in $jobs) {
  $name = $j[0]; $n = $j[1]
  $sw = [Diagnostics.Stopwatch]::StartNew(); & .\out\bench_work.exe $name $n | Out-Null; $sw.Stop(); $ms = [int]$sw.ElapsedMilliseconds
  $unit = if ($name -in 'pcg32','xoshiro128pp') { 4 } elseif ($name -eq 'bytes') { 1 } else { 8 }
  $mvals = [math]::Round($n / 1e6 / ($ms / 1000.0), 2)
  $mbs = [math]::Round($n * $unit / 1e6 / ($ms / 1000.0), 1)
  '{0,-14} {1,9} values {2,6} ms {3,8} Mvalues/s {4,8} MB/s' -f $name, $n, $ms, $mvals, $mbs
}
