use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_chunk_throughput(c: &mut Criterion) {
    c.bench_function("chunk_encode_decode", |b| {
        let data = vec![0u8; 64 * 1024]; // 64KB chunk
        b.iter(|| {
            // Simulate chunk processing
            let _ = black_box(data.clone());
        });
    });
}

fn bench_discovery_latency(c: &mut Criterion) {
    c.bench_function("discovery_roundtrip", |b| {
        b.iter(|| {
            // Simulate mDNS discovery roundtrip
            black_box(42);
        });
    });
}

criterion_group!(benches, bench_chunk_throughput, bench_discovery_latency);
criterion_main!(benches);