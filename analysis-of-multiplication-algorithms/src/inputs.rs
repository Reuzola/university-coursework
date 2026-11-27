//! Reading and writing the input files, so every algorithm is run on the
//! exact same data (and the data can be inspected or regenerated).
//!
//! - Matrix file: first line `n`, then the `n` rows of A, then the `n` rows of B.
//! - Big-integer file: first line `k` (number of pairs), then `2k` lines,
//!   each a decimal number written most-significant digit first.

use crate::bigint::BigNum;
use crate::matrix::Matrix;
use crate::rng::SplitMix64;
use crate::sizes::SEED;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

pub const MATRIX_DIR: &str = "data/matrix";
pub const BIGINT_DIR: &str = "data/bigint";

/// The matrix pair for size `n`. Each size has its own seed, so adding a
/// size never changes the others, and the same `n` always gives the same data.
pub fn generate_matrix_pair(n: usize) -> (Matrix, Matrix) {
    let mut rng = SplitMix64::new(SEED ^ (n as u64));
    let a = Matrix::random(n, &mut rng);
    let b = Matrix::random(n, &mut rng);
    (a, b)
}

/// `k` random pairs of `digits`-digit numbers (deterministic per digit count).
pub fn generate_bigint_pairs(digits: usize, k: usize) -> Vec<(BigNum, BigNum)> {
    let mut rng = SplitMix64::new(SEED ^ ((digits as u64) << 32));
    (0..k)
        .map(|_| {
            let x = BigNum::random(digits, &mut rng);
            let y = BigNum::random(digits, &mut rng);
            (x, y)
        })
        .collect()
}

pub fn matrix_path(n: usize) -> PathBuf {
    Path::new(MATRIX_DIR).join(format!("n{n}.txt"))
}

pub fn bigint_path(digits: usize) -> PathBuf {
    Path::new(BIGINT_DIR).join(format!("d{digits}.txt"))
}

pub fn write_matrix_pair(path: &Path, a: &Matrix, b: &Matrix) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut w = BufWriter::new(fs::File::create(path)?);
    writeln!(w, "{}", a.n())?;
    for m in [a, b] {
        for i in 0..m.n() {
            let row: Vec<String> = m.row(i).iter().map(|x| x.to_string()).collect();
            writeln!(w, "{}", row.join(" "))?;
        }
    }
    w.flush()
}

pub fn read_matrix_pair(path: &Path) -> io::Result<(Matrix, Matrix)> {
    let text = fs::read_to_string(path)?;
    let mut tokens = text.split_ascii_whitespace();
    let n: usize = parse(tokens.next(), path)?;
    let mut read = || -> io::Result<Matrix> {
        let data = (0..n * n)
            .map(|_| parse(tokens.next(), path))
            .collect::<io::Result<Vec<i64>>>()?;
        Ok(Matrix::from_vec(n, data))
    };
    let a = read()?;
    let b = read()?;
    Ok((a, b))
}

pub fn write_bigint_pairs(path: &Path, pairs: &[(BigNum, BigNum)]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut w = BufWriter::new(fs::File::create(path)?);
    writeln!(w, "{}", pairs.len())?;
    for (x, y) in pairs {
        writeln!(w, "{x}")?;
        writeln!(w, "{y}")?;
    }
    w.flush()
}

pub fn read_bigint_pairs(path: &Path) -> io::Result<Vec<(BigNum, BigNum)>> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let k: usize = parse(lines.next(), path)?;
    (0..k)
        .map(|_| Ok((parse(lines.next(), path)?, parse(lines.next(), path)?)))
        .collect()
}

fn parse<T: std::str::FromStr>(token: Option<&str>, path: &Path) -> io::Result<T> {
    token.and_then(|t| t.parse().ok()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("malformed input file {}", path.display()),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_file_round_trip() {
        let mut rng = SplitMix64::new(1);
        let (a, b) = (Matrix::random(7, &mut rng), Matrix::random(7, &mut rng));
        let path = std::env::temp_dir().join("mult_algos_matrix_test.txt");
        write_matrix_pair(&path, &a, &b).unwrap();
        assert_eq!(read_matrix_pair(&path).unwrap(), (a, b));
    }

    #[test]
    fn bigint_file_round_trip() {
        let mut rng = SplitMix64::new(2);
        let pairs = vec![
            (BigNum::random(30, &mut rng), BigNum::random(30, &mut rng)),
            (BigNum::random(5, &mut rng), BigNum::random(5, &mut rng)),
        ];
        let path = std::env::temp_dir().join("mult_algos_bigint_test.txt");
        write_bigint_pairs(&path, &pairs).unwrap();
        assert_eq!(read_bigint_pairs(&path).unwrap(), pairs);
    }
}
