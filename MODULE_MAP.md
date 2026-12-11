# Module map

## Capabilities

Distribution `tigr-random` exposes `import rand` (package), `import rand.floats`, `import rand_os_windows` and `import rand_os_linux`. See [README.md](README.md#capabilities) for the task table.

| Capability | Public API | Source | Targets |
| --- | --- | --- | --- |
| 64-bit arithmetic on 32-bit limbs, unsigned text | `u64_text`, `u64_parse`, `u64_add`, `u64_sub`, `u64_mul`, `u64_lt`, `pack64`, `hi32`, `lo32`, `mulhi32`, `mullo32`, rotates and shifts of halves | `rand/_u64.tg` | windows-x64, linux-x64 |
| Generators (Rust rand_pcg, rand_xoshiro, rand_chacha, Go PCG and ChaCha8) | `Rng`, `splitmix64`, `pcg32`, `pcg64`, `pcg64mcg`, `pcg64cm`, `xoshiro256pp`, `xoshiro256ss`, `xoshiro128pp`, `small_rng`, `chacha8`, `chacha12`, `chacha20`, `std_rng`, `go_pcg`, `go_chacha8`, `*_from_seed`, `pcg*_new`, `pcg_advance`, `xoshiro256_jump`, `chacha_set_stream`, `chacha_set_word_pos`, `chacha_word_pos`, `seed_bytes_from_u64` | `rand/_rng.tg` | windows-x64, linux-x64 |
| Ranges, Uniform, shuffles, Go helpers | `random_range32`, `random_range_u32`, `random_range_i32`, `random_range64`, `random_range_u64`, `random_range_i64`, `random_range_usize`, `random_index`, `Uniform32`, `uniform32`, `Uniform64`, `uniform64`, `shuffle_ints`, `shuffle_strs`, `partial_shuffle_ints`, `shuffle_swaps`, `go_uint64n`, `go_intn`, `go_shuffle_ints`, `go_shuffle_swaps`, `go_perm`, `random_bool_threshold`, mantissa draws, `u64_mod`, `u64_neg`, `wmul64` | `rand/_dist.tg` | windows-x64, linux-x64 |
| Float results and ziggurat | `random_f64`, `random_f32`, `go_float64`, `go_float32`, `go_norm_float64`, `go_exp_float64`, `bernoulli_threshold`, `random_bool`, `random_ratio`, `go_log`, `go_exp`, `f32_round` | `rand/floats.tg`, `rand/_zig.tg` | windows-x64 only (Linux 0.2.4 has no floats) |
| OS randomness on Windows | `os_random_bytes`, `os_u32`, `os_u64`, `os_below`, `os_range`, `os_shuffle_ints`, `os_rng` | `rand_os_windows.tg` | windows-x64 |
| OS randomness on Linux | same names | `rand_os_linux.tg` | linux-x64 |

## Source ownership

| File | Owns |
| --- | --- |
| `rand/__init__.tg` | re-exports `_u64`, `_rng`, `_dist` (not `floats`) |
| `rand/_u64.tg` | 32-bit limb arithmetic, unsigned decimal text |
| `rand/_rng.tg` | the `Rng` class, every generator step, seeding, jumps, advance |
| `rand/_dist.tg` | ranges, Uniform, shuffles, Go `uint64n`, wide multiply |
| `rand/floats.tg`, `rand/_zig.tg` | float conversions, Go ziggurat and tables |
| `rand_os_windows.tg` | `bcrypt.dll` `BCryptGenRandom` |
| `rand_os_linux.tg` | libc `getrandom`, `calloc`, `free`, `__errno_location` |
| `tests/` | `test_golden.tg`, `test_floats.tg`, `test_os_windows.tg`, `test_os_linux.tg`, fixtures `golden_rust.txt`, `golden_go.txt`, generators in `golden_src/`, `bench_work.tg`, `bench.ps1`, `bench.sh`, `run_tests.ps1` |

## Dependencies

- No module dependencies. Import edges: `rand._rng` -> `rand._u64`; `rand._dist` -> `rand._u64`, `rand._rng`; `rand.floats` -> `rand._dist`, `rand._zig`; `rand_os_*` -> `rand._u64`, `rand._rng`, `rand._dist`.
- Never import `rand_os_windows` and `rand_os_linux` in the same program.
