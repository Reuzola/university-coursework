//! Experiment parameters shared by the input generator and the benchmarks.

/// Base seed for all generated inputs.
pub const SEED: u64 = 0x00C5_E311_2026;

/// Matrix sizes: powers of two plus the points halfway between them (3 * 2^k).
pub const MATRIX_SIZES: [usize; 20] = [
    4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096,
];

/// Digit counts for Part B.
pub const BIGINT_DIGITS: [usize; 16] = [
    10, 20, 50, 100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000, 200_000,
    500_000, 1_000_000,
];

/// Random pairs generated for every digit count.
pub const BIGINT_PAIRS: usize = 5;

/// Recursion cutoffs of the hybrid variants (chosen with `tune_cutoff`).
pub const DC_CUTOFF: usize = 64;
pub const STRASSEN_CUTOFF: usize = 64;
pub const KARATSUBA_CUTOFF: usize = 32;
