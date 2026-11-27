//! Finds a good recursion cutoff for the hybrid algorithms by timing them
//! with several cutoffs on one fixed input. Pure recursion pays for a
//! function call and small allocations at every tiny sub-problem; switching
//! to the simple algorithm below the cutoff removes that overhead.
//!
//! Usage: cargo run --release --bin tune_cutoff [-- --n 1024 --digits 20000]
//! Writes results/cutoff_matrix.csv and results/cutoff_bigint.csv.

use mult_algos::bench::{self, Config, Measurement, arg, fmt_ns};
use mult_algos::bigint::{BigNum, grade_school, karatsuba};
use mult_algos::inputs;
use mult_algos::matrix::{Matrix, brute_force, divide_conquer, strassen};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};

const MATRIX_CUTOFFS: [usize; 7] = [8, 16, 32, 64, 128, 256, 512];
const KARATSUBA_CUTOFFS: [usize; 9] = [2, 4, 8, 16, 32, 64, 128, 256, 512];

type MatrixFn = fn(&Matrix, &Matrix, usize) -> Matrix;

fn main() -> io::Result<()> {
    let n: usize = arg("--n", 1024);
    let digits: usize = arg("--digits", 20_000);
    let cfg = Config::default();
    fs::create_dir_all("results")?;

    // ---- Part A ----
    println!("Part A: {n} x {n} matrices");
    let (a, b) = inputs::generate_matrix_pair(n);
    let mut csv = BufWriter::new(File::create("results/cutoff_matrix.csv")?);
    writeln!(csv, "algorithm,cutoff,n,mean_ns,stddev_ns")?;

    let (m, reference) = bench::measure(&cfg, || brute_force::multiply(&a, &b));
    report(&mut csv, "Brute Force", 0, n, &m)?;
    let recursive: [(&str, MatrixFn); 2] = [
        ("Divide & Conquer", divide_conquer::multiply),
        ("Strassen", strassen::multiply),
    ];
    for (name, f) in recursive {
        let mut best = (0, f64::INFINITY);
        for cutoff in MATRIX_CUTOFFS.into_iter().filter(|&c| c < n) {
            let (m, result) = bench::measure(&cfg, || f(&a, &b, cutoff));
            assert_eq!(result, reference, "{name} cutoff {cutoff} is wrong");
            report(&mut csv, name, cutoff, n, &m)?;
            if m.mean_ns < best.1 {
                best = (cutoff, m.mean_ns);
            }
        }
        println!("  => best cutoff for {name}: {}\n", best.0);
    }

    // ---- Part B ----
    println!("Part B: {digits}-digit numbers");
    let (x, y) = inputs::generate_bigint_pairs(digits, 1).remove(0);
    let mut csv = BufWriter::new(File::create("results/cutoff_bigint.csv")?);
    writeln!(csv, "algorithm,cutoff,digits,mean_ns,stddev_ns")?;

    let (m, reference): (_, BigNum) = bench::measure(&cfg, || grade_school::multiply(&x, &y));
    report(&mut csv, "Grade-School", 0, digits, &m)?;
    let mut best = (0, f64::INFINITY);
    for cutoff in KARATSUBA_CUTOFFS {
        let (m, result) = bench::measure(&cfg, || karatsuba::multiply(&x, &y, cutoff));
        assert_eq!(result, reference, "Karatsuba cutoff {cutoff} is wrong");
        report(&mut csv, "Karatsuba", cutoff, digits, &m)?;
        if m.mean_ns < best.1 {
            best = (cutoff, m.mean_ns);
        }
    }
    println!("  => best cutoff for Karatsuba: {}", best.0);
    println!("results written to results/cutoff_matrix.csv and results/cutoff_bigint.csv");
    Ok(())
}

fn report(
    csv: &mut impl Write,
    name: &str,
    cutoff: usize,
    size: usize,
    m: &Measurement,
) -> io::Result<()> {
    println!(
        "  {name:<18} cutoff {cutoff:>4} | mean {:>12} | sd {:>11}",
        fmt_ns(m.mean_ns),
        fmt_ns(m.stddev_ns)
    );
    writeln!(
        csv,
        "{name},{cutoff},{size},{:.1},{:.1}",
        m.mean_ns, m.stddev_ns
    )?;
    csv.flush()
}
