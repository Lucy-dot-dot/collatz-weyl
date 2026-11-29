mod collatz;
#[cfg(feature = "low-quality-rng")]
pub use collatz::avx2::CollatzWeyl32Avx2;
#[cfg(feature = "low-quality-rng")]
pub use collatz::sse2::CollatzWeyl32Sse2;
pub use collatz::{CollatzWeyl64, CollatzWeyl128, CollatzWeyl128_64, avx2::CollatzWeylAvx2};
