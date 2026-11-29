# collatz-weyl

A family of Collatz–Weyl–Murmur3 hybrid pseudorandom number generators in
Rust. The Weyl counters of the Collatz–Weyl construction feed a branchless
Collatz blend (`x -> 3x + 1` for odd lanes, `x -> x >> 1` for even), whose
output is finalized through a murmur3 avalanche. The family spans scalar,
64-bit AVX2, and 32-bit AVX2/SSE2 variants sharing one design.

> **DO NOT USE FOR CRYPTOGRAPHIC OPERATIONS.** The 32-bit SIMD variants are
> explicitly low-quality tools and live behind the `low-quality-rng` feature
> flag.

## Generators

| Generator | Output word | Seed | Width | Feature gate |
|---|---|---|---|---|
| `CollatzWeyl64` | `u64` | `u64` (odd) | scalar | — |
| `CollatzWeyl128` | `u128` | `u128` | scalar | — |
| `CollatzWeyl128_64` | `u128` | `u64` (odd) | scalar | — |
| `CollatzWeylAvx2` | 4 × `u64` (32 B/round) | `u64` (odd) | AVX2 | — |
| `CollatzWeyl32Avx2` | 8 × `u32` (32 B/round) | `[u32; 8]` | AVX2 | `low-quality-rng` |
| `CollatzWeyl32Sse2` | 4 × `u32` (16 B/round) | `[u32; 4]` | SSE2 (+ SSE4.1 fast path) | `low-quality-rng` |

## Benchmarks

Time to generate 32 GiB of raw output, end-to-end through the CLI binaries
piped to `/dev/null`:

| Generator | Time (32 GiB) | Throughput |
|---|---|---|
| `CollatzWeylAvx2` | 14.4 s | 2.23 GiB/s |
| `CollatzWeyl32Avx2` | 18.9 s | 1.70 GiB/s |
| `CollatzWeyl32Sse2` | 35.5 s | 0.90 GiB/s |
| `CollatzWeyl128_64` | 2:03 | 0.26 GiB/s |
| `CollatzWeyl128` | 2:06 | 0.25 GiB/s |
| `CollatzWeyl64` | 2:31 | 0.21 GiB/s |

Measured in a release build (`--features low-quality-rng` where required) on
an AMD Ryzen 7 5800X (Zen 3), rustc 1.98.0, Linux. The SSE2 figure includes
its automatic SSE4.1 fast path. Scalar generators emit one word per round;
the SIMD variants emit one vector per round.

## Statistical quality

The 32-bit SIMD variants were validated with PractRand 0.95
(`RNG_test stdin32 -multithreaded`):

- `CollatzWeyl32Avx2`: no anomalies at 1–32 GiB (spanning the `weyl1` reset),
  clean through 8 GiB with all-zero seeds; see the type's rustdoc for seed
  vectors and caveats. Quality beyond 32 GiB is untested.
- `CollatzWeyl32Sse2`: no anomalies at 1–16 GiB, clean through 8 GiB with
  all-zero seeds and 4 GiB with a second seed vector; see rustdoc. Quality
  beyond 16 GiB is untested.

32-bit Weyl counters cannot sustain PractRand-clean output indefinitely; for
very large volumes prefer the 64-bit generators. See each type's rustdoc for
the full statistical status and the design rationale.

## Usage

Build the binaries:

```sh
cargo build --release --features low-quality-rng
```

Feed a generator to PractRand:

```sh
./target/release/collatz_weyl_32_avx2 0xff0fe274 0xcf83e565 0x32e6148c \
  0x0e0b2398 0xe70afd09 0x11048b41 0xe4850aa1 0xf8d63416 \
  | RNG_test stdin32 -tlmax 32GB -multithreaded
```

Use the library:

```rust
use collatz_weyl::CollatzWeyl64;

let mut rng = CollatzWeyl64::new(0x9E3779B97F4A7C15); // seed must be odd
let x = rng.next();
```

The `rand-core` feature adds `SeedableRng`/`Rng` impls for the scalar
generators.
