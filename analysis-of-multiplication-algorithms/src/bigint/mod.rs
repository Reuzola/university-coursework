//! Part B: arbitrary-length non-negative integers stored as decimal digits.

pub mod grade_school;
pub mod karatsuba;

use crate::rng::SplitMix64;
use std::fmt;
use std::str::FromStr;

/// A non-negative integer stored as base-10 digits, **least significant digit first**.
/// Example: 1234 is stored as `[4, 3, 2, 1]`. Zero is the empty vector, and
/// there are never leading zeros, so `digits.len()` is the number of digits.
/// No built-in integer multiplication is ever applied to the whole number;
/// the algorithms only multiply single digits (0..=9) at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigNum {
    digits: Vec<u8>,
}

impl BigNum {
    pub fn zero() -> Self {
        Self { digits: Vec::new() }
    }

    /// Builds a number from little-endian digits, removing leading zeros.
    pub fn from_digits(mut digits: Vec<u8>) -> Self {
        assert!(digits.iter().all(|&d| d <= 9), "digits must be 0..=9");
        trim(&mut digits);
        Self { digits }
    }

    /// Random number with exactly `len` digits (the leading digit is never 0).
    pub fn random(len: usize, rng: &mut SplitMix64) -> Self {
        let mut digits: Vec<u8> = (0..len).map(|_| rng.range_i64(0, 9) as u8).collect();
        if let Some(last) = digits.last_mut() {
            *last = rng.range_i64(1, 9) as u8;
        }
        Self { digits }
    }

    pub fn digits(&self) -> &[u8] {
        &self.digits
    }

    /// Number of decimal digits (0 for zero).
    pub fn num_digits(&self) -> usize {
        self.digits.len()
    }

    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }
}

impl fmt::Display for BigNum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.digits.is_empty() {
            return write!(f, "0");
        }
        let s: String = self
            .digits
            .iter()
            .rev()
            .map(|&d| (b'0' + d) as char)
            .collect();
        write!(f, "{s}")
    }
}

impl FromStr for BigNum {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("not a non-negative decimal integer: {s:?}"));
        }
        Ok(Self::from_digits(
            s.bytes().rev().map(|b| b - b'0').collect(),
        ))
    }
}

// ---- digit-slice helpers shared by both algorithms ----

/// Removes leading zeros (which sit at the end of a little-endian vector).
pub(crate) fn trim(v: &mut Vec<u8>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}

/// Returns `a` with its leading zeros ignored.
pub(crate) fn trimmed(a: &[u8]) -> &[u8] {
    let len = a.iter().rposition(|&d| d != 0).map_or(0, |i| i + 1);
    &a[..len]
}

/// Digit-wise addition with carry: returns `a + b`.
pub(crate) fn add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0;
    for (i, &d) in long.iter().enumerate() {
        let s = d + short.get(i).copied().unwrap_or(0) + carry;
        out.push(s % 10);
        carry = s / 10;
    }
    if carry > 0 {
        out.push(carry);
    }
    out
}

/// Digit-wise subtraction with borrow: `a -= b`. Requires `a >= b`.
pub(crate) fn sub_assign(a: &mut Vec<u8>, b: &[u8]) {
    assert!(a.len() >= b.len(), "sub_assign requires a >= b");
    let mut borrow = 0;
    for (i, d) in a.iter_mut().enumerate() {
        if i >= b.len() && borrow == 0 {
            break;
        }
        let sub = b.get(i).copied().unwrap_or(0) + borrow;
        if *d >= sub {
            *d -= sub;
            borrow = 0;
        } else {
            *d = *d + 10 - sub;
            borrow = 1;
        }
    }
    assert_eq!(borrow, 0, "sub_assign requires a >= b");
    trim(a);
}

/// Adds `x * 10^shift` into `acc` in place (a shifted addition).
pub(crate) fn add_shifted(acc: &mut Vec<u8>, x: &[u8], shift: usize) {
    if acc.len() < shift + x.len() {
        acc.resize(shift + x.len(), 0);
    }
    let mut carry = 0;
    let mut i = shift;
    for &d in x {
        let s = acc[i] + d + carry;
        acc[i] = s % 10;
        carry = s / 10;
        i += 1;
    }
    while carry > 0 {
        if i == acc.len() {
            acc.push(0);
        }
        let s = acc[i] + carry;
        acc[i] = s % 10;
        carry = s / 10;
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_display_round_trip() {
        for s in ["0", "7", "10", "1234567890123456789012345678901234567890"] {
            assert_eq!(s.parse::<BigNum>().unwrap().to_string(), s);
        }
        assert_eq!("000123".parse::<BigNum>().unwrap().to_string(), "123");
        assert!("12a3".parse::<BigNum>().is_err());
    }

    #[test]
    fn random_has_exact_length() {
        let mut rng = SplitMix64::new(5);
        for len in [1, 2, 10, 500] {
            assert_eq!(BigNum::random(len, &mut rng).num_digits(), len);
        }
    }

    #[test]
    fn helpers_add_and_subtract() {
        let n = |s: &str| s.parse::<BigNum>().unwrap().digits;
        assert_eq!(add(&n("999"), &n("1")), n("1000"));
        let mut x = n("1000");
        sub_assign(&mut x, &n("1"));
        assert_eq!(x, n("999"));
        let mut acc = n("5");
        add_shifted(&mut acc, &n("99"), 2);
        assert_eq!(acc, n("9905"));
    }
}
