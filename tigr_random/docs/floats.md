# Floats

Import `rand.floats` next to `rand`. It is not part of `rand` or `tigr_random`, so programs that only need integers contain no float code.

| Function | Result |
|---|---|
| `random_f64(r)`, `random_f32(r)` | rand `random::<f64>()`, `random::<f32>()`, in [0, 1) |
| `go_float64(r)`, `go_float32(r)` | Go `Float64`, `Float32`, in [0, 1) |
| `random_bool(r, p)` | rand `random_bool(p)` |
| `random_ratio(r, n, d)` | true with probability n / d |
| `bernoulli_threshold(p)` | the integer threshold for `random_bool_threshold` |
| `go_norm_float64(r)` | Go `NormFloat64`, standard normal |
| `go_exp_float64(r)` | Go `ExpFloat64`, rate 1 |

`random_bool`, `random_ratio` and `bernoulli_threshold` raise `ValueError` for a probability outside [0, 1].

```tigr
from rand import std_rng, go_pcg
from rand.floats import random_f64, random_bool, random_ratio, go_norm_float64, go_exp_float64

def main() -> None:
    r = std_rng(3)
    x: float = random_f64(r)
    print(x >= 0.0 and x < 1.0)        # True
    print(random_bool(r, 1.0))         # True
    print(random_ratio(r, 0, 3))       # False
    g = go_pcg(1, 2)
    print(go_norm_float64(g))
    print(go_exp_float64(g))

main()
```

The module also exports the helpers it uses to match Go: `go_log`, `go_exp` and `f32_round`.

## Older compilers on Linux

The source records that the Linux build of Tigr 0.2.4 cannot compile any float operation. With compiler 0.2.7 the float tests build and pass on Linux x64. On 0.2.4, use the integer forms in [Ranges and shuffles](ranges-and-shuffles.md).
