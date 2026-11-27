//! Correctness tests for Part A: all three algorithms must give identical results.

use mult_algos::matrix::{Matrix, brute_force, divide_conquer, strassen};
use mult_algos::rng::SplitMix64;

/// Cutoffs to test: 1 = pure recursion, others = hybrid with brute-force base case.
const CUTOFFS: [usize; 4] = [1, 2, 4, 16];

#[test]
fn known_2x2_example() {
    let a = Matrix::from_vec(2, vec![1, 2, 3, 4]);
    let b = Matrix::from_vec(2, vec![5, 6, 7, 8]);
    let expected = Matrix::from_vec(2, vec![19, 22, 43, 50]);

    assert_eq!(brute_force::multiply(&a, &b), expected);
    for &cutoff in &CUTOFFS {
        assert_eq!(divide_conquer::multiply(&a, &b, cutoff), expected);
        assert_eq!(strassen::multiply(&a, &b, cutoff), expected);
    }
}

#[test]
fn multiplying_by_identity_returns_the_matrix() {
    let mut rng = SplitMix64::new(3);
    for n in [1, 4, 7, 16] {
        let a = Matrix::random(n, &mut rng);
        let i = Matrix::identity(n);
        assert_eq!(brute_force::multiply(&a, &i), a);
        assert_eq!(divide_conquer::multiply(&a, &i, 1), a);
        assert_eq!(strassen::multiply(&a, &i, 1), a);
    }
}

#[test]
fn all_algorithms_agree_on_random_matrices() {
    let mut rng = SplitMix64::new(2026);
    // Every size from 1 to 33 (odd sizes exercise padding) plus a larger power of two.
    let sizes = (1..=33).chain([64]);
    for n in sizes {
        let a = Matrix::random(n, &mut rng);
        let b = Matrix::random(n, &mut rng);
        let expected = brute_force::multiply(&a, &b);
        for &cutoff in &CUTOFFS {
            assert_eq!(
                divide_conquer::multiply(&a, &b, cutoff),
                expected,
                "D&C n={n} cutoff={cutoff}"
            );
            assert_eq!(
                strassen::multiply(&a, &b, cutoff),
                expected,
                "Strassen n={n} cutoff={cutoff}"
            );
        }
    }
}
