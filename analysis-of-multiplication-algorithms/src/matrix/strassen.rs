//! Strassen's matrix multiplication: 7 recursive products,
//! T(n) = 7T(n/2) + Theta(n^2) = Theta(n^log2(7)) ~ Theta(n^2.807).

use super::{Matrix, brute_force};

/// Computes `C = A * B` with Strassen's seven products:
///
/// M1 = (A11 + A22)(B11 + B22)      C11 = M1 + M4 - M5 + M7
/// M2 = (A21 + A22) B11             C12 = M3 + M5
/// M3 = A11 (B12 - B22)             C21 = M2 + M4
/// M4 = A22 (B21 - B11)             C22 = M1 - M2 + M3 + M6
/// M5 = (A11 + A12) B22
/// M6 = (A21 - A11)(B11 + B12)
/// M7 = (A12 - A22)(B21 + B22)
///
/// Sub-problems of size `<= cutoff` are solved with brute force.
/// `cutoff = 1` gives the pure textbook algorithm (recursion down to 1x1).
/// An odd size is padded with one zero row/column before splitting, so any `n` works.
pub fn multiply(a: &Matrix, b: &Matrix, cutoff: usize) -> Matrix {
    assert_eq!(a.n(), b.n(), "matrices must have the same size");
    let n = a.n();
    if n <= cutoff.max(1) {
        return brute_force::multiply(a, b);
    }
    if n % 2 == 1 {
        return multiply(&a.padded(n + 1), &b.padded(n + 1), cutoff).cropped(n);
    }

    let [a11, a12, a21, a22] = a.split();
    let [b11, b12, b21, b22] = b.split();

    let m1 = multiply(&(&a11 + &a22), &(&b11 + &b22), cutoff);
    let m2 = multiply(&(&a21 + &a22), &b11, cutoff);
    let m3 = multiply(&a11, &(&b12 - &b22), cutoff);
    let m4 = multiply(&a22, &(&b21 - &b11), cutoff);
    let m5 = multiply(&(&a11 + &a12), &b22, cutoff);
    let m6 = multiply(&(&a21 - &a11), &(&b11 + &b12), cutoff);
    let m7 = multiply(&(&a12 - &a22), &(&b21 + &b22), cutoff);

    let mut c11 = &m1 + &m4;
    c11 -= &m5;
    c11 += &m7;
    let c12 = &m3 + &m5;
    let c21 = &m2 + &m4;
    let mut c22 = &m1 - &m2;
    c22 += &m3;
    c22 += &m6;

    Matrix::join(&c11, &c12, &c21, &c22)
}
