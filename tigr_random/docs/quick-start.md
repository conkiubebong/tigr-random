# Quick start

```
daomai install tigr_random
```

## Choose an import

- `rand` has the generators, ranges and shuffles.
- `tigr_random` gives the same names as `rand`. It is declared as an import from the release after v0.1.0.
- `rand.floats` adds float results.
- `rand.rand_os_windows` or `rand.rand_os_linux` reads the operating system. Import only the one for your target.

## First draws

```tigr
from rand import std_rng, random_range_i64, shuffle_ints

def main() -> None:
    r = std_rng(42)                        # same seed, same sequence
    print(r.next_u32())                    # 572990626
    print(random_range_i64(r, 1, 7))       # a die: 1..6
    a: list[int] = [1, 2, 3, 4, 5]
    shuffle_ints(r, a)                     # in place
    print(a)

main()
```

A generator is an `Rng` object. Every draw advances it, so pass the same object around instead of creating a new one with the same seed.

Next: [Generators](generators.md), [Ranges and shuffles](ranges-and-shuffles.md). For secrets see [OS randomness](os-random.md).
