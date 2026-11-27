//! The algorithm variants being compared, defined in one place so that every
//! binary (benchmarks, limit search, demo) runs exactly the same set.

use crate::bigint::{BigNum, grade_school, karatsuba};
use crate::matrix::{Matrix, brute_force, divide_conquer, strassen};
use crate::sizes::{DC_CUTOFF, KARATSUBA_CUTOFF, STRASSEN_CUTOFF};

pub struct Algo<T> {
    pub name: String,
    /// Recursion cutoff: 0 = not recursive, 1 = pure textbook recursion.
    pub cutoff: usize,
    run: fn(&T, &T, usize) -> T,
}

impl<T> Algo<T> {
    pub fn new(name: &str, cutoff: usize, run: fn(&T, &T, usize) -> T) -> Self {
        Self {
            name: name.to_string(),
            cutoff,
            run,
        }
    }

    pub fn multiply(&self, a: &T, b: &T) -> T {
        (self.run)(a, b, self.cutoff)
    }
}

pub fn matrix_algos() -> Vec<Algo<Matrix>> {
    vec![
        Algo::new("Brute Force", 0, |a, b, _| brute_force::multiply(a, b)),
        Algo::new("Divide & Conquer (pure)", 1, divide_conquer::multiply),
        Algo::new("Strassen (pure)", 1, strassen::multiply),
        Algo::new(
            &format!("Divide & Conquer (cutoff {DC_CUTOFF})"),
            DC_CUTOFF,
            divide_conquer::multiply,
        ),
        Algo::new(
            &format!("Strassen (cutoff {STRASSEN_CUTOFF})"),
            STRASSEN_CUTOFF,
            strassen::multiply,
        ),
    ]
}

pub fn bigint_algos() -> Vec<Algo<BigNum>> {
    vec![
        Algo::new("Grade-School", 0, |a, b, _| grade_school::multiply(a, b)),
        Algo::new("Karatsuba (pure)", 1, karatsuba::multiply),
        Algo::new(
            &format!("Karatsuba (cutoff {KARATSUBA_CUTOFF})"),
            KARATSUBA_CUTOFF,
            karatsuba::multiply,
        ),
    ]
}
