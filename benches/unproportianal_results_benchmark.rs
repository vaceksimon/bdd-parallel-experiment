mod common;

use crate::common::{BenchDataset, load_bdds};
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use std::time::Duration;

fn criterion_benchmark(c: &mut Criterion) {
    let dataset = [
        BenchDataset {
            bdd_a: 7645,
            bdd_b: 3260,
            result_size: 17372,
            cudd_elapsed: 4110,
        },
        BenchDataset {
            bdd_a: 5535,
            bdd_b: 4877,
            result_size: 278113,
            cudd_elapsed: 111004,
        },
        BenchDataset {
            bdd_a: 64229,
            bdd_b: 99,
            result_size: 1114279,
            cudd_elapsed: 205542,
        },
        BenchDataset {
            bdd_a: 41595,
            bdd_b: 10767,
            result_size: 2210867,
            cudd_elapsed: 521806,
        },
    ];

    let mut group = c.benchmark_group("BDDs unproportional");
    group.sample_size(20);
    group.measurement_time(Duration::from_mins(20));

    println!();
    for ds in &dataset {
        let (bdd_loaded, a_root, b_root) = load_bdds(ds);

        println!("{ds}");
        for workers in 1usize..=8usize {
            let mut bdd = bdd_loaded.clone();
            group.bench_with_input(
                BenchmarkId::new(ds.size_str(), workers),
                &workers,
                |b, &workers| {
                    b.iter(|| bdd.apply(workers, a_root, b_root));
                },
            );
            println!();
        }
    }

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
