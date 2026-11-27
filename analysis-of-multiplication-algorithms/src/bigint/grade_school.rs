//! Grade-school (long) multiplication: Theta(n * m) digit operations.

use super::{BigNum, trim};

/// Computes `a * b` exactly the way it is done by hand.
pub fn multiply(a: &BigNum, b: &BigNum) -> BigNum {
    BigNum::from_digits(multiply_digits(a.digits(), b.digits()))
}

/// Long multiplication on little-endian digit slices.
/// For every digit `a[i]`, the whole of `b` is multiplied by it (with a carry)
/// and the partial product is added into the result shifted by `i` places.
pub(crate) fn multiply_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &a_i) in a.iter().enumerate() {
        let mut carry: u32 = 0;
        for (j, &b_j) in b.iter().enumerate() {
            let cur = result[i + j] as u32 + a_i as u32 * b_j as u32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        // Position i + b.len() has not been written by any earlier row yet.
        result[i + b.len()] = carry as u8;
    }
    trim(&mut result);
    result
}
