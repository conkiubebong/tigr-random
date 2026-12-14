# Troubleshooting

## module `rand_os_windows` not found

The OS adapters live inside the `rand` package. Import `rand.rand_os_windows` or `rand.rand_os_linux`, see [OS randomness](os-random.md).

## module `tigr_random` not found

The installed release is older than this import. Use `from rand import ...`; the names are the same.

## The program does not load, or traps at start

Both OS adapters, or the one for the other platform, are imported. Keep only the adapter for the target.

## `next_u64` prints a negative number

That is the unsigned value shown as a signed `int`. Print it with `u64_text`, see [64-bit values](u64.md).

## The numbers differ from my Rust or Go program

- Check the generator: rand's `StdRng` is `std_rng`, `SmallRng` is `small_rng`.
- Use the range and shuffle functions of the same language, see [Ranges and shuffles](ranges-and-shuffles.md). `go_intn` and `random_range_i64` give different values from the same generator.
- Keep the order of draws: every call advances the generator.
- Compare against the crate and Go versions listed in the [index](README.md#compatibility).
