#[cfg(feature = "rand-core")]
use rand_core::{Rng, SeedableRng, TryRng, utils};
#[cfg(feature = "rand-core")]
use std::convert::Infallible;

pub struct CollatzWeyl64 {
    x: u64,
    a: u64,
    weyl: u64,
    s: u64, // s must be odd
}

impl CollatzWeyl64 {
    pub fn next(&mut self) -> u64 {
        self.a = self.a.wrapping_add(self.x);
        self.weyl = self.weyl.wrapping_add(self.s);
        self.x = self.x.wrapping_shr(1).wrapping_mul(self.a | 1) ^ self.weyl;
        self.a.wrapping_shr(48) ^ self.x
    }

    pub fn new(seed: u64) -> Self {
        assert_eq!(seed & 1, 1, "seed must be odd");
        let mut generator = Self {
            x: 0,
            a: 0,
            weyl: 0,
            s: seed,
        };

        for _ in 0..48 {
            // warm up
            generator.next();
        }
        generator
    }
}

#[cfg(feature = "rand-core")]
impl TryRng for CollatzWeyl64 {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(self.next() as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(self.next())
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32()))
            .expect("Will never panic");
        Ok(())
    }
}

#[cfg(feature = "rand-core")]
impl SeedableRng for CollatzWeyl64 {
    type Seed = [u8; 8];

    fn from_seed(seed: Self::Seed) -> Self {
        Self::new(u64::from_le_bytes(seed))
    }

    fn seed_from_u64(state: u64) -> Self {
        Self::new(state)
    }

    fn from_rng<R: Rng + ?Sized>(rng: &mut R) -> Self {
        Self::new(rng.next_u64())
    }

    fn try_from_rng<R: TryRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        Ok(Self::new(rng.try_next_u64()?))
    }
}

pub struct CollatzWeyl128_64 {
    x: u128,
    a: u64,
    weyl: u64,
    s: u64,
}

impl CollatzWeyl128_64 {
    pub fn next(&mut self) -> u128 {
        self.a = self.a.wrapping_add(self.x as u64);
        self.weyl = self.weyl.wrapping_add(self.s);
        self.x = self.x.wrapping_shr(1).wrapping_mul(self.a as u128 | 1) ^ self.weyl as u128;
        self.a.wrapping_shr(48) as u128 ^ self.x
    }

    pub fn new(seed: u64) -> Self {
        assert_eq!(seed & 1, 1, "seed must be odd");
        let mut generator = Self {
            x: 0,
            a: 0,
            weyl: 0,
            s: seed,
        };

        for _ in 0..48 {
            // warm up
            generator.next();
        }
        generator
    }
}

#[cfg(feature = "rand-core")]
impl TryRng for CollatzWeyl128_64 {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(self.next() as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(self.next() as u64)
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32()))
            .expect("Will never panic");
        Ok(())
    }
}

#[cfg(feature = "rand-core")]
impl SeedableRng for CollatzWeyl128_64 {
    type Seed = [u8; 8];

    fn from_seed(seed: Self::Seed) -> Self {
        Self::new(u64::from_le_bytes(seed))
    }

    fn seed_from_u64(state: u64) -> Self {
        Self::new(state)
    }

    fn from_rng<R: Rng + ?Sized>(rng: &mut R) -> Self {
        Self::new(rng.next_u64())
    }

    fn try_from_rng<R: TryRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        Ok(Self::new(rng.try_next_u64()?))
    }
}

pub struct CollatzWeyl128 {
    c: [u128; 4], // c[0] must be odd
}

impl CollatzWeyl128 {
    pub fn next(&mut self) -> u128 {
        self.c[2] = self.c[2].wrapping_add(self.c[1]);
        self.c[3] = self.c[3].wrapping_add(self.c[0]);
        self.c[1] = self.c[1].wrapping_shr(1).wrapping_mul(self.c[2] | 1) ^ self.c[3];
        self.c[2].wrapping_shr(96) ^ self.c[1]
    }

    pub fn new(seed: u128) -> Self {
        assert_eq!(seed & 1, 1, "seed must be odd");
        let mut generator = Self { c: [0; 4] };
        generator.c[0] = seed;

        for _ in 0..48 {
            // warm up
            generator.next();
        }
        generator
    }
}

#[cfg(feature = "rand-core")]
impl TryRng for CollatzWeyl128 {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(self.next() as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(self.next() as u64)
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32()))
            .expect("Will never panic");
        Ok(())
    }
}

#[cfg(feature = "rand-core")]
impl SeedableRng for CollatzWeyl128 {
    type Seed = [u8; 16];

