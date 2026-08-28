//! Command-line front-end for [`CollatzWeyl32Avx2`], intended for PractRand's
//! `stdin32` tests.
//!
//! # Warning
//!
//! DO NOT USE FOR CRYPTOGRAPHIC OPERATIONS. ONLY FOR LOW QUALITY REQUIREMENTS.
//!
//! Usage:
//!
//! ```text
//! collatz_weyl_32_avx2 [s0 s1 s2 s3 s4 s5 s6 s7]
//! ```
//!
//! Seeds are `u32` values (decimal, or hex with a `0x` prefix). Give 8 seeds
//! for per-lane seeding, 1 seed to broadcast it to every lane, or none for a
//! zeroed state. Raw little-endian output is written to stdout until the pipe
//! closes.

use std::io::Write;
use std::process::ExitCode;

use collatz_weyl::CollatzWeyl32Avx2;

const PROG: &str = "collatz_weyl_32_avx2";

fn parse_u32(s: &str) -> Result<u32, String> {
    let s = s.trim();
    let value = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16)
    } else {
        s.parse::<u32>()
    };
    value.map_err(|_| format!("`{s}` is not a valid u32"))
}

fn main() -> ExitCode {
    if !is_x86_feature_detected!("avx2") {
        eprintln!("{PROG} requires a CPU with AVX2 support");
        return ExitCode::FAILURE;
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let seeds: [u32; 8] = match args.len() {
        0 => [0; 8],
        1 => {
            let seed = match parse_u32(&args[0]) {
                Ok(seed) => seed,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            [seed; 8]
        }
        8 => {
            let mut seeds = [0u32; 8];
            for (slot, arg) in seeds.iter_mut().zip(&args) {
                match parse_u32(arg) {
                    Ok(seed) => *slot = seed,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            seeds
        }
        n => {
            eprintln!("expected 0, 1, or 8 seeds, got {n}");
            return ExitCode::FAILURE;
        }
    };

    let mut rng = unsafe { CollatzWeyl32Avx2::new(seeds) };
    let mut out = std::io::stdout().lock();
    let mut buf = vec![0u8; 32 * 1024];
    loop {
        for chunk in buf.chunks_exact_mut(32) {
            chunk.copy_from_slice(&unsafe { std::mem::transmute::<_, [u8; 32]>(rng.next()) });
        }
        if out.write_all(&buf).is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}
