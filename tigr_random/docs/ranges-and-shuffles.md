# Ranges and shuffles

Rust and Go use different algorithms, so pick the family that matches the program you want to reproduce.

## Rust forms

In the names without `_incl` the upper bound is excluded. An empty range raises `ValueError`.

| Function | Range |
|---|---|
| `random_range_i64(r, low, high)` | i64, `low..high` |
| `random_range_u64(r, low, high)` | u64 in unsigned order, `low..high` |
| `random_range_i32`, `random_range_u32` | 32-bit, `low..high` |
| `random_range_usize(r, low, high)` | usize, `low..high`, values below 2**63 |
| `random_range_i64_incl`, `random_range_u64_incl` | `low..=high` |
| `random_range32(r, low, high, bits, signed)` | `low..=high` for 8, 16 or 32-bit types |
| `random_range64(r, low, high)` | `low..=high` over 64-bit patterns; the order of the bounds is not checked |
| `random_index(r, n)` | `0..n`, the index `slice.choose` takes |

`random_range*` follows rand's single-sample method, which the source notes has a bias below 2**-32 for 32-bit types. For repeated draws with exact rejection (rand `Uniform`), build a sampler once; both bounds are included:

- `uniform32(low, high, bits, signed)` returns a `Uniform32`.
- `uniform64(low, high)` returns a `Uniform64`.

Call `.sample(r)` on either.

Shuffles, all in place: `shuffle_ints(r, a)`, `shuffle_strs(r, a)`, and `partial_shuffle_ints(r, a, amount)`, after which the last `amount` entries are the sample. `shuffle_swaps(r, n, amount)` returns the partner indices so you can shuffle a list of another type.

```tigr
from rand import std_rng, random_range_i64_incl, uniform32, partial_shuffle_ints, shuffle_strs

def main() -> None:
    r = std_rng(1)
    print(random_range_i64_incl(r, -5, 5))
    die = uniform32(1, 6, 32, False)
    print(die.sample(r), die.sample(r))
    a: list[int] = [10, 20, 30, 40, 50]
    partial_shuffle_ints(r, a, 2)
    print(a[3], a[4])                      # two distinct picks
    names: list[str] = ["ann", "bo", "cy"]
    shuffle_strs(r, names)
    print(names)

main()
```

Other rand `random::<T>()` forms: `random_u8`, `random_u16`, `random_i32`, `random_i64`, `random_bool_bit`. `random_f64_mantissa` and `random_f32_mantissa` give the integer behind a float draw (multiply by 2**-53 or 2**-24, see [Floats](floats.md)). `random_bool_threshold(r, p_int)` is true when a fresh u64 is below `p_int`; `-1` means always true.

## Go forms

| Function | Go |
|---|---|
| `go_intn(r, n)` | `IntN`, and the same values as `Int64N`, `Int32N`, `Uint32N`; `n` above 0 |
| `go_uint64n(r, n)` | `Uint64N`; `n` is an unsigned 64-bit pattern, not 0 |
| `go_perm(r, n)` | `Perm` |
| `go_shuffle_ints(r, a)` | `Shuffle` on a list of ints |
| `go_shuffle_swaps(r, n)` | the `j` of each `swap(i, j)`, for i from n-1 down to 1 |
| `go_int64(r)`, `go_int32(r)` | `Int64`, `Int32` |
| `go_float64_mantissa(r)`, `go_float32_mantissa(r)` | the integer behind `Float64`, `Float32` |

```tigr
from rand import go_pcg, go_intn, go_perm

def main() -> None:
    r = go_pcg(1, 2)
    print(go_intn(r, 100))
    print(go_perm(r, 5))

main()
```
