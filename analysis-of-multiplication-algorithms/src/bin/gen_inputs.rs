//! Generates the input files shared by all algorithms.
//! Usage: cargo run --release --bin gen_inputs [-- --max-n 4096 --max-digits 1000000]

use mult_algos::bench::arg;
use mult_algos::bigint::BigNum;
use mult_algos::inputs;
use mult_algos::matrix::Matrix;
use mult_algos::rng::SplitMix64;
use mult_algos::sizes::{BIGINT_DIGITS, BIGINT_PAIRS, MATRIX_SIZES, SEED};

fn main() -> std::io::Result<()> {
    let max_n: usize = arg("--max-n", usize::MAX);
    let max_digits: usize = arg("--max-digits", usize::MAX);

    for &n in MATRIX_SIZES.iter().filter(|&&n| n <= max_n) {
        // A separate seed per size: adding a size later never changes the others.
        let mut rng = SplitMix64::new(SEED ^ (n as u64));
        let a = Matrix::random(n, &mut rng);
        let b = Matrix::random(n, &mut rng);
        let path = inputs::matrix_path(n);
        inputs::write_matrix_pair(&path, &a, &b)?;
        println!("wrote {}", path.display());
    }

    for &d in BIGINT_DIGITS.iter().filter(|&&d| d <= max_digits) {
        let mut rng = SplitMix64::new(SEED ^ ((d as u64) << 32));
        let pairs: Vec<_> = (0..BIGINT_PAIRS)
            .map(|_| (BigNum::random(d, &mut rng), BigNum::random(d, &mut rng)))
            .collect();
        let path = inputs::bigint_path(d);
        inputs::write_bigint_pairs(&path, &pairs)?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