    fn from_seed(seed: Self::Seed) -> Self {
        Self::new(u128::from_le_bytes(seed))
    }

    fn seed_from_u64(state: u64) -> Self {
        Self::new((state as u128) << 64 | state as u128)
    }

    fn from_rng<R: Rng + ?Sized>(rng: &mut R) -> Self {
        Self::new((rng.next_u64() as u128) << 64 | rng.next_u64() as u128)
    }

    fn try_from_rng<R: TryRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        Ok(Self::new(
            (rng.try_next_u64()? as u128) << 64 | rng.try_next_u64()? as u128,
        ))
    }
}

pub mod avx2 {
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;

    pub struct CollatzWeylAvx2 {
        pub x: __m256i,
        pub a: __m256i,
        pub weyl: __m256i,
        pub s: __m256i, // Contains 4 distinct odd seeds
    }

    impl CollatzWeylAvx2 {
        /// Creates a generator with 4 distinct odd seeds derived from `seed`
        /// (`seed`, `seed + 2`, `seed + 4`, `seed + 6`), so every lane produces
        /// a unique stream; lane `i` matches `CollatzWeyl64::new(seed + 2 * i)`,
        /// including the 48-round warm-up.
        ///
        /// # Safety
        /// The caller must ensure AVX2 is available on the runtime CPU,
        /// e.g. via `is_x86_feature_detected!("avx2")`.
        #[must_use]
        #[inline]
        #[target_feature(enable = "avx2")]
        pub unsafe fn new(seed: u64) -> Self {
            assert_eq!(seed & 1, 1, "seed must be odd");
            let mut generator = Self {
                x: _mm256_setzero_si256(),
                a: _mm256_setzero_si256(),
                weyl: _mm256_setzero_si256(),
                s: _mm256_set_epi64x(
                    seed.wrapping_add(6) as i64,
                    seed.wrapping_add(4) as i64,
                    seed.wrapping_add(2) as i64,
                    seed as i64,
                ),
            };

            for _ in 0..48 {
                // warm up
                generator.next();
            }
            generator
        }

        /// Generates 4 independent 64-bit random words in parallel.
        #[inline]
        #[target_feature(enable = "avx2")]
        pub fn next(&mut self) -> __m256i {
            // self.a = self.a.wrapping_add(self.x);
            self.a = _mm256_add_epi64(self.a, self.x);

            // self.weyl = self.weyl.wrapping_add(self.s);
            self.weyl = _mm256_add_epi64(self.weyl, self.s);

            // x >> 1
            let x_shr = _mm256_srli_epi64(self.x, 1);

            // a | 1
            let one = _mm256_set1_epi64x(1);
            let a_or_1 = _mm256_or_si256(self.a, one);

            // (x >> 1).wrapping_mul(a | 1)
            let mul_res = mullo_epi64_avx2(x_shr, a_or_1);

            // self.x = mul_res ^ self.weyl
            self.x = _mm256_xor_si256(mul_res, self.weyl);

            // self.a.wrapping_shr(48) ^ self.x
            let a_shr48 = _mm256_srli_epi64(self.a, 48);
            _mm256_xor_si256(a_shr48, self.x)
        }
    }

