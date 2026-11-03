//! Timing harness: median of several runs, each run a number of ticks on a fresh state.

use std::hint::black_box;
use std::time::Instant;

/// Nanoseconds per tick (or per operation) across runs.
#[derive(Clone, Copy, Debug)]
pub struct Stat {
    pub median: f64,
    pub min: f64,
    pub max: f64,
}

/// Runs `runs` times: build a state with `setup` (untimed), run 5 untimed warm-up ticks, then time `ticks`
/// ticks and record the mean per tick for that run.
pub fn measure<S>(
    runs: usize,
    ticks: u32,
    mut setup: impl FnMut() -> S,
    mut tick: impl FnMut(&mut S, u32),
) -> Stat {
    assert!(runs >= 7, "the spike's rule is at least 7 runs");
    let mut samples = Vec::with_capacity(runs);
    for _ in 0..runs {
        let mut state = setup();
        for t in 0..5 {
            tick(&mut state, t);
        }
        let start = Instant::now();
        for t in 0..ticks {
            tick(&mut state, 5 + t);
        }
        let elapsed = start.elapsed().as_nanos() as f64;
        black_box(&state);
        samples.push(elapsed / f64::from(ticks));
    }
    samples.sort_by(f64::total_cmp);
    Stat {
        median: samples[samples.len() / 2],
        min: samples[0],
        max: samples[samples.len() - 1],
    }
}

/// Like `measure`, but sleeps 20 ms before every tick (untimed) and times each tick alone: 30 ticks per run.
pub fn measure_cold<S>(mut setup: impl FnMut() -> S, mut tick: impl FnMut(&mut S)) -> Stat {
    let mut samples = Vec::new();
    for _ in 0..RUNS_COLD {
        let mut state = setup();
        let mut total = 0.0;
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let start = Instant::now();
            tick(&mut state);
            total += start.elapsed().as_nanos() as f64;
        }
        black_box(&state);
        samples.push(total / 30.0);
    }
    samples.sort_by(f64::total_cmp);
    Stat {
        median: samples[samples.len() / 2],
        min: samples[0],
        max: samples[samples.len() - 1],
    }
}

const RUNS_COLD: usize = 7;

/// A markdown table printed row by row.
pub struct Table {
    divisor: f64,
}

impl Table {
    /// Prints the heading. `divisor` converts nanoseconds to `unit`.
    pub fn new(title: &str, unit: &'static str, divisor: f64) -> Self {
        println!("\n### {title}\n");
        println!("| case | median {unit} | min | max | note |");
        println!("|---|---:|---:|---:|---|");
        Self { divisor }
    }

    /// Prints one row.
    pub fn row(&self, case: &str, s: Stat, note: &str) {
        println!(
            "| {case} | {:.2} | {:.2} | {:.2} | {note} |",
            s.median / self.divisor,
            s.min / self.divisor,
            s.max / self.divisor
        );
    }
}
