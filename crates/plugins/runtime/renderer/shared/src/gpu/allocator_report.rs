//! The video memory the renderer holds, written to a file while a run goes on, for the memory probe (`tools/perf/mem_probe.py`).
//!
//! Off unless the environment variable `PZR_GPU_REPORT` names a file: then a thread of the process asks the device's allocator twice a second what it
//! holds and writes one JSON line each time: the bytes in use and reserved, and the biggest groups of allocations by their label. Without the
//! variable nothing starts and nothing is read after the first look at the environment.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const REPORT_VARIABLE: &str = "PZR_GPU_REPORT";
const REPORT_EVERY: Duration = Duration::from_millis(500);
const GROUPS_PER_LINE: usize = 16;
const UNLABELLED: &str = "(no label)";

/// The devices that started a report so far; the first writes to the named file, the next to the name with its number added.
static DEVICES_REPORTED: AtomicUsize = AtomicUsize::new(0);

/// Starts the report of `device` when the environment asks for one.
pub fn start_if_asked(device: &wgpu::Device) {
	// pzr:ext D360 the renderer's video memory can be written to a file while a run goes on, where the stock has no such log; off unless PZR_GPU_REPORT names the file
	let Some(path) = std::env::var_os(REPORT_VARIABLE) else {
		return;
	};
	let number = DEVICES_REPORTED.fetch_add(1, Ordering::Relaxed);
	let mut name = path.to_string_lossy().into_owned();
	if number > 0 {
		name = format!("{name}.{number}");
	}
	let Ok(file) = File::create(&name) else {
		return;
	};
	let device = device.clone();
	let _ = std::thread::Builder::new()
		.name("gpu-report".to_owned())
		.spawn(move || write_lines(&device, number, BufWriter::new(file)));
}

fn write_lines(
	device: &wgpu::Device,
	number: usize,
	mut out: BufWriter<File>,
) {
	let start = Instant::now();
	loop {
		let Some(report) = device.generate_allocator_report() else {
			return;
		};
		let line = serde_json::json!({
			"t_ms": start.elapsed().as_millis() as u64,
			"device": number,
			"allocated": report.total_allocated_bytes,
			"reserved": report.total_reserved_bytes,
			"groups": groups_by_label(&report),
		});
		if writeln!(out, "{line}").and_then(|()| out.flush()).is_err() {
			return;
		}
		std::thread::sleep(REPORT_EVERY);
	}
}

/// The allocations added up by label, the biggest first: `[{label, bytes, count}]`.
fn groups_by_label(report: &wgpu::AllocatorReport) -> Vec<serde_json::Value> {
	let mut by_label: HashMap<&str, (u64, u64)> = HashMap::new();
	for allocation in &report.allocations {
		let label = if allocation.name.is_empty() {
			UNLABELLED
		} else {
			allocation.name.as_str()
		};
		let entry = by_label.entry(label).or_default();
		entry.0 += allocation.size;
		entry.1 += 1;
	}
	let mut groups: Vec<_> = by_label.into_iter().collect();
	groups.sort_by_key(|a| std::cmp::Reverse(a.1.0));
	groups.truncate(GROUPS_PER_LINE);
	groups
		.into_iter()
		.map(
			|(label, (bytes, count))| serde_json::json!({"label": label, "bytes": bytes, "count": count}),
		)
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn allocation(
		name: &str,
		size: u64,
	) -> wgpu::wgt::AllocationReport {
		wgpu::wgt::AllocationReport {
			name: name.to_owned(),
			offset: 0,
			size,
		}
	}

	#[test]
	fn allocations_are_added_up_by_label_biggest_first() {
		let report = wgpu::AllocatorReport {
			allocations: vec![
				allocation("atlas", 100),
				allocation("", 5),
				allocation("canvas", 30),
				allocation("canvas", 40),
			],
			blocks: Vec::new(),
			total_allocated_bytes: 175,
			total_reserved_bytes: 256,
		};

		let groups = groups_by_label(&report);

		let labels: Vec<&str> = groups.iter().map(|g| g["label"].as_str().unwrap()).collect();
		assert_eq!(labels, ["atlas", "canvas", UNLABELLED]);
		assert_eq!(groups[1]["bytes"], 70);
		assert_eq!(groups[1]["count"], 2);
	}
}