    /// Collatz-Weyl–Murmur3 hybrid, 8 lanes wide, specifically designed for
    /// AVX2. This is **not** an original Collatz-Weyl generator: the Weyl
    /// counters of the Collatz-Weyl construction feed a branchless Collatz
    /// blend, whose output is finalized through a murmur3 fmix32 avalanche.
    /// The 2-billion reset of `weyl1` is part of the reference design.
    ///
    /// Relative to the reference design, the data-dependent scramble rotates
    /// (rather than shifts) `weyl1`, the Weyl increment of `weyl2` is mixed
    /// with the previous output, and each round mixes in that output again,
    /// so the stream is a genuine recurrence rather than a fixed map of two
    /// additive counters. Without these changes the output function is a
    /// fixed map applied to two fixed-increment Weyl counters, which
    /// PractRand's FPF detects from ~1 GiB: the sampled (leading-zero-run,
    /// significand) distributions are hyper-uniform in common cells and
    /// clustered in others (FPF-14+6/16 failing with R > +13 from 2 GiB).
    ///
    /// # Statistical status
    ///
    /// Unproven but practically validated. PractRand 0.95, `RNG_test stdin32
    /// -tlmax 32GB -multithreaded`, per-lane seeds
    /// `0xff0fe274 0xcf83e565 0x32e6148c 0x0e0b2398 0xe70afd09 0x11048b41
    /// 0xe4850aa1 0xf8d63416`: no anomalies in any test (FPF-14+6/16
    /// included) at 1, 2, 4, 8, 16 and 32 GiB, spanning two `weyl1` resets.
    /// Also clean through 8 GiB with all-zero seeds and with a second seed
    /// vector. Quality beyond 32 GiB is untested; 32-bit Weyl counters
    /// cannot sustain PractRand-clean output indefinitely, so for very
    /// large volumes prefer the 64-bit generators in this crate.
    ///
    /// The design carries three counter-measures against specific detected
    /// defects of the naive construction:
    ///
    /// * Output feedback (`prev`): turns the fixed-increment Weyl counters
    ///   into a recurrence, destroying the counter-phase structure that
    ///   FPF's G-tests flag as hyper-uniform (e,sig) cells.
    /// * `rotl(prev, 16)` injected between the Collatz blend and the
    ///   finalizer: the blend is non-bijective (the even and odd branches
    ///   together reach only 1.5 * 2^32 distinct values), and without the
    ///   injection its fixed image partition showed up as stationary bias
    ///   in output bits 1..15 from ~1 GiB per lane onward
    ///   (FPF-14+6/16:(0,14-0)/(1,14-0) failures by 2 GiB).
    /// * Odd per-lane Weyl increments `gamma * (2 * lane + 1)`: distinct
    ///   increments put each lane on its own Weyl orbit so lanes never
    ///   advance in lockstep, and shifting the data-dependent perturbation
    ///   of `weyl2` left once keeps the total step odd, preserving
    ///   gcd(step, 2^32) = 1.
    ///
    /// # Warning
    ///
    /// DO NOT USE FOR CRYPTOGRAPHIC OPERATIONS. ONLY FOR LOW QUALITY
    /// REQUIREMENTS.
    ///
    /// Without the avalanche finalizer the raw Weyl structure leaks: BCFN
    /// failures with p = 0 at 512 MiB.
    ///
    /// Requires the `low-quality-rng` feature.
    #[cfg(feature = "low-quality-rng")]
    pub struct CollatzWeyl32Avx2 {
        pub weyl1: __m256i,
        pub weyl1_init: __m256i,
        pub weyl2: __m256i,
        pub prev: __m256i,
        pub gamma1v: __m256i,
        pub gamma2v: __m256i,
        pub weyl1_count: u32,
    }

    #[cfg(feature = "low-quality-rng")]
    impl CollatzWeyl32Avx2 {
        /// Creates a generator with one seed per lane. Lanes should be given
        /// distinct seeds to produce unique streams.
        ///
        /// `weyl1` starts from (and on reset returns to) the staggered vector
        /// `lane_index * 0x9E3779B9 + seed`, so the 8 lanes stay evenly spread
        /// across the Weyl period; with all-zero seeds this reproduces the
        /// reference `WEYL1_INIT` exactly. Like the scalar generators, the
        /// state is warmed up for 48 rounds before the generator is returned.
        ///
        /// # Safety
        /// The caller must ensure AVX2 is available on the runtime CPU,
        /// e.g. via `is_x86_feature_detected!("avx2")`.
        #[must_use]
        #[inline]
        #[target_feature(enable = "avx2")]
        pub unsafe fn new(seeds: [u32; 8]) -> Self {
            let seed_vec = _mm256_set_epi32(
                seeds[7] as i32,
                seeds[6] as i32,
                seeds[5] as i32,
                seeds[4] as i32,
                seeds[3] as i32,
                seeds[2] as i32,
                seeds[1] as i32,
                seeds[0] as i32,
            );
            let gamma = 0x9E37_79B9u32;
            let weyl1_init = _mm256_add_epi32(
                _mm256_set_epi32(
                    7u32.wrapping_mul(gamma) as i32,
                    6u32.wrapping_mul(gamma) as i32,
                    5u32.wrapping_mul(gamma) as i32,
                    4u32.wrapping_mul(gamma) as i32,
                    3u32.wrapping_mul(gamma) as i32,
                    2u32.wrapping_mul(gamma) as i32,
                    gamma as i32,
                    0,
                ),
                seed_vec,
            );
            // Per-lane Weyl increments: odd multiples of the base constants.
            // Distinct increments per lane put each lane on its own Weyl
            // orbit, so adjacent lanes in the interleaved output stream never
            // advance in lockstep (shared-orbit lanes stay correlated no
            // matter how the outputs are decorrelated).
            let gamma1v = _mm256_setr_epi32(
                gamma.wrapping_mul(1) as i32,
                gamma.wrapping_mul(3) as i32,
                gamma.wrapping_mul(5) as i32,
                gamma.wrapping_mul(7) as i32,
                gamma.wrapping_mul(9) as i32,
                gamma.wrapping_mul(11) as i32,
                gamma.wrapping_mul(13) as i32,
                gamma.wrapping_mul(15) as i32,
            );
            let gamma2v = _mm256_setr_epi32(
                0x85EB_CA6Bu32.wrapping_mul(1) as i32,
                0x85EB_CA6Bu32.wrapping_mul(3) as i32,
                0x85EB_CA6Bu32.wrapping_mul(5) as i32,
                0x85EB_CA6Bu32.wrapping_mul(7) as i32,
                0x85EB_CA6Bu32.wrapping_mul(9) as i32,
                0x85EB_CA6Bu32.wrapping_mul(11) as i32,
                0x85EB_CA6Bu32.wrapping_mul(13) as i32,
                0x85EB_CA6Bu32.wrapping_mul(15) as i32,
            );
            let mut generator = Self {
                weyl1: weyl1_init,
                weyl1_init,
                weyl2: seed_vec,
                prev: weyl1_init,
                gamma1v,
                gamma2v,
                weyl1_count: 0,
            };

            for _ in 0..48 {
                // warm up
                generator.next();
            }
            generator
        }

