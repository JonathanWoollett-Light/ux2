use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

/// Benchmarks adding two primitives (`$core`) and two ux2 integers a bit narrower (`$ux2`).
///
/// The operands are random numbers in `0..$core::MAX / 4`, so adding them can't overflow.
/// `rand::random` is the same function in rand 0.8 through 0.10, unlike `thread_rng`, `rng`
/// and `gen_range`, which were renamed between them.
macro_rules! bench_add {
    ($group:ident, $bits:literal, $core:ty, $ux2:ty) => {{
        let operand = || rand::random::<$core>().rem_euclid(<$core>::MAX / 4);
        $group.bench_function(BenchmarkId::new("core", $bits), |b| {
            let (lhs, rhs) = (operand(), operand());
            b.iter(|| black_box(lhs) + black_box(rhs))
        });
        $group.bench_function(BenchmarkId::new("ux2", $bits), |b| {
            let lhs = <$ux2>::try_from(operand()).unwrap();
            let rhs = <$ux2>::try_from(operand()).unwrap();
            b.iter(|| black_box(lhs) + black_box(rhs))
        });
    }};
}

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("add");

    // Reduce warmup and measurement time so the benchmarks don't take as long.
    group.warm_up_time(std::time::Duration::from_millis(500));
    group.measurement_time(std::time::Duration::from_millis(1000));

    #[cfg(feature = "8")]
    bench_add!(group, 8, i8, ux2::i7);
    #[cfg(feature = "16")]
    bench_add!(group, 16, i16, ux2::i15);
    #[cfg(feature = "32")]
    bench_add!(group, 32, i32, ux2::i31);
    #[cfg(feature = "64")]
    bench_add!(group, 64, i64, ux2::i63);
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
