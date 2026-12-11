# tigr-random

Random numbers for Tigr: the operating system's secure generator, and fast seeded generators whose output is bit-for-bit the output of the Rust crates `rand`, `rand_pcg`, `rand_xoshiro`, `rand_chacha` and of Go's `math/rand/v2`, with ranges and shuffles that have no modulo bias.

## Capabilities

Install with `daomai install tigr-random`. Imports: `rand` (a package, pure Tigr), `rand_os_windows` or `rand_os_linux` (OS randomness, pick the one for the target), `rand.floats` (float results, Windows). No dependencies. Verified targets: windows-x64, linux-x64 (see Test).

| Need | API | Original |
| --- | --- | --- |
| Secure random bytes, keys, tokens | `os_random_bytes(n)`, `os_u32()`, `os_u64()`, `os_below(n)`, `os_range(lo, hi)`, `os_shuffle_ints(list)`, `os_rng()` in `rand_os_windows` (BCryptGenRandom) or `rand_os_linux` (getrandom) | `getrandom`, Go `crypto/rand`, Rust `OsRng` |
| Seeded generators (Rust) | `splitmix64`, `pcg32`, `pcg64`, `pcg64mcg`, `pcg64cm`, `xoshiro256pp`, `xoshiro256ss`, `xoshiro128pp`, `small_rng`, `chacha8`, `chacha12`, `chacha20`, `std_rng` (all take a u64 seed), `*_from_seed(bytes)`, `pcg32_new`, `pcg64_new`, `pcg64cm_new`, `pcg64mcg_new`, `pcg_advance`, `xoshiro256_jump`, `chacha_set_stream`, `chacha_set_word_pos`, `chacha_word_pos` | rand_pcg, rand_xoshiro, rand_chacha, rand `SmallRng`/`StdRng`, rand_core `seed_from_u64` |
| Seeded generators (Go) | `go_pcg(seed1, seed2)`, `go_chacha8(seed32)` | `rand.NewPCG`, `rand.NewChaCha8` |
| Draw words and bytes | `Rng.next_u32()`, `Rng.next_u64()`, `Rng.fill_bytes(n)`, `Rng.gen64()` | `Rng::next_u32`, `fill_bytes`, Go `Uint64`, `ChaCha8.Read` |
| Typed draws | `random_u8`, `random_u16`, `random_i32`, `random_i64`, `random_bool_bit`, `go_int64`, `go_int32` | rand `random::<T>()`, Go `Int64`, `Int32` |
| Ranges, no modulo bias | `random_range32(r, lo, hi, bits, signed)`, `random_range_u32`, `random_range_i32`, `random_range64`, `random_range_u64`, `random_range_i64`, `random_range_usize`, `random_index`, `go_uint64n`, `go_intn` | rand `random_range` (Canon), Go `Uint64N`/`IntN` (Lemire) |
| Exact rejection sampling | `uniform32(...).sample(r)`, `uniform64(...).sample(r)` | rand `Uniform` |
| Shuffle, choose, sample | `shuffle_ints`, `shuffle_strs`, `partial_shuffle_ints`, `shuffle_swaps`, `go_shuffle_ints`, `go_shuffle_swaps`, `go_perm` | rand `SliceRandom`, Go `Shuffle`, `Perm` |
| Coin flips | `random_bool_threshold(r, p_int)`; with floats `random_bool(r, p)`, `random_ratio(r, n, d)` | rand `random_bool`, `random_ratio` |
| Floats | `random_f64_mantissa`, `random_f32_mantissa`, `go_float64_mantissa`, `go_float32_mantissa` (integers, work everywhere); `rand.floats`: `random_f64`, `random_f32`, `go_float64`, `go_float32`, `go_norm_float64`, `go_exp_float64`, `bernoulli_threshold` | rand `Standard`, Go `Float64`, `NormFloat64`, `ExpFloat64` |
| 64-bit helpers | `u64_text`, `u64_parse`, `u64_add`, `u64_sub`, `u64_mul`, `u64_lt`, `u64_mod`, `pack64`, `wmul64` | |

```tigr
from rand import *

r: Rng = std_rng(42)                       # rand StdRng (ChaCha12) seeded with 42
print(r.next_u32())                        # 572990626
print(u64_text(r.next_u64()))              # 4588413194934712163
print(random_range_u32(r, 1, 7))           # 4, like r.random_range(1..7)
deck: list[int] = [1, 2, 3, 4, 5, 6, 7, 8]
shuffle_ints(r, deck)                      # [5, 7, 4, 2, 1, 6, 3, 8]
g: Rng = go_pcg(1, 2)                      # Go rand.NewPCG(1, 2)
print(u64_text(g.next_u64()), go_intn(g, 10))   # 14192431797130687760 6
```

