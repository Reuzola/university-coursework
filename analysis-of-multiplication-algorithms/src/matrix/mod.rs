//! Part A: square matrix type shared by all three matrix multiplication algorithms.

pub mod brute_force;
pub mod divide_conquer;
pub mod strassen;

use crate::rng::SplitMix64;
use std::ops::{Add, AddAssign, Index, IndexMut, Sub, SubAssign};

/// An `n x n` matrix of `i64`, stored row-major in one contiguous `Vec`.
/// Integers (instead of floats) keep every result exact, so the outputs of
/// the three algorithms can be compared with `==`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    n: usize,
    data: Vec<i64>,
}

impl Matrix {
    pub fn zeros(n: usize) -> Self {
        Self {
            n,
            data: vec![0; n * n],
        }
    }

    pub fn from_vec(n: usize, data: Vec<i64>) -> Self {
        assert_eq!(data.len(), n * n, "data length must be n * n");
        Self { n, data }
    }

    /// Random matrix with entries in `-9..=9`.
    pub fn random(n: usize, rng: &mut SplitMix64) -> Self {
        let data = (0..n * n).map(|_| rng.range_i64(-9, 9)).collect();
        Self { n, data }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n);
        for i in 0..n {
            m[(i, i)] = 1;
        }
        m
    }

    pub fn n(&self) -> usize {
        self.n
    }

    pub fn data(&self) -> &[i64] {
        &self.data
    }

    pub fn row(&self, i: usize) -> &[i64] {
        &self.data[i * self.n..(i + 1) * self.n]
    }

    pub fn row_mut(&mut self, i: usize) -> &mut [i64] {
        &mut self.data[i * self.n..(i + 1) * self.n]
    }

    /// Splits an even-sized matrix into its quadrants `[X11, X12, X21, X22]`.
    pub(crate) fn split(&self) -> [Matrix; 4] {
        assert_eq!(self.n % 2, 0, "split requires an even size");
        let h = self.n / 2;
        let mut q: [Matrix; 4] = std::array::from_fn(|_| Matrix::zeros(h));
        for i in 0..h {
            let top = self.row(i);
            let bottom = self.row(i + h);
            q[0].row_mut(i).copy_from_slice(&top[..h]);
            q[1].row_mut(i).copy_from_slice(&top[h..]);
            q[2].row_mut(i).copy_from_slice(&bottom[..h]);
            q[3].row_mut(i).copy_from_slice(&bottom[h..]);
        }
        q
    }

    /// Joins four equal-sized quadrants back into one matrix.
    pub(crate) fn join(c11: &Matrix, c12: &Matrix, c21: &Matrix, c22: &Matrix) -> Matrix {
        let h = c11.n;
        let mut c = Matrix::zeros(2 * h);
        for i in 0..h {
            c.row_mut(i)[..h].copy_from_slice(c11.row(i));
            c.row_mut(i)[h..].copy_from_slice(c12.row(i));
            c.row_mut(i + h)[..h].copy_from_slice(c21.row(i));
            c.row_mut(i + h)[h..].copy_from_slice(c22.row(i));
        }
        c
    }

    /// Copies the matrix into the top-left corner of an `m x m` zero matrix.
    pub(crate) fn padded(&self, m: usize) -> Matrix {
        let mut p = Matrix::zeros(m);
        for i in 0..self.n {
            p.row_mut(i)[..self.n].copy_from_slice(self.row(i));
        }
        p
    }

    /// Returns the top-left `m x m` block.
    pub(crate) fn cropped(&self, m: usize) -> Matrix {
        let mut c = Matrix::zeros(m);
        for i in 0..m {
            c.row_mut(i).copy_from_slice(&self.row(i)[..m]);
        }
        c
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = i64;
    fn index(&self, (i, j): (usize, usize)) -> &i64 {
        &self.data[i * self.n + j]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut i64 {
        &mut self.data[i * self.n + j]
    }
}

impl Add for &Matrix {
    type Output = Matrix;
    fn add(self, rhs: &Matrix) -> Matrix {
        assert_eq!(self.n, rhs.n);
        let data = self
            .data
            .iter()
            .zip(&rhs.data)
            .map(|(x, y)| x + y)
            .collect();
        Matrix { n: self.n, data }
    }
}

impl Sub for &Matrix {
    type Output = Matrix;
    fn sub(self, rhs: &Matrix) -> Matrix {
        assert_eq!(self.n, rhs.n);
        let data = self
            .data
            .iter()
            .zip(&rhs.data)
            .map(|(x, y)| x - y)
            .collect();
        Matrix { n: self.n, data }
    }
}

impl AddAssign<&Matrix> for Matrix {
    fn add_assign(&mut self, rhs: &Matrix) {
        assert_eq!(self.n, rhs.n);
        self.data
            .iter_mut()
            .zip(&rhs.data)
            .for_each(|(x, y)| *x += y);
    }
}

impl SubAssign<&Matrix> for Matrix {
    fn sub_assign(&mut self, rhs: &Matrix) {
        assert_eq!(self.n, rhs.n);
        self.data
            .iter_mut()
            .zip(&rhs.data)
            .for_each(|(x, y)| *x -= y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_then_join_is_identity() {
        let m = Matrix::random(8, &mut SplitMix64::new(1));
        let [a, b, c, d] = m.split();
        assert_eq!(Matrix::join(&a, &b, &c, &d), m);
    }

    #[test]
    fn pad_then_crop_is_identity() {
        let m = Matrix::random(5, &mut SplitMix64::new(2));
        assert_eq!(m.padded(8).cropped(5), m);
    }
}
