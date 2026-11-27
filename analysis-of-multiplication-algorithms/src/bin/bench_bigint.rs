//! Part B benchmark: times both big-integer algorithms on every input file
//! (several random pairs per digit count) and writes the results to a CSV file.
//!
//! Usage: cargo run --release --bin bench_bigint [-- --cutoff 32 --time-limit 2 --max-digits 1000000 --out results/bigint.csv]
//!
//! An algorithm is dropped for larger sizes once its mean time exceeds
//! `--time-limit` seconds.

use mult_algos::bench::{self, Config, arg, fmt_ns};
use mult_algos::bigint::{BigNum, grade_school, karatsuba};
use mult_algos::inputs;
use mult_algos::sizes::BIGINT_DIGITS;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

type MulFn = fn(&BigNum, &BigNum, usize) -> BigNum;

struct Algo {
    name: String,
    cutoff: usize,
    run: MulFn,
    active: bool,
}

fn main() -> std::io::Result<()> {
    let cutoff: usize = arg("--cutoff", 32);
    let time_limit: f64 = arg("--time-limit", 2.0);
    let max_digits: usize = arg("--max-digits", usize::MAX);
    let out: String = arg("--out", "results/bigint.csv".to_string());

    let mut algos = [
        algo("Grade-School", 0, |a, b, _| grade_school::multiply(a, b)),
        algo("Karatsuba (pure)", 1, karatsuba::multiply),
        algo(
            &format!("Karatsuba (cutoff {cutoff})"),
            cutoff,
            karatsuba::multiply,
        ),
    ];

    if let Some(dir) = Path::new(&out).parent() {
        fs::create_dir_all(dir)?;
    }
    let mut csv = BufWriter::new(File::create(&out)?);
    writeln!(
        csv,
        "algorithm,cutoff,digits,pairs,runs_per_pair,mean_ns,min_ns,max_ns,stddev_ns"
    )?;

    // Several pairs per size; each pair is measured with at least 2 timed runs.
    let cfg = Config {
        min_samples: 2,
        sample_budget: std::time::Duration::from_millis(500),
        ..Config::default()
    };
    for &d in BIGINT_DIGITS.iter().filter(|&&d| d <= max_digits) {
        if algos.iter().all(|a| !a.active) {
            break;
        }
        let path = inputs::bigint_path(d);
        let pairs = inputs::read_bigint_pairs(&path).unwrap_or_else(|e| {
            panic!("cannot read {} ({e}); run gen_inputs first", path.display())
        });

        let mut references: Vec<Option<BigNum>> = vec![None; pairs.len()];
        for algo in algos.iter_mut().filter(|a| a.active) {
            // One measurement per pair; the reported time is the average over pairs.
            let mut pair_means = Vec::with_capacity(pairs.len());
            let mut runs = 0;
            for ((x, y), reference) in pairs.iter().zip(references.iter_mut()) {
                let (m, result) = bench::measure(&cfg, || (algo.run)(x, y, algo.cutoff));
                match reference {
                    None => *reference = Some(result),
                    Some(r) => assert_eq!(
                        &result, r,
                        "{} gave a wrong result for {d} digits",
                        algo.name
                    ),
                }
                pair_means.push(m.mean_ns);
                runs = m.samples;
            }

            let k = pair_means.len() as f64;
            let mean = pair_means.iter().sum::<f64>() / k;
            let min = pair_means.iter().copied().fold(f64::INFINITY, f64::min);
            let max = pair_means.iter().copied().fold(0.0, f64::max);
            let sd = (pair_means.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / k).sqrt();

            println!(
                "digits={d:>8} | {:<22} | mean {:>12} | sd {:>11} | {} pairs",
                algo.name,
                fmt_ns(mean),
                fmt_ns(sd),
                pairs.len()
            );
            writeln!(
                csv,
                "{},{},{d},{},{runs},{mean:.1},{min:.1},{max:.1},{sd:.1}",
                algo.name,
                algo.cutoff,
                pairs.len()
            )?;
            csv.flush()?;

            if mean / 1e9 > time_limit {
                algo.active = false;
                println!(
                    "        -> {} exceeded {time_limit} s, skipping larger sizes",
                    algo.name
                );
            }
        }
    }
    println!("results written to {out}");
    Ok(())
}

fn algo(name: &str, cutoff: usize, run: MulFn) -> Algo {
    Algo {
        name: name.to_string(),
        cutoff,
        run,
        active: true,
    }
}
