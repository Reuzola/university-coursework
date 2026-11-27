//! Answers the assignment questions: the largest input each algorithm can
//! multiply within a time budget (Part A: 2 seconds, Part B: 1 second).
//!
//! For every algorithm it doubles the size until the budget is exceeded,
//! then binary-searches between the last two sizes (to within 1%).
//! Every probe is measured like the benchmarks: the first run is ignored
//! and the mean of several runs is used.
//!
//! Usage: cargo run --release --bin find_limit [-- --part all|a|b --budget-a 2 --budget-b 1]
//! Writes results/limits_matrix.csv and results/limits_bigint.csv.

use mult_algos::algos::{self, Algo};
use mult_algos::bench::{self, Config, arg, fmt_ns};
use mult_algos::inputs;
use std::fs::{self, File};
use std::hint::black_box;
use std::io::{self, BufWriter, Write};
use std::time::{Duration, Instant};

fn main() -> io::Result<()> {
    let part: String = arg("--part", "all".to_string());
    let budget_a: f64 = arg("--budget-a", 2.0);
    let budget_b: f64 = arg("--budget-b", 1.0);
    fs::create_dir_all("results")?;

    if part == "all" || part == "a" {
        println!("Part A: largest n x n matrices multiplied within {budget_a} s");
        let rows = run_part(&algos::matrix_algos(), budget_a, 16, |n| {
            inputs::generate_matrix_pair(n)
        });
        write_csv("results/limits_matrix.csv", budget_a, &rows)?;
    }
    if part == "all" || part == "b" {
        println!("Part B: largest digit count multiplied within {budget_b} s");
        let rows = run_part(&algos::bigint_algos(), budget_b, 100, |d| {
            inputs::generate_bigint_pairs(d, 1).remove(0)
        });
        write_csv("results/limits_bigint.csv", budget_b, &rows)?;
    }
    Ok(())
}

/// Returns (algorithm name, cutoff, largest size, its mean time in seconds).
fn run_part<T>(
    algos: &[Algo<T>],
    budget: f64,
    start: usize,
    input: impl Fn(usize) -> (T, T),
) -> Vec<(String, usize, usize, f64)> {
    let cfg = Config {
        min_samples: 3,
        max_samples: 10,
        sample_budget: Duration::from_secs(3),
        ..Config::default()
    };
    let mut rows = Vec::new();
    for algo in algos {
        println!("  {}", algo.name);
        let time_at = |size: usize| -> f64 {
            let (a, b) = input(size);
            // A first run far above the budget needs no further runs to be rejected.
            let start = Instant::now();
            black_box(algo.multiply(&a, &b));
            let first = start.elapsed().as_secs_f64();
            let t = if first > 1.5 * budget {
                first
            } else {
                bench::measure(&cfg, || algo.multiply(&a, &b)).0.mean_ns / 1e9
            };
            let mark = if t <= budget { "ok" } else { "over" };
            println!("    size {size:>8}: {:>11}  {mark}", fmt_ns(t * 1e9));
            t
        };
        let (size, t) = search(start, budget, time_at);
        println!(
            "  => {}: largest size {size} ({})\n",
            algo.name,
            fmt_ns(t * 1e9)
        );
        rows.push((algo.name.clone(), algo.cutoff, size, t));
    }
    rows
}

/// Largest size whose time is within `budget`, and that time.
fn search(start: usize, budget: f64, mut time_at: impl FnMut(usize) -> f64) -> (usize, f64) {
    let (mut lo, mut t_lo) = (start, time_at(start));
    assert!(t_lo <= budget, "the start size already exceeds the budget");

    // Exponential phase: double until the budget is exceeded.
    let mut hi = lo * 2;
    loop {
        let t = time_at(hi);
        if t > budget {
            break;
        }
        (lo, t_lo) = (hi, t);
        hi *= 2;
    }

    // Binary phase: lo is within budget, hi is not.
    while hi - lo > (lo / 100).max(1) {
        let mid = lo + (hi - lo) / 2;
        let t = time_at(mid);
        if t <= budget {
            (lo, t_lo) = (mid, t);
        } else {
            hi = mid;
        }
    }
    (lo, t_lo)
}

fn write_csv(path: &str, budget: f64, rows: &[(String, usize, usize, f64)]) -> io::Result<()> {
    let mut csv = BufWriter::new(File::create(path)?);
    writeln!(csv, "algorithm,cutoff,budget_s,max_size,time_s")?;
    for (name, cutoff, size, t) in rows {
        writeln!(csv, "{name},{cutoff},{budget},{size},{t:.4}")?;
    }
    csv.flush()?;
    println!("results written to {path}");
    Ok(())
}