        /// Generates 8 independent 32-bit random words in parallel.
        #[inline]
        #[target_feature(enable = "avx2")]
        pub fn next(&mut self) -> __m256i {
            let three = _mm256_set1_epi32(3);
            let one = _mm256_set1_epi32(1);
            let sixteen = _mm256_set1_epi32(16);

            // Previous output XOR-rotated by half a word. Injected into the
            // state after the Collatz blend so the finalizer input inherits
            // no fixed partition of the blend's non-bijective image.
            let pfb = rotlv_epi32(self.prev, sixteen);

            // Advance the second Weyl counter. Mixing the previous output
            // into the increment makes the counter update data-dependent;
            // the perturbation is shifted left once so the total step
            // `gamma2 + delta` stays odd and gcd(step, 2^32) = 1, preserving
            // the full Weyl period guarantee.
            self.weyl2 = _mm256_add_epi32(
                _mm256_add_epi32(self.weyl2, self.gamma2v),
                _mm256_slli_epi32(_mm256_srli_epi32(self.prev, 28), 1),
            );

            // Scalar branch of the reference design: after 4 billion
            // additions (every 16 GiB of output across the 8 lanes), weyl1
            // restarts from its staggered initial state instead of
            // collapsing all lanes to zero. The threshold is a multiple of
            // 8 below 2^32, so the counter always fires the reset exactly
            // on the boundary without u32 overflow.
            if self.weyl1_count >= 4_000_000_000 {
                self.weyl1 = self.weyl1_init;
                self.weyl1_count = 0;
            } else {
                self.weyl1 = _mm256_add_epi32(self.weyl1, self.gamma1v);
                self.weyl1_count += 8;
            }

            // 1. Data-dependent scramble: rotate weyl1 by a nonzero multiple
            //    of the top 5 bits of weyl2. A variable shift self-XOR
            //    collapses to zero whenever the shift amount is 0 (top 5
            //    bits of weyl2 all clear), leaking the raw weyl2 counter
            //    into the state for ~1/32 of all rounds; `| 1` keeps the
            //    rotation amount in 1..=31 so that can never happen.
            let shift_amt = _mm256_or_si256(_mm256_srli_epi32(self.weyl2, 27), one);
            let rotated = rotlv_epi32(self.weyl1, shift_amt);
            let mut state =
                _mm256_xor_si256(_mm256_xor_si256(self.weyl1, rotated), self.weyl2);

            // 2. Output feedback: chaining the previous output into the
            //    state turns the stream into a recurrence, destroying the
            //    counter periodicity that Fourier-based tests detect.
            state = _mm256_xor_si256(state, self.prev);

            // 3. Original Collatz step on the combined, scrambled state
            let is_odd = _mm256_and_si256(state, one);
            let mask = _mm256_sub_epi32(_mm256_setzero_si256(), is_odd);
            let collatz_odd = _mm256_add_epi32(_mm256_mullo_epi32(state, three), one);
            let collatz_even = _mm256_srli_epi32(state, 1);
            let state = _mm256_blendv_epi8(collatz_even, collatz_odd, mask);

            // 4. Inject the rotated previous output (pfb) into the finalizer
            //    input. This is the step that removes the FPF-14+6/16
            //    failures: without it the fixed image partition of the
            //    non-bijective Collatz blend shows up as stationary bias in
            //    output bits 1..15 from ~1 GB per lane onward.
            let state = _mm256_xor_si256(state, pfb);

            // 5. Final avalanche (murmur3 fmix32)
            let mut out = state;
            out = _mm256_xor_si256(out, _mm256_srli_epi32(out, 16));
            out = _mm256_mullo_epi32(out, _mm256_set1_epi32(0x85EB_CA6Bu32 as i32));
            out = _mm256_xor_si256(out, _mm256_srli_epi32(out, 13));
            out = _mm256_mullo_epi32(out, _mm256_set1_epi32(0xC2B2_AE35u32 as i32));
            let out = _mm256_xor_si256(out, _mm256_srli_epi32(out, 16));

            self.prev = out;
            out
        }
    }

