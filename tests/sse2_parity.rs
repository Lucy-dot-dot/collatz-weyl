//! Verifies that each 32-bit lane of `CollatzWeyl32Sse2` produces the same
//! sequence as a scalar reference implementation of the identical design,
//! generation by generation, for both dispatch paths (SSE2 emulations and
//! SSE4.1 native instructions), and that the two paths agree bit-for-bit.

#![cfg(target_arch = "x86_64")]

use collatz_weyl::CollatzWeyl32Sse2;

/// Scalar twin of [`CollatzWeyl32Sse2`]: the state and formulas of one lane.
struct ScalarLane {
    weyl1: u32,
    weyl1_init: u32,
    weyl2: u32,
    prev: u32,
    gamma1: u32,
    gamma2: u32,
    weyl1_count: u32,
}

impl ScalarLane {
    fn new(lane: usize, seed: u32) -> Self {
        let gamma1 = 0x9E37_79B9u32.wrapping_mul(2 * lane as u32 + 1);
        let gamma2 = 0x85EB_CA6Bu32.wrapping_mul(2 * lane as u32 + 1);
        let weyl1_init = (lane as u32)
            .wrapping_mul(0x9E37_79B9u32)
            .wrapping_add(seed);
        let mut lane_state = Self {
            weyl1: weyl1_init,
            weyl1_init,
            weyl2: seed,
            prev: weyl1_init,
            gamma1,
            gamma2,
            weyl1_count: 0,
        };
        for _ in 0..48 {
            // warm up
            lane_state.next();
        }
        lane_state
    }

    fn next(&mut self) -> u32 {
        let pfb = self.prev.rotate_left(16);

        self.weyl2 = self
            .weyl2
            .wrapping_add(self.gamma2)
            .wrapping_add((self.prev >> 28) << 1);

        if self.weyl1_count >= 4_000_000_000 {
            self.weyl1 = self.weyl1_init;
            self.weyl1_count = 0;
        } else {
            self.weyl1 = self.weyl1.wrapping_add(self.gamma1);
            self.weyl1_count += 4;
        }

        let shift = (self.weyl2 >> 27) | 1;
        let mut state = self.weyl1 ^ self.weyl1.rotate_left(shift) ^ self.weyl2;
        state ^= self.prev;

        state = if state & 1 == 1 {
            state.wrapping_mul(3).wrapping_add(1)
        } else {
            state >> 1
        };

        state ^= pfb;

        // murmur3 fmix32
        state ^= state >> 16;
        state = state.wrapping_mul(0x85EB_CA6B);
        state ^= state >> 13;
        state = state.wrapping_mul(0xC2B2_AE35);
        state ^= state >> 16;

        self.prev = state;
        state
    }
}

fn lanes(v: std::arch::x86_64::__m128i) -> [u32; 4] {
    let mut out = [0u32; 4];
    unsafe {
        std::arch::x86_64::_mm_storeu_si128(out.as_mut_ptr().cast(), v);
    }
    out
}

fn check_seeds(seeds: [u32; 4]) {
    // Both dispatch paths must match the scalar twin lane for lane.
    check_seeds_path(seeds, false);
    check_seeds_path(seeds, true);
}

fn check_seeds_path(seeds: [u32; 4], force_sse41: bool) {
    let mut scalar: [ScalarLane; 4] = [
        ScalarLane::new(0, seeds[0]),
        ScalarLane::new(1, seeds[1]),
        ScalarLane::new(2, seeds[2]),
        ScalarLane::new(3, seeds[3]),
    ];

    let mut simd = CollatzWeyl32Sse2::new(seeds);
    simd.sse41 = force_sse41;
    let mut seen = [0u32; 4];

    for iteration in 0..1000 {
        let got = lanes(simd.next());
        for (lane, &seed) in seeds.iter().enumerate() {
            let expected = scalar[lane].next();
            assert_eq!(
                got[lane], expected,
                "mismatch at iteration {}, lane {} (seed {:#x}): simd = {:#x}, scalar = {:#x}",
                iteration, lane, seed, got[lane], expected
            );
        }

        if iteration < 64 {
            for (lane, &word) in got.iter().enumerate() {
                seen[lane] = seen[lane].wrapping_mul(31) ^ word;
            }
        }
    }

    // Lanes must be mutually unique streams
    for (i, &a) in seen.iter().enumerate() {
        for (j, &b) in seen.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "lanes {} and {} produced identical sequences", i, j);
        }
    }
}

#[test]
fn sse2_lanes_match_scalar_reference() {
    check_seeds([0xff0f_e274, 0xcf83_e565, 0x32e6_148c, 0x0e0b_2398]);
}

#[test]
fn sse2_lanes_match_scalar_all_zero_seeds() {
    check_seeds([0; 4]);
}

#[test]
fn sse2_lanes_match_scalar_second_vector() {
    check_seeds([0xdead_beef, 0x1234_5678, 0xabcd_ef01, 0x0f0f_0f0f]);
}

/// The SSE4.1 fast path must emit the exact same stream as the SSE2
/// emulation path, so output does not depend on the CPU's feature set.
#[test]
fn sse2_and_sse41_paths_emit_identical_streams() {
    let seeds = [0xff0f_e274, 0xcf83_e565, 0x32e6_148c, 0x0e0b_2398];
    let mut sse2 = CollatzWeyl32Sse2::new(seeds);
    let mut sse41 = CollatzWeyl32Sse2::new(seeds);
    sse2.sse41 = false;
    sse41.sse41 = true;
    for iteration in 0..1000 {
        assert_eq!(
            lanes(sse2.next()),
            lanes(sse41.next()),
            "dispatch paths diverged at iteration {}",
            iteration
        );
    }
}
