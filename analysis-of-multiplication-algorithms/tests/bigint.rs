//! Correctness tests for Part B: grade-school and Karatsuba must agree,
//! and both must match a trusted reference on small inputs.

use mult_algos::bigint::{BigNum, grade_school, karatsuba};
use mult_algos::rng::SplitMix64;

/// Cutoffs to test: 1 = pure recursion, others = hybrid with grade-school base case.
const CUTOFFS: [usize; 4] = [1, 2, 4, 32];

fn big(s: &str) -> BigNum {
    s.parse().unwrap()
}

#[test]
fn known_examples() {
    let cases = [
        ("0", "12345", "0"),
        ("1", "987654321", "987654321"),
        ("12", "34", "408"),
        ("1234", "5678", "7006652"),
        ("99999", "99999", "9999800001"),
        ("1000000", "1000", "1000000000"),
        (
            "3141592653589793238462643383279502884197",
            "2718281828459045235360287471352662497757",
            "8539734222673567065463550869546574495033651792769471169863641572989199543246129",
        ),
    ];
    for (x, y, expected) in cases {
        let (x, y, expected) = (big(x), big(y), big(expected));
        assert_eq!(grade_school::multiply(&x, &y), expected, "{x} * {y}");
        for &cutoff in &CUTOFFS {
            assert_eq!(karatsuba::multiply(&x, &y, cutoff), expected, "{x} * {y}");
            assert_eq!(karatsuba::multiply(&y, &x, cutoff), expected, "{y} * {x}");
        }
    }
}

/// u128 is used here only as a trusted reference to check the results,
/// never inside the algorithms themselves.
#[test]
fn matches_builtin_u128_on_small_numbers() {
    let mut rng = SplitMix64::new(11);
    for _ in 0..2_000 {
        let x = rng.next_u64() % 1_000_000_000_000_000_000;
        let y = rng.next_u64() % 1_000_000_000_000_000_000;
        let expected = big(&(x as u128 * y as u128).to_string());
        let (bx, by) = (big(&x.to_string()), big(&y.to_string()));
        assert_eq!(grade_school::multiply(&bx, &by), expected);
        assert_eq!(karatsuba::multiply(&bx, &by, 1), expected);
    }
}

#[test]
fn algorithms_agree_on_random_numbers() {
    let mut rng = SplitMix64::new(2026);
    for len_a in (1..=40).chain([100, 257, 1000]) {
        // Equal lengths and clearly different lengths.
        for len_b in [len_a, len_a / 3 + 1, len_a * 2 + 1] {
            let a = BigNum::random(len_a, &mut rng);
            let b = BigNum::random(len_b, &mut rng);
            let expected = grade_school::multiply(&a, &b);
            for &cutoff in &CUTOFFS {
                assert_eq!(
                    karatsuba::multiply(&a, &b, cutoff),
                    expected,
                    "len_a={len_a} len_b={len_b} cutoff={cutoff}"
                );
            }
        }
    }
}
