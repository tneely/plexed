use criterion::{criterion_group, criterion_main, Criterion};
use plexed::{Sink, Source};

const NUM_SOURCES: usize = 10;
const NUM_SINKS: usize = 10;
const CAPACITY: usize = 1024;

fn bench_single_source_single_sink(c: &mut Criterion) {
    let mut source = Source::new();
    let sink = Sink::new(CAPACITY);
    source.register(&sink);

    c.bench_function("1 source → 1 sink", |b| {
        b.iter(|| {
            source.write("frame".to_string());
        });
    });
}

fn bench_single_source_many_sinks(c: &mut Criterion) {
    let mut source = Source::new();
    for _ in 0..NUM_SINKS {
        let sink = Sink::new(CAPACITY);
        source.register(&sink);
    }

    c.bench_function("1 source → many sinks", |b| {
        b.iter(|| {
            source.write("frame".to_string());
        });
    });
}

fn bench_many_sources_single_sink(c: &mut Criterion) {
    let sink = Sink::new(CAPACITY);
    let mut sources = Vec::new();

    for _ in 0..NUM_SOURCES {
        let mut src = Source::new();
        src.register(&sink);
        sources.push(src);
    }

    c.bench_function("many sources → 1 sink", |b| {
        b.iter(|| {
            for source in &mut sources {
                source.write("frame".to_string());
            }
        });
    });
}

fn bench_many_sources_many_sinks(c: &mut Criterion) {
    let mut sources = Vec::new();

    for _ in 0..NUM_SOURCES {
        let sink = Sink::new(CAPACITY);
        let mut src = Source::new();
        src.register(&sink);
        sources.push(src);
    }

    c.bench_function("many sources → many sinks", |b| {
        b.iter(|| {
            for source in &mut sources {
                source.write("frame".to_string());
            }
        });
    });
}

criterion_group!(
    benches,
    bench_single_source_single_sink,
    bench_single_source_many_sinks,
    bench_many_sources_single_sink,
    bench_many_sources_many_sinks
);

criterion_main!(benches);