    /// Per-lane 32-bit left rotation (AVX2 has no variable-rotate
    /// instruction). All amounts must be in 1..=31 so that the complement
    /// `32 - amt` never produces a zero shift.
    #[inline]
    #[target_feature(enable = "avx2")]
    fn rotlv_epi32(x: __m256i, amt: __m256i) -> __m256i {
        let left = _mm256_sllv_epi32(x, amt);
        let rshift = _mm256_sub_epi32(_mm256_set1_epi32(32), amt);
        let right = _mm256_srlv_epi32(x, rshift);
        _mm256_or_si256(left, right)
    }

    /// Emulates 64-bit integer multiplication in AVX2
    #[inline]
    #[target_feature(enable = "avx2")]
    fn mullo_epi64_avx2(a: __m256i, b: __m256i) -> __m256i {
        // Swap 32-bit halves for cross multiplication
        const SWAP_MASK: i32 = 0b10_11_00_01;
        let b_swap = _mm256_shuffle_epi32(b, SWAP_MASK);
        let a_swap = _mm256_shuffle_epi32(a, SWAP_MASK);

        // Cross product: (a_hi * b_lo) and (a_lo * b_hi)
        let prod1 = _mm256_mul_epu32(a, b_swap);
        let prod2 = _mm256_mul_epu32(b, a_swap);

        // Add cross products and shift to high 32 bits
        let sum_hi = _mm256_add_epi64(prod1, prod2);
        let sum_hi_shifted = _mm256_slli_epi64(sum_hi, 32);

        // Base product: (a_lo * b_lo)
        let prod0 = _mm256_mul_epu32(a, b);

        // Final sum
        _mm256_add_epi64(prod0, sum_hi_shifted)
    }
}

pub mod sse2 {
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::*;

    /// Collatz-Weyl–Murmur3 hybrid, 4 lanes wide: the SSE2 (128-bit)
    /// sibling of [`CollatzWeyl32Avx2`], running the identical 32-bit
    /// design at half the lane width. See the AVX2 type for the design
    /// rationale and the three counter-measures (output feedback,
    /// `rotl(prev, 16)` injection between the Collatz blend and the
    /// finalizer, and odd per-lane Weyl increments) that its statistical
    /// validation rests on.
    ///
    /// SSE2 is part of the x86-64 baseline, so unlike the AVX2 variant the
    /// constructor is safe. The AVX2-only variable shifts are emulated by
    /// moving the per-lane rotation amounts into scalar registers (the
    /// standard SSE2 approach), and SSE4.1's 32-bit multiply and blend are
    /// emulated in plain SSE2. If the CPU reports SSE4.1, `next` dispatches
    /// to a variant using the native `PMULLD`/`PBLENDVB` instructions
    /// instead (detected once at construction; about 10% faster on Zen 3).
    /// The two implementations are bit-exact equivalents, so the stream is
    /// identical whichever path is taken.
    ///
    /// # Statistical status
    ///
    /// Unproven but practically validated. PractRand 0.95, `RNG_test
    /// stdin32 -tlmax 16GB -multithreaded`, per-lane seeds
    /// `0xff0fe274 0xcf83e565 0x32e6148c 0x0e0b2398` (the low half of the
    /// AVX2 validation vector): no anomalies in any test at 1, 2, 4, 8 and
    /// 16 GiB, spanning the `weyl1` reset at 16 GiB. Also clean through
    /// 8 GiB with all-zero seeds (one isolated "unusual", not a failure,
    /// at 4 GiB) and clean through 4 GiB with a second seed vector
    /// (`0xdeadbeef 0x12345678 0xabcdef01 0x0f0f0f0f`). Quality
    /// beyond 16 GiB is untested; 32-bit Weyl counters cannot sustain
    /// PractRand-clean output indefinitely, so for very large volumes
    /// prefer the 64-bit generators in this crate.
    ///
    /// # Warning
    ///
    /// DO NOT USE FOR CRYPTOGRAPHIC OPERATIONS. ONLY FOR LOW QUALITY
    /// REQUIREMENTS.
    ///
    /// Requires the `low-quality-rng` feature.
    #[cfg(feature = "low-quality-rng")]
    pub struct CollatzWeyl32Sse2 {
        pub weyl1: __m128i,
        pub weyl1_init: __m128i,
        pub weyl2: __m128i,
        pub prev: __m128i,
        pub gamma1v: __m128i,
        pub gamma2v: __m128i,
        pub weyl1_count: u32,
        // Set once at construction; both dispatch paths emit identical
        // streams, so this only selects the faster one. Public so tests
        // can force either path.
        pub sse41: bool,
    }

