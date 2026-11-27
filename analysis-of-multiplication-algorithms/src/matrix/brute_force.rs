//! Brute-force (definition-based) matrix multiplication: Theta(n^3).

use super::Matrix;

/// Computes `C = A * B` straight from the definition `c[i][j] = sum_k a[i][k] * b[k][j]`.
/// The loops run in `i-k-j` order instead of `i-j-k`. The same n^3
/// multiplications are done, but the innermost loop walks rows of `B` and
/// `C` contiguously in memory, which is far friendlier to the CPU cache.
pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    assert_eq!(a.n(), b.n(), "matrices must have the same size");
    let n = a.n();
    let mut c = Matrix::zeros(n);
    for i in 0..n {
        for k in 0..n {
            let a_ik = a[(i, k)];
            let b_row = b.row(k);
            let c_row = c.row_mut(i);
            for (c_ij, &b_kj) in c_row.iter_mut().zip(b_row) {
                *c_ij += a_ik * b_kj;
            }
        }
    }
    c
}
