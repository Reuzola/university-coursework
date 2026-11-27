#!/usr/bin/env bash
# Reproduces every measurement in results/ (takes roughly 30-45 minutes).
# Run on AC power, in a "best performance" power mode, with other apps closed.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p results

{ date; uname -a; lscpu; free -h; rustc --version; } > results/environment.txt
cargo build --release

run() {
    echo "==> $1"
    ./target/release/"$@" | tee "results/$1.log"
}

run gen_inputs     # writes data/ (about 200 MB, not committed)
run tune_cutoff    # results/cutoff_matrix.csv, results/cutoff_bigint.csv
run bench_matrix   # results/matrix.csv
run bench_bigint   # results/bigint.csv
run find_limit     # results/limits_matrix.csv, results/limits_bigint.csv
echo "all experiments finished"
