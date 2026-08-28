#[cfg(feature = "rand-core")]
use std::convert::Infallible;
#[cfg(feature = "rand-core")]
use rand_core::{Rng, TryRng, utils, SeedableRng};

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
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32())).expect("Will never panic");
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
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32())).expect("Will never panic");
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
    c: [u128; 4] // c[0] must be odd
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
        let mut generator = Self {
            c: [0; 4],
        };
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
        utils::fill_bytes_via_next_word(dest, || Ok::<u32, Self::Error>(self.next_u32())).expect("Will never panic");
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
        Ok(Self::new((rng.try_next_u64()? as u128) << 64 | rng.try_next_u64()? as u128))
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