    // Generates the generator step for one instruction-set level (`"sse2"`
    // with the emulated ops, or `"sse4.1"` with the native instructions).
    // The SSE4.1 helpers are bit-exact replacements of the SSE2 emulations,
    // so expanding both implementations from this single body definition
    // keeps them in lockstep by construction. (Parity tests additionally
    // pin each variant to the scalar reference.) Must live at module scope:
    // `macro_rules!` cannot be defined inside an `impl`.
    macro_rules! define_next {
        ($name:ident, $feat:literal, $rotlv:ident, $mullo:ident, $blendv:ident) => {
            #[target_feature(enable = $feat)]
            fn $name(&mut self) -> __m128i {
                let three = _mm_set1_epi32(3);
                let one = _mm_set1_epi32(1);

                // Previous output XOR-rotated by half a word. A rotate by the
                // constant 16 needs no variable shifts in SSE2. Injected into
                // the state after the Collatz blend so the finalizer input
                // inherits no fixed partition of the blend's non-bijective
                // image.
                let pfb = _mm_or_si128(
                    _mm_slli_epi32(self.prev, 16),
                    _mm_srli_epi32(self.prev, 16),
                );

                // Advance the second Weyl counter. Mixing the previous output
                // into the increment makes the counter update data-dependent;
                // the perturbation is shifted left once so the total step
                // `gamma2 + delta` stays odd and gcd(step, 2^32) = 1, preserving
                // the full Weyl period guarantee.
                self.weyl2 = _mm_add_epi32(
                    _mm_add_epi32(self.weyl2, self.gamma2v),
                    _mm_slli_epi32(_mm_srli_epi32(self.prev, 28), 1),
                );

                // Scalar branch of the reference design: after 4 billion
                // additions (every 16 GiB of output across the 4 lanes), weyl1
                // restarts from its staggered initial state instead of
                // collapsing all lanes to zero. The threshold is a multiple of
                // 4 below 2^32, so the counter always fires the reset exactly
                // on the boundary without u32 overflow.
                if self.weyl1_count >= 4_000_000_000 {
                    self.weyl1 = self.weyl1_init;
                    self.weyl1_count = 0;
                } else {
                    self.weyl1 = _mm_add_epi32(self.weyl1, self.gamma1v);
                    self.weyl1_count += 4;
                }

                // 1. Data-dependent scramble: rotate weyl1 by a nonzero multiple
                //    of the top 5 bits of weyl2. A variable shift self-XOR
                //    collapses to zero whenever the shift amount is 0 (top 5
                //    bits of weyl2 all clear), leaking the raw weyl2 counter
                //    into the state for ~1/32 of all rounds; `| 1` keeps the
                //    rotation amount in 1..=31 so that can never happen.
                let shift_amt = _mm_or_si128(_mm_srli_epi32(self.weyl2, 27), one);
                let rotated = $rotlv(self.weyl1, shift_amt);
                let mut state = _mm_xor_si128(_mm_xor_si128(self.weyl1, rotated), self.weyl2);

                // 2. Output feedback: chaining the previous output into the
                //    state turns the stream into a recurrence, destroying the
                //    counter periodicity that Fourier-based tests detect.
                state = _mm_xor_si128(state, self.prev);

                // 3. Original Collatz step on the combined, scrambled state
                let is_odd = _mm_and_si128(state, one);
                let mask = _mm_sub_epi32(_mm_setzero_si128(), is_odd);
                let collatz_odd = _mm_add_epi32($mullo(state, three), one);
                let collatz_even = _mm_srli_epi32(state, 1);
                let state = $blendv(mask, collatz_odd, collatz_even);

                // 4. Inject the rotated previous output (pfb) into the finalizer
                //    input. This is the step that removes the FPF-14+6/16
                //    failures: without it the fixed image partition of the
                //    non-bijective Collatz blend shows up as stationary bias in
                //    output bits 1..15 from ~1 GB per lane onward.
                let state = _mm_xor_si128(state, pfb);

                // 5. Final avalanche (murmur3 fmix32)
                let mut out = state;
                out = _mm_xor_si128(out, _mm_srli_epi32(out, 16));
                out = $mullo(out, _mm_set1_epi32(0x85EB_CA6Bu32 as i32));
                out = _mm_xor_si128(out, _mm_srli_epi32(out, 13));
                out = $mullo(out, _mm_set1_epi32(0xC2B2_AE35u32 as i32));
                let out = _mm_xor_si128(out, _mm_srli_epi32(out, 16));

                self.prev = out;
                out
            }
        };
    }

