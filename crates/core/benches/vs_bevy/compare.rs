//! Tables that put the two schedulers side by side: one row per workload, p50 and the tail of each, and the ratio of the p50s.

use crate::stats::{Summary, load_average, quick, show};

/// The header of a group, with the load of the machine at its start.
pub fn header(title: &str) {
	println!();
	println!("### {title}");
	println!(
		"(load average at start: {}; mode: {})",
		load_average(),
		if quick() {
			"quick"
		} else {
			"full"
		}
	);
	println!();
	println!(
		"| workload | pz-entities p50 | bevy_ecs p50 | bevy / pz | pz p99 | bevy p99 | pz p99.9 | bevy p99.9 | samples pz / bevy |"
	);
	println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|");
}

/// One row; `ratio` above 1 means bevy_ecs takes longer.
pub fn row(
	label: &str,
	ours: &Summary,
	bevy: &Summary,
) {
	println!(
		"| {label} | {} | {} | {:.2} | {} | {} | {} | {} | {} / {} |",
		show(ours.p50),
		show(bevy.p50),
		bevy.p50 / ours.p50,
		show(ours.p99),
		show(bevy.p99),
		show(ours.p999),
		show(bevy.p999),
		ours.n,
		bevy.n
	);
}

/// A row of two single numbers (a difference of two medians, for instance), in nanoseconds.
pub fn delta_row(
	label: &str,
	ours_ns: f64,
	bevy_ns: f64,
) {
	println!(
		"| {label} | {} | {} | {:.2} | - | - | - | - | - |",
		show(ours_ns),
		show(bevy_ns),
		bevy_ns / ours_ns
	);
}
