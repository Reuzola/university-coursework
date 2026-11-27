//! Video demo: runs every algorithm on the largest input it can multiply
//! within the time budget (as found by `find_limit`) and prints the input
//! size and the time of each run.
//!
//! Usage: cargo run --release --bin demo [-- --part all|a|b --only Strassen --runs 3]

use mult_algos::algos::{self, Algo};
use mult_algos::bench::arg;
use mult_algos::bigint::BigNum;
use mult_algos::inputs;
use std::fs;
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

fn main() -> io::Result<()> {
    let part: String = arg("--part", "all".to_string());
    let only: String = arg("--only", String::new());
    let runs: usize = arg("--runs", 3);

    if part == "all" || part == "a" {
        let algos = algos::matrix_algos();
        for (name, budget, n) in read_limits("results/limits_matrix.csv")? {
            if name.contains(&only) {
                let algo = find(&algos, &name);
                println!("\n=== Part A | {name} | {n} x {n} matrices | budget {budget} s ===");
                let (a, b) = inputs::generate_matrix_pair(n);
                let c = demo_runs(algo, &a, &b, runs, budget, &format!("{n} x {n}"));
                let preview: Vec<i64> = c.row(0).iter().take(5).copied().collect();
                println!("result check: C[0][0..5] = {preview:?}");
            }
        }
    }
    if part == "all" || part == "b" {
        let algos = algos::bigint_algos();
        for (name, budget, d) in read_limits("results/limits_bigint.csv")? {
            if name.contains(&only) {
                let algo = find(&algos, &name);
                println!("\n=== Part B | {name} | {d}-digit numbers | budget {budget} s ===");
                let (x, y) = inputs::generate_bigint_pairs(d, 1).remove(0);
                let p = demo_runs(algo, &x, &y, runs, budget, &format!("{d}-digit"));
                print_product(&p);
            }
        }
    }
    Ok(())
}

fn demo_runs<T>(algo: &Algo<T>, a: &T, b: &T, runs: usize, budget: f64, label: &str) -> T {
    print!("warm-up run (not counted) ... ");
    io::stdout().flush().ok();
    let start = Instant::now();
    let result = black_box(algo.multiply(a, b));
    println!("{:.3} s", start.elapsed().as_secs_f64());

    let mut total = 0.0;
    for r in 1..=runs {
        let start = Instant::now();
        black_box(algo.multiply(a, b));
        let t = start.elapsed().as_secs_f64();
        total += t;
        println!("run {r}: {label} multiplication took {t:.3} s");
    }
    println!(
        "average over {runs} runs: {:.3} s (budget {budget} s)",
        total / runs as f64
    );
    result
}

fn print_product(p: &BigNum) {
    let s = p.to_string();
    if s.len() > 30 {
        println!(
            "result check: product has {} digits: {}...{}",
            s.len(),
            &s[..15],
            &s[s.len() - 15..]
        );
    } else {
        println!("result check: product = {s}");
    }
}

fn find<'a, T>(algos: &'a [Algo<T>], name: &str) -> &'a Algo<T> {
    algos.iter().find(|a| a.name == name).unwrap_or_else(|| {
        panic!("unknown algorithm {name:?}; re-run find_limit after changing cutoffs")
    })
}

/// Reads (algorithm, budget, max_size) rows written by `find_limit`.
fn read_limits(path: &str) -> io::Result<Vec<(String, f64, usize)>> {
    let text = fs::read_to_string(path).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("cannot read {path} ({e}); run find_limit first"),
        )
    })?;
    Ok(text
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            (
                f[0].to_string(),
                f[2].parse().unwrap(),
                f[3].parse().unwrap(),
            )
        })
        .collect())
}
