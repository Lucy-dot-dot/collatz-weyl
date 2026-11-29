pub mod collatz;

use collatz::*;
#[cfg(feature = "low-quality-rng")]
use collatz_weyl::CollatzWeyl32Avx2;
use std::arch::x86_64::{_rdseed32_step, _rdseed64_step};

fn main() {
    let mut seed = 0;
    let mut seed2 = 0;
    unsafe { _rdseed64_step(&mut seed) };
    unsafe { _rdseed64_step(&mut seed2) };

    while seed % 2 == 0 {
        unsafe { _rdseed64_step(&mut seed) };
    }

    while seed2 % 2 == 0 {
        unsafe { _rdseed64_step(&mut seed2) };
    }

    let mut seeds32 = [0u32; 8];
    for seed32 in &mut seeds32 {
        while *seed32 == 0 {
            unsafe { _rdseed32_step(seed32) };
        }
    }

    let mut generator_64 = CollatzWeyl64::new(seed);
    let mut generator128_64 = CollatzWeyl128_64::new(seed);
    let mut generator128 = CollatzWeyl128::new((seed as u128) << 64 | seed2 as u128);

    println!("64 bit: {}", generator_64.next());
    println!("128 bit: {}", generator128_64.next());
    println!("128 bit: {}", generator128.next());

    #[cfg(feature = "low-quality-rng")]
    if is_x86_feature_detected!("avx2") {
        let mut generator_32 = unsafe { CollatzWeyl32Avx2::new(seeds32) };
        let out: [u32; 8] = unsafe { std::mem::transmute(generator_32.next()) };
        println!("32 bit: {:?}", out);
    }
}