Secure bytes (needs a native build: `daomai build app.tg -o app.exe`; `daomai run` cannot call C. On Linux import `rand_os_linux` and build with `--target linux-x64`):

```tigr
from rand_os_windows import os_random_bytes, os_below

key: list[int] = os_random_bytes(32)
roll: int = os_below(6) + 1
```

64-bit values are `int` values with the same 64 bits as the original `u64`/`i64`. A `u64` above 2**63 - 1 shows as a negative int; `u64_text(x)` prints it unsigned and `u64_parse(text)` reads one. Unsigned 32-bit values are plain non-negative ints.

## Design

- **No wrapping integers, so limbs.** In Tigr 0.2.4 every integer overflow traps (`+`, `*`, even `<<`), and `u64` has no shifts or printing. Every generator here keeps its 64 or 128 bit state in 32-bit limbs inside plain ints and builds multiplication from 16x32 partial products (`rand._u64`). Output equals the original bit for bit; speed is lower than native (see Performance). If the compiler gains wrapping `u64` this file is the only place that has to change.
- **One class, no subclasses.** The Linux build cannot call overridden methods (`call_virtual`), so all generators are one `Rng` with a `kind` field and a dispatch in `next_u32` / `gen64`. Algorithms (ranges, shuffles) are plain functions over `Rng`, which also works with `os_rng()`.
- **Windows and Linux in separate files.** A Windows executable that declares a `libc.so.6` function does not load; a Linux ELF that declares `kernel32.dll` or `bcrypt.dll` traps at start. Import `rand_os_windows` or `rand_os_linux`, never both. The pure `rand` package has no externs and runs on both.
- **Floats in their own module.** The Linux build of 0.2.4 cannot compile floats, so `rand.floats` is separate and every float result also has an integer form: a float64 in [0, 1) is `m * 2**-53` with `m` from `random_f64_mantissa`.
- **Both range algorithms of rand.** `random_range*` is rand's single-sample method (Canon: one widening multiply, a second draw when the low part is in the biased zone, worst-case bias 1 in 2**96 per draw for 8 to 32 bit types and 1 in 2**64 for 64 bit types, per rand's documentation). `Uniform*` and Go's `go_uint64n` are Lemire's exact rejection. Both avoid the `x % n` bias of the naive approach; use the exact ones when you need zero bias, the Canon ones to match rand's `random_range` output.
- **Which Rust version.** rand 0.10.5 (the newest cargo resolves today). Its `random_range`, `shuffle` (the `IncreasingUniform` chooser, one draw feeds several indices) and `random_bool` differ from 0.8 and 0.9; `rand_pcg` 0.10 `Lcg64Xsh32::new` and `from_seed` differ from 0.5. Streams are compared with 0.10 only.
- **Go on 64-bit.** `IntN`, `Int64N`, `Int32N`, `Uint32N`, `UintN` all reduce to `uint64n` on a 64-bit machine (the 32-bit shortcut is dead code there), so they share `go_uint64n`. `Float64` takes the LOW 53 bits (Rust takes the high ones).
- **ChaCha is not the same stream in Rust and Go.** Rust `ChaCha8Rng` is the standard ChaCha with a 64-bit counter; Go `ChaCha8` is the interleaved four-block `chacha8rand` construction with key-only feed-forward and a reseed every 124 words. Both are implemented (`chacha8` vs `go_chacha8`).