    #[cfg(feature = "low-quality-rng")]
    impl CollatzWeyl32Sse2 {
        /// Creates a generator with one seed per lane. Lanes should be given
        /// distinct seeds to produce unique streams.
        ///
        /// `weyl1` starts from (and on reset returns to) the staggered vector
        /// `lane_index * 0x9E3779B9 + seed`, so the 4 lanes stay evenly spread
        /// across the Weyl period; with all-zero seeds this reproduces the
        /// reference `WEYL1_INIT` exactly. Like the scalar generators, the
        /// state is warmed up for 48 rounds before the generator is returned.
        #[must_use]
        #[inline]
        pub fn new(seeds: [u32; 4]) -> Self {
            // SSE2 is part of the x86-64 baseline, so the target-feature
            // requirement of the intrinsics is satisfied on every CPU this
            // code can run on; the unsafe block is a formality.
            unsafe { Self::new_sse2(seeds) }
        }

        #[target_feature(enable = "sse2")]
        fn new_sse2(seeds: [u32; 4]) -> Self {
            let seed_vec = _mm_setr_epi32(
                seeds[0] as i32,
                seeds[1] as i32,
                seeds[2] as i32,
                seeds[3] as i32,
            );
            let gamma = 0x9E37_79B9u32;
            let weyl1_init = _mm_add_epi32(
                _mm_setr_epi32(
                    0,
                    gamma as i32,
                    gamma.wrapping_mul(2) as i32,
                    gamma.wrapping_mul(3) as i32,
                ),
                seed_vec,
            );
            // Per-lane Weyl increments: odd multiples of the base constants.
            // Distinct increments per lane put each lane on its own Weyl
            // orbit, so adjacent lanes in the interleaved output stream never
            // advance in lockstep (shared-orbit lanes stay correlated no
            // matter how the outputs are decorrelated).
            let gamma1v = _mm_setr_epi32(
                gamma.wrapping_mul(1) as i32,
                gamma.wrapping_mul(3) as i32,
                gamma.wrapping_mul(5) as i32,
                gamma.wrapping_mul(7) as i32,
            );
            let gamma2v = _mm_setr_epi32(
                0x85EB_CA6Bu32.wrapping_mul(1) as i32,
                0x85EB_CA6Bu32.wrapping_mul(3) as i32,
                0x85EB_CA6Bu32.wrapping_mul(5) as i32,
                0x85EB_CA6Bu32.wrapping_mul(7) as i32,
            );
            let mut generator = Self {
                weyl1: weyl1_init,
                weyl1_init,
                weyl2: seed_vec,
                prev: weyl1_init,
                gamma1v,
                gamma2v,
                weyl1_count: 0,
                sse41: std::is_x86_feature_detected!("sse4.1"),
            };

            for _ in 0..48 {
                // warm up
                generator.next();
            }
            generator
        }

        /// Generates 4 independent 32-bit random words in parallel.
        ///
        /// Dispatches on the instruction set detected at construction: the
        /// two implementations emit bit-identical streams, so the branch is
        /// the only cost and is perfectly predicted after the first call.
        #[inline]
        pub fn next(&mut self) -> __m128i {
            // See new(): SSE2 is guaranteed on x86-64; SSE4.1 is detected
            // at construction time.
            unsafe {
                if self.sse41 {
                    self.next_sse41()
                } else {
                    self.next_sse2()
                }
            }
        }

        // Both instruction-set variants of the generator step expand from
        // the single module-level `define_next!` definition below: the
        // SSE4.1 helpers are bit-exact replacements of the SSE2 emulations,
        // so generating the two implementations together keeps their bodies
        // in lockstep by construction. (Parity tests additionally pin each
        // variant to the scalar reference.)
        define_next!(next_sse2, "sse2", rotlv_epi32, mullo_epi32, blendv_epi32);
        define_next!(next_sse41, "sse4.1", rotlv_epi32_41, mullo_epi32_41, blendv_epi32_41);
    }

