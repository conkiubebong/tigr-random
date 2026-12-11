#!/bin/bash
# Times out/bench_work.elf (built with --target linux-x64) per generator. Run from the repository root in WSL.
cd "$(dirname "$0")/.." || exit 1
run() {
  name=$1; n=$2; unit=$3
  s=$(date +%s%N); ./out/bench_work.elf "$name" "$n" > /dev/null; e=$(date +%s%N)
  ms=$(( (e - s) / 1000000 ))
  awk -v name="$name" -v n="$n" -v ms="$ms" -v unit="$unit" 'BEGIN { printf "%-14s %9d values %6d ms %8.2f Mvalues/s %8.1f MB/s\n", name, n, ms, n/1e6/(ms/1000.0), n*unit/1e6/(ms/1000.0) }'
}
run splitmix 4000000 8; run pcg32 4000000 4; run pcg64 2000000 8; run pcg64mcg 2000000 8; run pcg64cm 2000000 8
run xoshiro256pp 4000000 8; run xoshiro256ss 4000000 8; run xoshiro128pp 4000000 4
run chacha8 2000000 8; run chacha12 2000000 8; run chacha20 1000000 8; run gopcg 2000000 8; run gochacha8 2000000 8
run range32 2000000 8; run range64 1000000 8; run gointn 1000000 8; run shuffle 1000000 8; run bytes 8000000 1