## Test

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tests\run_tests.ps1           # Windows
powershell -NoProfile -ExecutionPolicy Bypass -File tests\run_tests.ps1 -Linux    # cross-build, run in WSL Debian
```

Windows (DaoMai 0.2.4): `test_golden` 46,994 checks, `test_floats` 20,240 checks, `test_os_windows` 16 checks, all pass. Linux x64 (cross-build, run in WSL Debian): `test_golden` the same 46,994 checks and `test_os_linux` 16 checks pass. The 20,000 normal and exponential values are verified by `test_floats` on Windows only (floats do not compile on Linux 0.2.4).

The golden fixtures are produced by the original code, checked in, and regenerated with:

```powershell
cd tests\golden_src\rust; cargo run --release > ..\..\golden_rust.txt     # rand 0.10.5, rand_pcg 0.10.3, rand_xoshiro 0.8.2, rand_chacha 0.10.0, rand_core 0.10.1
cd tests\golden_src\go;   go run . > ..\..\golden_go.txt                  # Go 1.27.4 math/rand/v2
```

`golden_rust.txt` (about 1,250 lines) covers every generator from five seeds, `from_seed`, `new`, zero seeds, mixed `u32`/`u64` draws, `fill_bytes` of 1 to 67 bytes, `advance`, `jump`, `long_jump`, ChaCha stream and word position; and, from five generators, `random::<T>()`, `random_range` and `Uniform` for 8, 16, 32 and 64 bit integers (including full and 2**63-sized ranges), `usize`, `shuffle`, `partial_shuffle`, `choose`, `random_bool`, `random_ratio`. `golden_go.txt` covers PCG (five seeds) and ChaCha8 (three seeds, 1000 words crossing about eight reseeds), `Read`, `Uint64`, `Uint32`, `Int*`, `IntN` family, `Float64`, `Float32`, `Perm`, `Shuffle`, `NormFloat64`, `ExpFloat64`.

Run by hand: `daomai run --strict --path . tests/test_golden.tg` from the repository root.

## Performance

Measured with `daomai build --release` (DaoMai 0.2.4), 64-bit values drawn in a loop, including process start (a few ms). `tests\bench.ps1` (add `-Linux` for WSL Debian):

| Generator or operation | Windows x64 Mvalues/s (MB/s) | Linux x64 (WSL) Mvalues/s (MB/s) |
| --- | --- | --- |
| xoshiro128pp (u32) | 19.2 (77) | 22.7 (91) |
| pcg32 (u32) | 16.2 (65) | 13.0 (52) |
| xoshiro256pp | 9.6 (77) | 7.1 (57) |
| xoshiro256ss | 5.9 (47) | 4.6 (36) |
| pcg64 / pcg64mcg / pcg64cm | 5.1 / 4.9 / 4.6 (40 / 39 / 37) | 4.2 / 3.8 / 3.4 (33 / 31 / 27) |
| chacha8 / chacha12 / chacha20 | 5.6 / 4.8 / 2.0 (45 / 38 / 16) | 4.6 / 3.0 / 2.1 (36 / 24 / 17) |
| go_pcg / go_chacha8 | 3.3 / 5.9 (26 / 47) | 3.5 / 4.3 (28 / 35) |
| splitmix64 | 2.7 (21) | 5.0 (40) |
| random_range32 / range64 / go_uint64n | 4.4 / 2.5 / 2.8 | 3.6 / 2.2 / 2.7 |
| shuffle_ints (1e6 elements) | 2.0 | 2.7 |
| fill_bytes (pcg64) | 23 MB/s | 23 MB/s |

For comparison the Rust originals run at hundreds of millions of values per second; limb arithmetic is the cost of Tigr having no wrapping 64-bit integers. Enough for simulations, tests, shuffles of ten thousands of elements and keys; not for bulk noise.

## Origin

Ported from, and tested against the output of: rand 0.10.5, rand_core 0.10.1, rand_chacha 0.10.0, rand_pcg 0.10.3, rand_xoshiro 0.8.2 (https://github.com/rust-random/rand, https://github.com/rust-random/rand_xoshiro; MIT OR Apache-2.0, copyright The Rand Project Developers; PCG by Melissa O'Neill), chacha20 0.10.2 (read for the layout, RustCrypto, MIT OR Apache-2.0), and Go 1.27.4 `math/rand/v2` and `internal/chacha8rand` (BSD-3-Clause, Copyright 2009 The Go Authors; `rand/_zig.tg` holds the ziggurat tables generated from `normal.go` and `exp.go`). The upstream licence texts are in `LICENSE-UPSTREAM`. This module is dual licensed MIT or Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`). The OS adapters are written from the Windows `BCryptGenRandom` and Linux `getrandom(2)` documentation.

## Not included

Rust `rand_distr` (normal, gamma, binomial, ...), `WeightedIndex`, `index::sample` and `sample_array`, uniform floats (`random_range(0.0..1.0)`), `u128` draws, 8/16-bit signed `random_range` beyond the `bits` parameter, Go `Zipf`, `ChaCha8` marshalling, ChaCha `XChaCha`. `rand_os_*` have no threaded reseeding RNG (Tigr has no threads): call `os_rng()` for a fresh seeded `Rng`.

## Breaking changes

None (first release).
