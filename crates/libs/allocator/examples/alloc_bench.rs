//! Allocation-heavy micro benchmarks, one JSON line per pattern, for comparing the allocators of `docs/performance/allocators.md`.
//! Build one binary per feature and run each: `cargo run --release -p pz-allocator --example alloc_bench [--features jemalloc]`.
//! Each pattern is a few rounds of the work (so a run lasts about a second), runs `REPEATS` times and reports the fastest and the median, in milliseconds, so a noisy machine shows in the spread.

use std::collections::HashMap;
use std::hint::black_box;
use std::sync::mpsc;
use std::time::Instant;

#[global_allocator]
static ALLOCATOR: pz_allocator::Chosen = pz_allocator::CHOSEN;

const REPEATS: usize = 7;
const THREADS: usize = 8;

/// A small, deterministic sequence of sizes between 16 and 528 bytes, so every allocator sees the same requests.
fn size_at(index: usize) -> usize {
	16 + (index.wrapping_mul(2_654_435_761) >> 7) % 512
}

/// Many short-lived objects of mixed small sizes: the shape of per-frame scratch data.
fn small_churn() -> usize {
	let mut total = 0;
	for index in 0..2_000_000 {
		let block = vec![index as u8; size_at(index)];
		total += black_box(block).len();
	}
	total
}

/// Thousands of live objects at once, then all freed: the shape of a loaded chunk or a built world.
fn live_set() -> usize {
	let mut held: Vec<Vec<u8>> = (0..400_000)
		.map(|index| vec![1u8; size_at(index)])
		.collect();
	let total = held.iter().map(Vec::len).sum();
	held.reverse();
	drop(black_box(held));
	total
}

/// Strings in a vector and a hash map of vectors: the shape of the item and tile tables the Lua host reads.
fn tables() -> usize {
	let names: Vec<String> = (0..300_000)
		.map(|index| format!("Base.Item{index}"))
		.collect();
	let mut map: HashMap<u32, Vec<u32>> = HashMap::new();
	for index in 0..300_000u32 {
		map.entry(index % 20_000).or_default().push(index);
	}
	black_box(names.len() + map.len())
}

/// A vector that grows by pushes, again and again: reallocation.
fn growth() -> usize {
	let mut total = 0;
	for _ in 0..40 {
		let mut grown = Vec::new();
		for index in 0..400_000u64 {
			grown.push(index);
		}
		total += black_box(grown).len();
	}
	total
}

/// Blocks made on one thread and freed on another: the shape of the scene thread and the update thread handing data over.
fn cross_thread() -> usize {
	let (sender, receiver) = mpsc::channel::<Vec<u8>>();
	let consumer =
		std::thread::spawn(move || receiver.iter().map(|block| block.len()).sum::<usize>());
	let producers: Vec<_> = (0..THREADS / 2)
		.map(|thread| {
			let sender = sender.clone();
			std::thread::spawn(move || {
				for index in 0..250_000 {
					sender
						.send(vec![thread as u8; size_at(index)])
						.expect("the consumer lives");
				}
			})
		})
		.collect();
	drop(sender);
	producers
		.into_iter()
		.for_each(|producer| producer.join().expect("a producer ends"));
	consumer.join().expect("the consumer ends")
}

/// Every thread churns small blocks of its own: contention on the allocator.
fn parallel_churn() -> usize {
	let workers: Vec<_> = (0..THREADS)
		.map(|_| {
			std::thread::spawn(|| {
				(0..500_000)
					.map(|index| black_box(vec![0u8; size_at(index)]).len())
					.sum::<usize>()
			})
		})
		.collect();
	workers
		.into_iter()
		.map(|worker| worker.join().expect("a worker ends"))
		.sum()
}

/// A few big buffers made and freed: the shape of a decoded texture page.
fn big_blocks() -> usize {
	let mut total = 0;
	for round in 0..30 {
		let block = vec![round as u8; (4 + round % 6) * 1024 * 1024];
		total += black_box(block).len();
	}
	total
}

fn resident_kb() -> u64 {
	let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
	status
		.lines()
		.find_map(|line| line.strip_prefix("VmHWM:"))
		.and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse().ok())
		.unwrap_or(0)
}

/// A named workload, the rounds it runs and the function that runs one.
type Pattern = (&'static str, usize, fn() -> usize);

fn main() {
	pz_allocator::tune_at_start();
	let patterns: [Pattern; 7] = [
		("small_churn", 10, small_churn),
		("live_set", 5, live_set),
		("tables", 5, tables),
		("growth", 3, growth),
		("cross_thread", 2, cross_thread),
		("parallel_churn", 10, parallel_churn),
		("big_blocks", 10, big_blocks),
	];
	for (name, rounds, once) in patterns {
		let pattern = || (0..rounds).map(|_| once()).sum::<usize>();
		black_box(pattern());
		let mut times: Vec<f64> = (0..REPEATS)
			.map(|_| {
				let started = Instant::now();
				black_box(pattern());
				started.elapsed().as_secs_f64() * 1000.0
			})
			.collect();
		times.sort_by(f64::total_cmp);
		println!(
			"{{\"allocator\":\"{}\",\"pattern\":\"{name}\",\"min_ms\":{:.1},\"median_ms\":{:.1},\"max_ms\":{:.1},\"peak_kb\":{}}}",
			pz_allocator::name(),
			times[0],
			times[REPEATS / 2],
			times[REPEATS - 1],
			resident_kb()
		);
	}
}
