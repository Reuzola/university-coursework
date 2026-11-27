//! Part A benchmark: times every matrix algorithm on every input file and
//! writes the results to a CSV file.
//!
//! Usage: cargo run --release --bin bench_matrix [-- --time-limit 3 --max-n 4096 --out results/matrix.csv]
//!
//! An algorithm is dropped for larger sizes once its mean time exceeds
//! `--time-limit` seconds, so the slow variants do not run for hours.

use mult_algos::algos;
use mult_algos::bench::{self, Config, arg, fmt_ns};
use mult_algos::inputs;
use mult_algos::matrix::Matrix;
use mult_algos::sizes::MATRIX_SIZES;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

fn main() -> std::io::Result<()> {
    let time_limit: f64 = arg("--time-limit", 3.0);
    let max_n: usize = arg("--max-n", usize::MAX);
    let out: String = arg("--out", "results/matrix.csv".to_string());

    let algos = algos::matrix_algos();
    let mut active = vec![true; algos.len()];

    if let Some(dir) = Path::new(&out).parent() {
        fs::create_dir_all(dir)?;
    }
    let mut csv = BufWriter::new(File::create(&out)?);
    writeln!(
        csv,
        "algorithm,cutoff,n,batch,samples,mean_ns,min_ns,max_ns,stddev_ns"
    )?;

    let cfg = Config::default();
    for &n in MATRIX_SIZES.iter().filter(|&&n| n <= max_n) {
        if !active.contains(&true) {
            break;
        }
        let path = inputs::matrix_path(n);
        let (a, b) = inputs::read_matrix_pair(&path).unwrap_or_else(|e| {
            panic!("cannot read {} ({e}); run gen_inputs first", path.display())
        });

        let mut reference: Option<Matrix> = None;
        for (algo, active) in algos.iter().zip(active.iter_mut()).filter(|(_, on)| **on) {
            let (m, result) = bench::measure(&cfg, || algo.multiply(&a, &b));

            // Correctness check, outside the timed region.
            match &reference {
                None => reference = Some(result),
                Some(r) => assert_eq!(&result, r, "{} gave a wrong result for n={n}", algo.name),
            }

            println!(
                "n={n:>5} | {:<30} | mean {:>12} | sd {:>11} | {} x {}",
                algo.name,
                fmt_ns(m.mean_ns),
                fmt_ns(m.stddev_ns),
                m.samples,
                m.batch
            );
            writeln!(
                csv,
                "{},{},{n},{},{},{:.1},{:.1},{:.1},{:.1}",
                algo.name,
                algo.cutoff,
                m.batch,
                m.samples,
                m.mean_ns,
                m.min_ns,
                m.max_ns,
                m.stddev_ns
            )?;
            csv.flush()?;

            if m.mean_ns / 1e9 > time_limit {
                *active = false;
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
