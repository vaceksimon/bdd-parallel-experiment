An experimental Rust crate exploring a parallel breadth-first implementation of the BDD
(Binary Decision Diagram) `apply` operation. Correctness is cross-checked against
[`biodivine-lib-bdd`](https://crates.io/crates/biodivine-lib-bdd) and a sequential reference
implementation. Performance is measured with Criterion benchmarks.

## Repository layout

```
.
├── src/              Library code
│   ├── lib.rs        Crate root; re-exports the modules below
│   ├── sequential/   Single-threaded DFS BDD implementation
│   ├── parallel/     Multi-threaded BFS BDD implementation
│   └── test_utils/   Helpers for tests and benchmarks
├── benches/          Criterion benchmarks
├── bench-results/    Saved benchmark outputs discussed in the thesis
└── test-data/        Sample BDD input files
```

### `src/sequential/` and `src/parallel/`

Both implementations follow the same module structure:

- `mod.rs` — core data types (`Bdd`, `Node`, `NodeId`, `Variable`, …).
- `apply.rs` — the `apply` operation.
- `graph.rs` — node storage and graph-level operations.
- `common.rs` — shared constants and small helpers on the core types.
- `comparison_tests.rs` — integration tests comparing results against a
  reference implementation.

The parallel `apply` implementation is the subject of the experiment.

### `src/test_utils/`

Utilities used by tests and benchmarks: loading BDD files from `test-data/`,
conversions to and from `biodivine-lib-bdd`, and assorted helpers. Split into
`sequential/` and `parallel/` sub-modules mirroring the library.

### `benches/`

Criterion-based scaling benchmarks on BDD pairs of various sizes. `common/mod.rs` holds shared benchmark
setup.

### `test-data/`

Sample BDD files in binary format, named by their node count.

## Building and testing

### Prerequisites
- rustc 1.89.0+ (with its bundled Cargo)

```sh
cargo build
cargo test
```

## Benchmarking

### Prerequisites

- gnuplot

Benchmarking is done using [`criterion`](https://crates.io/crates/criterion) which relies on `gnuplot` to generate graphs.

Before running any benchmark, adjust the range of worker threads in the relevant benchmark file.

All benchmarks can be run at once with:
```sh
cargo bench
```

Prefer running them individually, though, as some can take several hours to finish:
```sh
cargo bench --bench 1k_scaling_benchmark -- --verbose
cargo bench --bench 10k_scaling_benchmark -- --verbose
cargo bench --bench 100k_scaling_benchmark -- --verbose
cargo bench --bench 1m_scaling_benchmark -- --verbose
cargo bench --bench unproportional_results_benchmark -- --verbose
```

Criterion writes results to stdout and also plots them under `target/criterion`. Browse all benchmarks
from `target/criterion/report/index.html`, or an individual one from
`target/criterion/<benchmark-name>/report/index.html`.

The `bench-results/` directory holds the outputs of all measurements discussed in the text of the
thesis.
