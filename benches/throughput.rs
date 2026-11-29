#[cfg(all(target_arch = "x86_64", feature = "low-quality-rng"))]
use collatz_weyl::CollatzWeyl32Avx2;
#[cfg(target_arch = "x86_64")]
use collatz_weyl::CollatzWeylAvx2;
use collatz_weyl::{CollatzWeyl64, CollatzWeyl128, CollatzWeyl128_64};
use criterion::{Criterion, Throughput, criterion_group, criterion_main};

fn bench_rng(c: &mut Criterion) {
    let mut group = c.benchmark_group("collatz_weyl");
    group.throughput(Throughput::Bytes(8));

    group.bench_function("64bit", |b| {
        let mut generator = CollatzWeyl64::new(12345678901234567891);
        b.iter(|| generator.next())
    });

    #[cfg(target_arch = "x86_64")]
    {
        group.throughput(Throughput::Bytes(32));
        group.bench_function("64bit AVX2", |b| {
            let mut generator = unsafe { CollatzWeylAvx2::new(12345678901234567891) };
            b.iter(|| unsafe { generator.next() })
        });
        #[cfg(all(target_arch = "x86_64", feature = "low-quality-rng"))]
        group.bench_function("32bit AVX2", |b| {
            let mut generator = unsafe { CollatzWeyl32Avx2::new([0; 8]) };
            b.iter(|| unsafe { generator.next() })
        });
        group.throughput(Throughput::Bytes(8));
    }

    group.bench_function("128_64bit", |b| {
        let mut generator = CollatzWeyl128_64::new(12345678901234567891);
        b.iter(|| generator.next())
    });

    group.bench_function("128bit", |b| {
        let mut generator = CollatzWeyl128::new(12345678901234567891);
        b.iter(|| generator.next())
    });

    group.finish();
}

criterion_group!(benches, bench_rng);
criterion_main!(benches);
