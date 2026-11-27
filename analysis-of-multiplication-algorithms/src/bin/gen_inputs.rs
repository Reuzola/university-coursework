//! Generates the input files shared by all algorithms.
//! Usage: cargo run --release --bin gen_inputs [-- --max-n 4096 --max-digits 1000000]

use mult_algos::bench::arg;
use mult_algos::inputs;
use mult_algos::sizes::{BIGINT_DIGITS, BIGINT_PAIRS, MATRIX_SIZES};

fn main() -> std::io::Result<()> {
    let max_n: usize = arg("--max-n", usize::MAX);
    let max_digits: usize = arg("--max-digits", usize::MAX);

    for &n in MATRIX_SIZES.iter().filter(|&&n| n <= max_n) {
        let (a, b) = inputs::generate_matrix_pair(n);
        let path = inputs::matrix_path(n);
        inputs::write_matrix_pair(&path, &a, &b)?;
        println!("wrote {}", path.display());
    }

    for &d in BIGINT_DIGITS.iter().filter(|&&d| d <= max_digits) {
        let pairs = inputs::generate_bigint_pairs(d, BIGINT_PAIRS);
        let path = inputs::bigint_path(d);
        inputs::write_bigint_pairs(&path, &pairs)?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
