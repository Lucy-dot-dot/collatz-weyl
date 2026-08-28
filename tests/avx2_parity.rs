//! Verifies that each 64-bit lane of `CollatzWeylAvx2` produces the same
//! sequence as `CollatzWeyl64` with the same seed, generation by generation.

#![cfg(target_arch = "x86_64")]

use collatz_weyl::{CollatzWeyl64, CollatzWeylAvx2};
use std::arch::x86_64::*;

#[target_feature(enable = "avx2")]
unsafe fn lanes(v: __m256i) -> [u64; 4] {
    let mut out = [0u64; 4];
    unsafe {
        _mm256_storeu_si256(out.as_mut_ptr().cast(), v);
    }
    out
}

#[test]
fn avx2_lanes_match_scalar_for_1000_iterations() {
    if !is_x86_feature_detected!("avx2") {
        eprintln!("skipping: AVX2 not supported on this machine");
        return;
    }

    let seed = 0x9E37_79B9_7F4A_7C15 | 1;

    // new() derives lane i's seed as seed + 2 * i, so each lane must match
    // the scalar generator built from that same derived seed.
    let seeds: [u64; 4] = [
        seed,
        seed.wrapping_add(2),
        seed.wrapping_add(4),
        seed.wrapping_add(6),
    ];
    let mut scalar: [CollatzWeyl64; 4] = [
        CollatzWeyl64::new(seeds[0]),
        CollatzWeyl64::new(seeds[1]),
        CollatzWeyl64::new(seeds[2]),
        CollatzWeyl64::new(seeds[3]),
    ];

    unsafe {
        let mut simd = CollatzWeylAvx2::new(seed);
        let mut seen = [0u64; 4];

        for iteration in 0..1000 {
            let got = lanes(simd.next());
            for (lane, &s) in seeds.iter().enumerate() {
                let expected = scalar[lane].next();
                assert_eq!(
                    got[lane], expected,
                    "mismatch at iteration {}, lane {} (seed {:#x}): simd = {:#x}, scalar = {:#x}",
                    iteration, lane, s, got[lane], expected
                );
            }

            if iteration < 64 {
                for lane in 0..4 {
                    seen[lane] = seen[lane].wrapping_mul(31) ^ got[lane];
                }
            }
        }

        // Lanes must be mutually unique streams
        for (i, &a) in seen.iter().enumerate() {
            for (j, &b) in seen.iter().enumerate().skip(i + 1) {
                assert_ne!(
                    a, b,
                    "lanes {} and {} produced identical sequences",
                    i, j
                );
            }
        }
    }
}

#[test]
fn avx2_new_rejects_even_seed() {
    if !is_x86_feature_detected!("avx2") {
        eprintln!("skipping: AVX2 not supported on this machine");
        return;
    }

    let result = std::panic::catch_unwind(|| unsafe { CollatzWeylAvx2::new(42) });
    assert!(result.is_err(), "new must reject even seeds");
}