    /// Stores the four 32-bit lanes to an array without pointer casts:
    /// SSE2's scalar transfer `_mm_cvtsi128_si64` moves two lanes at a
    /// time.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn store_epi32(v: __m128i) -> [u32; 4] {
        let lo = _mm_cvtsi128_si64(v) as u64;
        let hi = _mm_cvtsi128_si64(_mm_shuffle_epi32(v, 0xFE)) as u64;
        [lo as u32, (lo >> 32) as u32, hi as u32, (hi >> 32) as u32]
    }

    /// Per-lane 32-bit left rotation. SSE2 has no variable-shift
    /// instructions (`sllv`/`srlv` arrived with AVX2), so the per-lane
    /// amounts are moved to scalar registers and each lane is rotated with
    /// the native scalar rotate. All amounts must be in 1..=31 so that the
    /// complement `32 - amt` never produces a zero shift.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn rotlv_epi32(x: __m128i, amt: __m128i) -> __m128i {
        let x = store_epi32(x);
        let amt = store_epi32(amt);
        _mm_setr_epi32(
            x[0].rotate_left(amt[0]) as i32,
            x[1].rotate_left(amt[1]) as i32,
            x[2].rotate_left(amt[2]) as i32,
            x[3].rotate_left(amt[3]) as i32,
        )
    }

    /// Emulates SSE4.1's `_mm_mullo_epi32` in plain SSE2: two `_mm_mul_epu32`
    /// (32x32->64) products per even/odd lane pair, keeping the low halves.
    /// `unpacklo` interleaves the low pairs of the two products but leaves
    /// high-half junk in the top slots, so it is masked to the low 64 bits;
    /// `unpackhi`'s low pair is shifted up to fill the top half.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn mullo_epi32(a: __m128i, b: __m128i) -> __m128i {
        let prod_even = _mm_mul_epu32(a, b);
        let prod_odd = _mm_mul_epu32(_mm_srli_epi64(a, 32), _mm_srli_epi64(b, 32));
        let mask64 = _mm_setr_epi32(-1, -1, 0, 0);
        let lo = _mm_and_si128(_mm_unpacklo_epi32(prod_even, prod_odd), mask64);
        let hi = _mm_slli_si128(_mm_unpackhi_epi32(prod_even, prod_odd), 8);
        _mm_or_si128(lo, hi)
    }

    /// Emulates SSE4.1's `_mm_blendv_epi8` in plain SSE2: `mask` must be
    /// all-ones or all-zeroes per lane.
    #[inline]
    #[target_feature(enable = "sse2")]
    fn blendv_epi32(mask: __m128i, a: __m128i, b: __m128i) -> __m128i {
        _mm_or_si128(_mm_and_si128(mask, a), _mm_andnot_si128(mask, b))
    }

    /// Same body as [`rotlv_epi32`], marked `sse4.1` so the vector <-> GPR
    /// marshalling compiles to `pinsrd`/`pextrd` instead of the shift-based
    /// SSE2 lowering. SSE4.1 adds no variable rotate, so the algorithm is
    /// unchanged.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    fn rotlv_epi32_41(x: __m128i, amt: __m128i) -> __m128i {
        let x = store_epi32(x);
        let amt = store_epi32(amt);
        _mm_setr_epi32(
            x[0].rotate_left(amt[0]) as i32,
            x[1].rotate_left(amt[1]) as i32,
            x[2].rotate_left(amt[2]) as i32,
            x[3].rotate_left(amt[3]) as i32,
        )
    }

    /// SSE4.1's native 32-bit lane multiply (`PMULLD`), bit-exact
    /// equivalent of [`mullo_epi32`]: the low 32 bits of a product do not
    /// depend on operand signedness.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    fn mullo_epi32_41(a: __m128i, b: __m128i) -> __m128i {
        _mm_mullo_epi32(a, b)
    }

    /// SSE4.1's native blend (`PBLENDVB`) with the same convention as
    /// [`blendv_epi32`]: picks `a` where `mask` is set. The intrinsic's own
    /// argument order is inverted — `_mm_blendv_epi8(a, b, mask)` selects
    /// `b` where `mask`'s byte MSB is set — hence the swapped call. As with
    /// [`blendv_epi32`], `mask` must be all-ones or all-zeroes per lane.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    fn blendv_epi32_41(mask: __m128i, a: __m128i, b: __m128i) -> __m128i {
        _mm_blendv_epi8(b, a, mask)
    }
}
