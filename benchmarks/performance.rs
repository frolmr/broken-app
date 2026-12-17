use broken_app::{algo, average_positive, leak_buffer, normalize, sum_even};
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::hint::black_box;
use std::time::Duration;

fn bench_sum_even(c: &mut Criterion) {
    let data: Vec<i64> = (0..100_000)
        .map(|i| if i % 4 == 0 { -(i as i64) } else { i as i64 })
        .collect();

    let mut group = c.benchmark_group("sum_even");
    group.throughput(Throughput::Elements(data.len() as u64));
    group.bench_function("100k_elements", |b| {
        b.iter(|| black_box(sum_even(black_box(data.as_slice()))));
    });
    group.finish();
}

fn bench_leak_buffer(c: &mut Criterion) {
    let data: Vec<u8> = (0..1_048_576_u32)
        .map(|i| (i % 251) as u8)
        .collect();

    let mut group = c.benchmark_group("leak_buffer");
    group.throughput(Throughput::Bytes(data.len() as u64));
    group.bench_function("1MiB_input", |b| {
        b.iter(|| black_box(leak_buffer(black_box(data.as_slice()))));
    });
    group.finish();
}

fn bench_normalize(c: &mut Criterion) {
    let input = "  Hello\tМир\n  Rust 2024  ".repeat(4_096);

    let mut group = c.benchmark_group("normalize");
    group.throughput(Throughput::Bytes(input.len() as u64));
    group.bench_function("large_unicode_text", |b| {
        b.iter(|| black_box(normalize(black_box(input.as_str()))));
    });
    group.finish();
}

fn bench_average_positive(c: &mut Criterion) {
    let values: Vec<i64> = (0..100_000)
        .map(|i| {
            if i % 5 == 0 {
                -(i as i64)
            } else {
                i as i64 - 50_000
            }
        })
        .collect();

    let mut group = c.benchmark_group("average_positive");
    group.throughput(Throughput::Elements(values.len() as u64));
    group.bench_function("100k_elements", |b| {
        b.iter(|| black_box(average_positive(black_box(values.as_slice()))));
    });
    group.finish();
}

fn bench_slow_fib(c: &mut Criterion) {
    let mut group = c.benchmark_group("slow_fib");
    group.bench_function("n32", |b| {
        b.iter(|| black_box(algo::slow_fib(black_box(32))));
    });
    group.finish();
}

fn bench_slow_dedup(c: &mut Criterion) {
    let data: Vec<u64> = (0..5_000).flat_map(|n| [n, n]).collect();

    let mut group = c.benchmark_group("slow_dedup");
    group.throughput(Throughput::Elements(data.len() as u64));
    group.bench_function("10k_input", |b| {
        b.iter(|| black_box(algo::slow_dedup(black_box(data.as_slice()))));
    });
    group.finish();
}

fn criterion_config() -> Criterion {
    Criterion::default()
        .sample_size(30)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2))
}

criterion_group! {
    name = benches;
    config = criterion_config();
    targets = bench_sum_even,
        bench_leak_buffer,
        bench_normalize,
        bench_average_positive,
        bench_slow_fib,
        bench_slow_dedup
}
criterion_main!(benches);
