# tigr-random

Cryptographically secure OS random bytes and seeded pseudo-random generators (PCG, xoshiro, ChaCha) with output identical to Rust `rand` and Go `math/rand/v2`. Supports Windows (BCryptGenRandom) and Linux (/dev/urandom).

## Install

```
daomai install tigr-random
```

## Quick start

```tigr
from rand_os_windows import os_random_bytes, os_rng  # or rand_os_linux

# 32 secure random bytes
key = os_random_bytes(32)

# seeded RNG (ChaCha12, same as Rust's StdRng)
r = os_rng()
print(r.next_u32())

# integer in range [1, 100]
from rand._dist import random_range_i64
n = random_range_i64(r, 1, 101)
```

## API

### `os_random_bytes(count: int) -> list[int]`
Return `count` cryptographically secure random bytes from the OS. Raises `OSError` on failure.

### `os_rng() -> Rng`
Return a `Rng` (ChaCha12) seeded from 32 OS bytes.

### `Rng`
A seeded pseudo-random generator. Construct with one of the functions below.

### `Rng.next_u32() -> int`
Next 32-bit output (0–4294967295).

### `Rng.next_u64() -> int`
Next 64-bit output as a signed int with the same bits.

### `Rng.fill_bytes(count: int) -> list[int]`
Return `count` random bytes from the generator.

### `Rng.clone() -> Rng`
An independent copy at the same position.

### `std_rng(seed: int) -> Rng`
Rust `StdRng::seed_from_u64` (ChaCha12).

### `small_rng(seed: int) -> Rng`
Rust `SmallRng::seed_from_u64` on 64-bit (Xoshiro256++).

### `pcg32(seed: int) -> Rng`
Rust `rand_pcg` `Lcg64Xsh32::seed_from_u64`.

### `pcg64(seed: int) -> Rng`
Rust `rand_pcg` `Lcg128Xsl64::seed_from_u64`.

### `xoshiro256pp(seed: int) -> Rng`
Rust `rand_xoshiro` `Xoshiro256PlusPlus::seed_from_u64`.

### `chacha8(seed: int) -> Rng` / `chacha12(seed: int) -> Rng` / `chacha20(seed: int) -> Rng`
Rust `rand_chacha` generators.

### `go_pcg(seed1: int, seed2: int) -> Rng`
Go `rand.NewPCG(seed1, seed2)`.

### `go_chacha8(seed: list[int]) -> Rng`
Go `rand.NewChaCha8(seed)` with a 32-byte seed.

### `random_range_i64(r: Rng, low: int, high: int) -> int`
Rust `random_range(low..high)` for i64 (exclusive end).

### `random_range_u64(r: Rng, low: int, high: int) -> int`
Rust `random_range(low..high)` for u64 (exclusive end, unsigned order).

### `shuffle_ints(r: Rng, a: list[int]) -> None`
Rust `SliceRandom::shuffle` on a list of ints (in place).

### `shuffle_strs(r: Rng, a: list[str]) -> None`
Rust `shuffle` on a list of strings (in place).

### `go_intn(r: Rng, n: int) -> int`
Go `Rand.IntN(n)`.

### `go_perm(r: Rng, n: int) -> list[int]`
Go `Rand.Perm(n)`.

## Platform support

| Platform | Status |
|----------|--------|
| Windows x64 | ✅ |
| Linux x64 | ✅ |
| Android ARM64 | ❌ |

## License
MIT or Apache-2.0 — see LICENSE files.
