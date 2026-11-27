# Analysis of Multiplication Algorithms

CSE 311 – Analysis of Algorithms empirical analysis assignment.

- **Part A:** Matrix multiplication — brute force, naive divide & conquer, Strassen
- **Part B:** Large-integer multiplication — grade-school, Karatsuba

Implemented in Rust with no external dependencies. Report: [`report/`](report/)

## Results (Snapdragon laptop, WSL2)

| Largest input within the time limit | Size |
|---|---|
| Brute Force (2 s) | 1808 × 1808 |
| Strassen, cutoff 64 (2 s) | 2368 × 2368 |
| Grade-School (1 s) | 19,900 digits |
| Karatsuba, cutoff 32 (1 s) | 120,000 digits |

## Layout

- `src/matrix/`, `src/bigint/` – the algorithms
- `src/bin/` – input generator, benchmarks, cutoff tuning, time-limit search, demo
- `tests/` – correctness tests
- `results/` – raw CSVs and logs
- `report/` – Excel charts

## Reproduce

```bash
cargo test
./run_experiments.sh                              # all measurements
cargo run --release --bin demo -- --part a        # demo
```