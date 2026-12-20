use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

/// A random integer in `0..T::MAX / 4`, so adding two of them can't overflow.
///
/// `rand::random` is the same function in rand 0.8 through 0.10, unlike
/// `thread_rng`, `rng` and `gen_range`, which were renamed between them.
macro_rules! quarter {
    ($t:ty) => {
        rand::random::<$t>().rem_euclid(<$t>::MAX / 4)
    };
}

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("add");

    // Reduce warmup and measurement time so the benchmarks don't take as long.
    group.warm_up_time(std::time::Duration::from_millis(500));
    group.measurement_time(std::time::Duration::from_millis(1000));

    #[cfg(feature = "8")]
    group.bench_with_input(BenchmarkId::new("core", 8), &(), |b, _| {
        let lhs = quarter!(i8);
        let rhs = quarter!(i8);
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "16")]
    group.bench_with_input(BenchmarkId::new("core", 16), &(), |b, _| {
        let lhs = quarter!(i16);
        let rhs = quarter!(i16);
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "32")]
    group.bench_with_input(BenchmarkId::new("core", 32), &(), |b, _| {
        let lhs = quarter!(i32);
        let rhs = quarter!(i32);
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "64")]
    group.bench_with_input(BenchmarkId::new("core", 64), &(), |b, _| {
        let lhs = quarter!(i64);
        let rhs = quarter!(i64);
        b.iter(|| lhs + rhs)
    });

    #[cfg(feature = "8")]
    group.bench_with_input(BenchmarkId::new("ux2", 8), &(), |b, _| {
        let lhs = ux2::i7::try_from(quarter!(i8)).unwrap();
        let rhs = ux2::i7::try_from(quarter!(i8)).unwrap();
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "16")]
    group.bench_with_input(BenchmarkId::new("ux2", 16), &(), |b, _| {
        let lhs = ux2::i15::from(quarter!(i16)).unwrap();
        let rhs = ux2::i15::from(quarter!(i16)).unwrap();
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "32")]
    group.bench_with_input(BenchmarkId::new("ux2", 32), &(), |b, _| {
        let lhs = ux2::i31::from(quarter!(i32)).unwrap();
        let rhs = ux2::i31::from(quarter!(i32)).unwrap();
        b.iter(|| lhs + rhs)
    });
    #[cfg(feature = "64")]
    group.bench_with_input(BenchmarkId::new("ux2", 64), &(), |b, _| {
        let lhs = ux2::i63::try_from(quarter!(i64)).unwrap();
        let rhs = ux2::i63::try_from(quarter!(i64)).unwrap();
        b.iter(|| lhs + rhs)
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
