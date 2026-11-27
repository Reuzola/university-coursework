//! Naive divide-and-conquer matrix multiplication: 8 recursive products,
//! T(n) = 8T(n/2) + Theta(n^2) = Theta(n^3).

use super::{Matrix, brute_force};

/// Computes `C = A * B` by splitting both matrices into quadrants:
///
/// C11 = A11*B11 + A12*B21     C12 = A11*B12 + A12*B22
/// C21 = A21*B11 + A22*B21     C22 = A21*B12 + A22*B22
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

    let mut c11 = multiply(&a11, &b11, cutoff);
    c11 += &multiply(&a12, &b21, cutoff);
    let mut c12 = multiply(&a11, &b12, cutoff);
    c12 += &multiply(&a12, &b22, cutoff);
    let mut c21 = multiply(&a21, &b11, cutoff);
    c21 += &multiply(&a22, &b21, cutoff);
    let mut c22 = multiply(&a21, &b12, cutoff);
    c22 += &multiply(&a22, &b22, cutoff);

    Matrix::join(&c11, &c12, &c21, &c22)
}
