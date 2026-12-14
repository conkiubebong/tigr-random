# Generators

Every generator is one class, `Rng`, built by a constructor function. None of the seeded generators should be used for keys or tokens: a seed, or a clock-derived seed, can be guessed. Use [OS randomness](os-random.md) for those.

## Constructors from an integer seed

| Function | Same as |
|---|---|
| `std_rng(seed)` | Rust `StdRng::seed_from_u64` (ChaCha12) |
| `small_rng(seed)` | Rust `SmallRng::seed_from_u64` on 64-bit (Xoshiro256++) |
| `chacha8(seed)`, `chacha12(seed)`, `chacha20(seed)` | rand_chacha `ChaCha{8,12,20}Rng::seed_from_u64` |
| `pcg32(seed)` | rand_pcg `Lcg64Xsh32::seed_from_u64` |
| `pcg64(seed)` | rand_pcg `Lcg128Xsl64::seed_from_u64` |
| `pcg64mcg(seed)` | rand_pcg `Mcg128Xsl64::seed_from_u64` |
| `pcg64cm(seed)` | rand_pcg `Lcg128CmDxsm64::seed_from_u64` |
| `xoshiro256pp(seed)`, `xoshiro256ss(seed)`, `xoshiro128pp(seed)` | rand_xoshiro `Xoshiro256PlusPlus`, `Xoshiro256StarStar`, `Xoshiro128PlusPlus` |
| `splitmix64(seed)` | rand_xoshiro `SplitMix64` |

Go `math/rand/v2`:

| Function | Same as |
|---|---|
| `go_pcg(seed1, seed2)` | `rand.NewPCG(seed1, seed2)` |
| `go_chacha8(seed)` | `rand.NewChaCha8(seed)`; `seed` is a list of 32 bytes |

## Constructors from bytes or state

Byte lists are `list[int]` with values 0 to 255.

- `std_rng_from_seed`, `small_rng_from_seed`, `chacha8_from_seed`, `chacha12_from_seed`, `chacha20_from_seed`, `xoshiro256pp_from_seed`, `xoshiro256ss_from_seed`, `pcg64_from_seed`, `pcg64cm_from_seed`: 32 bytes.
- `xoshiro128pp_from_seed`, `pcg32_from_seed`, `pcg64mcg_from_seed`: 16 bytes.
- `chacha_from_seed(seed, rounds)`: 32 bytes, with the number of rounds.
- `pcg32_new(state, stream)`, `pcg64_new(state_hi, state_lo, stream_hi, stream_lo)`, `pcg64cm_new(...)` (same arguments), `pcg64mcg_new(state_hi, state_lo)`: rand_pcg `new`. A 128-bit value is given as two 64-bit halves.
- `seed_bytes_from_u64(seed, count)` is the byte expansion of rand_core `seed_from_u64`; `splitmix_seed_bytes(seed, count)` is the one rand_xoshiro uses.

## Output

| Method | Result |
|---|---|
| `next_u32()` | 0 to 4294967295 |
| `next_u64()` | 64 bits as a signed `int`, see [64-bit values](u64.md) |
| `gen64()` | advances and leaves the halves in `r.oh` and `r.ol` |
| `fill_bytes(count)` | `list[int]` of `count` bytes |
| `clone()` | an independent copy at the same position |

```tigr
from rand import std_rng, go_pcg, u64_text

def main() -> None:
    r = std_rng(42)
    copy = r.clone()
    print(r.next_u32())                        # 572990626
    print(copy.next_u32())                     # 572990626
    print(u64_text(go_pcg(1, 2).next_u64()))   # 14192431797130687760
    print(r.fill_bytes(4))

main()
```

## Streams, positions and jumps

These change the generator in place and apply only to the families named. Calling one on another family is not checked.

- ChaCha: `chacha_set_stream(r, stream)`, `chacha_set_word_pos(r, pos)`, `chacha_word_pos(r)`. Positions count 32-bit words and must be below 2**62.
- PCG (`pcg32`, `pcg64`, `pcg64cm`, `pcg64mcg`): `pcg_advance(r, delta_hi, delta_lo)`.
- Xoshiro256++ and Xoshiro256**: `xoshiro256_jump(r, False)` is `jump()`, `xoshiro256_jump(r, True)` is `long_jump()`.

```tigr
from rand import chacha20, chacha_set_word_pos, chacha_word_pos, pcg32_new, pcg_advance

def main() -> None:
    c = chacha20(7)
    chacha_set_word_pos(c, 1000)
    print(chacha_word_pos(c))      # 1000
    a = pcg32_new(42, 54)
    b = pcg32_new(42, 54)
    for i in range(1000):
        a.next_u32()
    pcg_advance(b, 0, 1000)
    print(a.next_u32() == b.next_u32())    # True

main()
```

The `K_*` constants (`K_SPLITMIX`, `K_PCG32`, ..., `K_GO_CHACHA8`) are the values of `r.kind`.
