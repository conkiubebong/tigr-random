# tigr-random

Random numbers for Tigr: secure bytes from the operating system, and seeded PCG, xoshiro and ChaCha generators that produce the same output as Rust `rand` and Go `math/rand/v2`, with unbiased ranges and shuffles. Tested on Windows x64 and Linux x64.

## Install

```
daomai install tigr-random
```

## Quick start

```tigr
from rand import std_rng, random_range_i64

def main() -> None:
    r = std_rng(42)                        # Rust StdRng::seed_from_u64(42)
    print(random_range_i64(r, 1, 101))     # 1..100, the end is excluded

main()
```

Seeded generators are for simulation, tests and shuffles. For keys, salts and tokens use [the operating system source](tigr_random/docs/os-random.md).

## Imports

| Import | Gives | Page |
|---|---|---|
| `rand` | generators, ranges, shuffles, 64-bit helpers | [Generators](tigr_random/docs/generators.md), [Ranges and shuffles](tigr_random/docs/ranges-and-shuffles.md) |
| `tigr_random` | the same names as `rand`; declared as an import from the next release | [Quick start](tigr_random/docs/quick-start.md) |
| `rand.floats` | float draws, Bernoulli, Go normal and exponential | [Floats](tigr_random/docs/floats.md) |
| `rand.rand_os_windows`, `rand.rand_os_linux` | secure OS randomness, one per platform | [OS randomness](tigr_random/docs/os-random.md) |

Full index: [tigr_random/docs/README.md](tigr_random/docs/README.md). Licence: MIT or Apache-2.0.
