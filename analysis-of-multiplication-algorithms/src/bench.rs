//! Timing harness used by the benchmark binaries.
//!
//! For every (algorithm, input) it:
//! 1. runs the function once and **discards** that time (warm-up: page faults,
//!    allocator and cache effects), keeping its result for verification;
//! 2. groups very fast calls into batches, because one call of a tiny input
//!    is shorter than the timer resolution (about 52 ns on this ARM laptop);
//! 3. repeats the measurement several times and reports mean, min, max and
//!    standard deviation of the time **per call**.
//!
//! Only the closure passed in is timed, so input generation, file reading
//! and result checking are never included.

use std::hint::black_box;
use std::str::FromStr;
use std::time::{Duration, Instant};

pub struct Config {
    /// A timed batch should last at least this long.
    pub min_batch_time: Duration,
    /// Rough time budget for all samples of one measurement.
    pub sample_budget: Duration,
    pub min_samples: usize,
    pub max_samples: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            min_batch_time: Duration::from_millis(10),
            sample_budget: Duration::from_secs(2),
            min_samples: 3,
            max_samples: 30,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Measurement {
    /// Calls per timed batch.
    pub batch: usize,
    /// Number of timed batches (the warm-up run is not counted).
    pub samples: usize,
    pub mean_ns: f64,
    pub min_ns: f64,
    pub max_ns: f64,
    pub stddev_ns: f64,
}

/// Measures `f`, returning the timing statistics and the result of the warm-up call.
pub fn measure<T>(cfg: &Config, mut f: impl FnMut() -> T) -> (Measurement, T) {
    // 1. Warm-up run: its time is only used to plan the measurement.
    let start = Instant::now();
    let first = black_box(f());
    let warmup = start.elapsed();

    // 2. Find a batch size so that one batch lasts at least `min_batch_time`.
    let mut batch = 1;
    let mut batch_time = warmup;
    if warmup < cfg.min_batch_time {
        loop {
            let start = Instant::now();
            for _ in 0..batch {
                black_box(f());
            }
            batch_time = start.elapsed();
            if batch_time >= cfg.min_batch_time || batch >= 1 << 24 {
                break;
            }
            batch *= 2;
        }
    }

    // 3. Timed samples.
    let samples = ((cfg.sample_budget.as_secs_f64() / batch_time.as_secs_f64()) as usize)
        .clamp(cfg.min_samples, cfg.max_samples);
    let mut per_call = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        for _ in 0..batch {
            black_box(f());
        }
        per_call.push(start.elapsed().as_nanos() as f64 / batch as f64);
    }

    let mean = per_call.iter().sum::<f64>() / samples as f64;
    let var = per_call.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / samples as f64;
    let m = Measurement {
        batch,
        samples,
        mean_ns: mean,
        min_ns: per_call.iter().copied().fold(f64::INFINITY, f64::min),
        max_ns: per_call.iter().copied().fold(0.0, f64::max),
        stddev_ns: var.sqrt(),
    };
    (m, first)
}

/// Human-readable duration from nanoseconds.
pub fn fmt_ns(ns: f64) -> String {
    match ns {
        x if x < 1e3 => format!("{x:.1} ns"),
        x if x < 1e6 => format!("{:.3} us", x / 1e3),
        x if x < 1e9 => format!("{:.3} ms", x / 1e6),
        x => format!("{:.3} s", x / 1e9),
    }
}

/// Reads `--name value` from the command line, or returns `default`.
pub fn arg<T: FromStr>(name: &str, default: T) -> T {
    let args: Vec<String> = std::env::args().collect();
    match args.iter().position(|a| a == name) {
        Some(i) => args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("missing or invalid value for {name}")),
        None => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_returns_first_result_and_sane_stats() {
        let cfg = Config {
            sample_budget: Duration::from_millis(50),
            ..Config::default()
        };
        let (m, out) = measure(&cfg, || (0..1000u64).sum::<u64>());
        assert_eq!(out, 499_500);
        assert!(m.samples >= cfg.min_samples);
        assert!(m.min_ns <= m.mean_ns && m.mean_ns <= m.max_ns);
    }
}
