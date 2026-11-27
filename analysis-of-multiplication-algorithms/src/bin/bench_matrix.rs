//! Part A benchmark: times every matrix algorithm on every input file and
//! writes the results to a CSV file.
//!
//! Usage: cargo run --release --bin bench_matrix [-- --cutoff 64 --time-limit 3 --max-n 4096 --out results/matrix.csv]
//!
//! An algorithm is dropped for larger sizes once its mean time exceeds
//! `--time-limit` seconds, so the slow variants do not run for hours.

use mult_algos::bench::{self, Config, arg, fmt_ns};
use mult_algos::inputs;
use mult_algos::matrix::{Matrix, brute_force, divide_conquer, strassen};
use mult_algos::sizes::MATRIX_SIZES;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

type MulFn = fn(&Matrix, &Matrix, usize) -> Matrix;

struct Algo {
    name: String,
    cutoff: usize,
    run: MulFn,
    active: bool,
}

fn main() -> std::io::Result<()> {
    let cutoff: usize = arg("--cutoff", 64);
    let time_limit: f64 = arg("--time-limit", 3.0);
    let max_n: usize = arg("--max-n", usize::MAX);
    let out: String = arg("--out", "results/matrix.csv".to_string());

    let mut algos = [
        algo("Brute Force", 0, |a, b, _| brute_force::multiply(a, b)),
        algo("Divide & Conquer (pure)", 1, divide_conquer::multiply),
        algo("Strassen (pure)", 1, strassen::multiply),
        algo(
            &format!("Divide & Conquer (cutoff {cutoff})"),
            cutoff,
            divide_conquer::multiply,
        ),
        algo(
            &format!("Strassen (cutoff {cutoff})"),
            cutoff,
            strassen::multiply,
        ),
    ];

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
        if algos.iter().all(|a| !a.active) {
            break;
        }
        let path = inputs::matrix_path(n);
        let (a, b) = inputs::read_matrix_pair(&path).unwrap_or_else(|e| {
            panic!("cannot read {} ({e}); run gen_inputs first", path.display())
        });

        let mut reference: Option<Matrix> = None;
        for algo in algos.iter_mut().filter(|a| a.active) {
            let (m, result) = bench::measure(&cfg, || (algo.run)(&a, &b, algo.cutoff));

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
