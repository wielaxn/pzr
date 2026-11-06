//! Median, minimum and maximum of repeated measurements.

#[derive(Clone, Copy, Debug)]
pub struct Stats {
	pub median: f64,
	pub min: f64,
	pub max: f64,
}

pub fn stats(mut samples: Vec<f64>) -> Stats {
	samples.sort_by(f64::total_cmp);
	Stats {
		median: samples[samples.len() / 2],
		min: samples[0],
		max: samples[samples.len() - 1],
	}
}

/// Runs `measure` once untimed to warm up, then `repeats` times, and summarises the results.
pub fn repeat_ns(repeats: usize, mut measure: impl FnMut() -> f64) -> Stats {
	measure();
	stats((0..repeats).map(|_| measure()).collect())
}

/// The one-minute load average, or 0 when it cannot be read.
pub fn load_average() -> f64 {
	std::fs::read_to_string("/proc/loadavg")
		.ok()
		.and_then(|text| text.split_whitespace().next().and_then(|v| v.parse().ok()))
		.unwrap_or(0.0)
}
