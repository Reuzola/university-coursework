//! Karatsuba multiplication: 3 recursive products instead of 4,
//! T(n) = 3T(n/2) + Theta(n) = Theta(n^log2(3)) ~ Theta(n^1.585).

use super::{BigNum, add, add_shifted, grade_school, sub_assign, trimmed};

/// Computes `a * b` with Karatsuba's trick. Writing `x = x1 * 10^m + x0`:
///
/// z0 = a0 * b0
/// z2 = a1 * b1
/// z1 = (a0 + a1)(b0 + b1) - z0 - z2        (= a0*b1 + a1*b0)
/// a * b = z2 * 10^(2m) + z1 * 10^m + z0
///
/// When the shorter operand has `<= cutoff` digits, grade-school multiplication
/// is used. `cutoff = 1` gives the pure textbook recursion down to single digits.
pub fn multiply(a: &BigNum, b: &BigNum, cutoff: usize) -> BigNum {
    BigNum::from_digits(multiply_digits(a.digits(), b.digits(), cutoff.max(1)))
}

fn multiply_digits(a: &[u8], b: &[u8], cutoff: usize) -> Vec<u8> {
    let (a, b) = (trimmed(a), trimmed(b));
    if a.len().min(b.len()) <= cutoff {
        return grade_school::multiply_digits(a, b);
    }

    // Split both numbers at m digits (the low halves are the first m digits).
    let m = a.len().max(b.len()) / 2;
    let (a0, a1) = a.split_at(m.min(a.len()));
    let (b0, b1) = b.split_at(m.min(b.len()));

    let z0 = multiply_digits(a0, b0, cutoff);
    let z2 = multiply_digits(a1, b1, cutoff);
    let mut z1 = multiply_digits(&add(a0, a1), &add(b0, b1), cutoff);
    sub_assign(&mut z1, &z0);
    sub_assign(&mut z1, &z2);

    let mut result = z0;
    add_shifted(&mut result, &z1, m);
    add_shifted(&mut result, &z2, 2 * m);
    result
}
