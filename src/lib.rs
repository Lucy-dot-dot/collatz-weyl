mod collatz;
pub use collatz::{
    avx2::CollatzWeylAvx2, CollatzWeyl128, CollatzWeyl128_64, CollatzWeyl64,
};
#[cfg(feature = "low-quality-rng")]
pub use collatz::avx2::CollatzWeyl32Avx2;