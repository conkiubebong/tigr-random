# OS randomness

Use this for keys, salts and tokens.

| Target | Import | Source |
|---|---|---|
| Windows x64 | `rand.rand_os_windows` | `BCryptGenRandom` |
| Linux x64 | `rand.rand_os_linux` | `getrandom(2)` through libc |

Never import both in one program: a Windows executable that declares a `libc.so.6` function does not load, and a Linux build that declares a Windows DLL function traps at start.

Both modules have the same functions:

| Function | Result |
|---|---|
| `os_random_bytes(count)` | `list[int]` of `count` secure bytes; empty when `count <= 0` |
| `os_u32()` | 0 to 4294967295 |
| `os_u64()` | 64 bits as a signed `int` |
| `os_below(n)` | uniform in 0..n-1 for n above 0, otherwise `ValueError` |
| `os_range(low, high)` | uniform in `low..=high`; `ValueError` when `low > high` |
| `os_shuffle_ints(a)` | shuffle in place |
| `os_rng()` | a ChaCha12 `Rng` seeded from 32 OS bytes |

A failure of the system call raises `OSError`.

## Windows

```tigr
from rand.rand_os_windows import os_random_bytes, os_range, os_rng

def main() -> None:
    key: list[int] = os_random_bytes(32)
    print(len(key))                    # 32
    print(os_range(1, 6))
    r = os_rng()
    print(r.next_u32())

main()
```

## Linux

Build with `daomai build --target linux-x64`.

```tigr
from rand.rand_os_linux import os_random_bytes, os_range, os_rng

def main() -> None:
    key: list[int] = os_random_bytes(32)
    print(len(key))                    # 32
    print(os_range(1, 6))
    r = os_rng()
    print(r.next_u32())

main()
```

`getrandom` can block until the kernel entropy pool is initialised.
