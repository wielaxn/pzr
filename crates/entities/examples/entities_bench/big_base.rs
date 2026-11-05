//! Big-base case of the edit-rate benchmark: 100,000 player-built packed objects placed into one area in one burst,
//! then a save-style pass that writes every record of the store into a byte buffer and reads it back.
//! The record is an invented fixed-size one, not a save format.

use std::hint::black_box;

use super::edit_layouts::{Object, SQUARES_PER_CHUNK, SquareLayout, Store};
use super::edit_rate::SMALL_SQUARES;
use super::{Stats, seconds, stats};
use pz_core::WorldRng;

const BASE_OBJECTS: usize = 100_000;
/// The area the base is built in: 256 chunks of 8 by 8 squares, the first ones of the grid.
const AREA_CHUNKS: usize = 256;
const AREA_SQUARES: usize = AREA_CHUNKS * SQUARES_PER_CHUNK;
/// Fake record: square number 4 bytes, sprite 4, flags 2, state 6.
const RECORD_BYTES: usize = 16;
const REPEATS: usize = 7;
const OBJECTS_PER_SQUARE_MAX: u64 = 5;
const SEED_BASE: u64 = 20_261_104;
const ONE_SECOND_MS: f64 = 1000.0;

fn build_loaded_area<L: SquareLayout>() -> Store<L> {
	let mut store = Store::<L>::new(SMALL_SQUARES);
	let mut rng = WorldRng::from_seed(SEED_BASE);
	let mut list = Vec::with_capacity(OBJECTS_PER_SQUARE_MAX as usize);
	for square in 0..SMALL_SQUARES {
		list.clear();
		let count = 1 + rng.below(OBJECTS_PER_SQUARE_MAX) as usize;
		list.extend((0..count).map(|n| Object::packed((square * 8 + n) as u32, 1, [0; 6])));
		store.layout.fill_square(square, &list);
	}
	store.layout.finish_build();
	store.clear_dirty();
	store
}

/// The builder sweeps the area square by square and puts each new piece on top of the square's list.
fn place_base<L: SquareLayout>(store: &mut Store<L>) {
	for i in 0..BASE_OBJECTS {
		let square = i * AREA_SQUARES / BASE_OBJECTS;
		store.place_at_end(
			square,
			Object::packed(0x10_0000 + i as u32, 2, [i as u8; 6]),
		);
	}
}

fn write_record(buffer: &mut Vec<u8>, square: usize, object: &Object) {
	buffer.extend_from_slice(&(square as u32).to_le_bytes());
	buffer.extend_from_slice(&object.sprite.to_le_bytes());
	buffer.extend_from_slice(&object.flags.to_le_bytes());
	buffer.extend_from_slice(&object.state);
}

fn save_chunk<L: SquareLayout>(store: &Store<L>, chunk: usize, buffer: &mut Vec<u8>) {
	let first = chunk * SQUARES_PER_CHUNK;
	for square in first..first + SQUARES_PER_CHUNK {
		for object in store.objects(square) {
			write_record(buffer, square, object);
		}
	}
}

fn save_all<L: SquareLayout>(store: &Store<L>) -> Vec<u8> {
	let mut buffer = Vec::new();
	for chunk in 0..store.squares() / SQUARES_PER_CHUNK {
		save_chunk(store, chunk, &mut buffer);
	}
	buffer
}

fn save_dirty<L: SquareLayout>(store: &Store<L>) -> Vec<u8> {
	let mut buffer = Vec::new();
	for chunk in store.dirty_chunks() {
		save_chunk(store, chunk, &mut buffer);
	}
	buffer
}

fn read_record(bytes: &[u8; RECORD_BYTES]) -> (usize, Object) {
	let square = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
	let sprite = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
	let flags = u16::from_le_bytes([bytes[8], bytes[9]]);
	let object = Object {
		sprite,
		flags,
		state: [
			bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
		],
	};
	(square, object)
}

/// Rebuilds a store from records written in square order; a run of records of one square becomes its list.
fn load_all<L: SquareLayout>(buffer: &[u8], squares: usize) -> Store<L> {
	let mut store = Store::<L>::new(squares);
	let mut run: Vec<Object> = Vec::with_capacity(64);
	let mut run_square = 0;
	for bytes in buffer.as_chunks::<RECORD_BYTES>().0 {
		let (square, object) = read_record(bytes);
		if square != run_square && !run.is_empty() {
			store.layout.fill_square(run_square, &run);
			run.clear();
		}
		run_square = square;
		run.push(object);
	}
	if !run.is_empty() {
		store.layout.fill_square(run_square, &run);
	}
	store.layout.finish_build();
	store
}

fn same_contents<L: SquareLayout>(a: &Store<L>, b: &Store<L>) -> bool {
	(0..a.squares()).all(|square| a.objects(square) == b.objects(square))
}

struct Timings {
	place_ms: f64,
	save_all_ms: f64,
	save_dirty_ms: f64,
	load_ms: f64,
	records: usize,
	dirty_chunks: usize,
}

fn one_repeat<L: SquareLayout>() -> Timings {
	let mut store = build_loaded_area::<L>();
	let place_ms = seconds(|| place_base(&mut store)) * 1e3;
	let dirty_chunks = store.dirty_chunks().len();
	assert!(store.dirty_chunks().iter().all(|&c| c < AREA_CHUNKS));

	let mut buffer = Vec::new();
	let save_all_ms = seconds(|| buffer = save_all(&store)) * 1e3;
	let mut dirty_buffer = Vec::new();
	let save_dirty_ms = seconds(|| dirty_buffer = save_dirty(&store)) * 1e3;
	let mut loaded = Store::<L>::new(SMALL_SQUARES);
	let load_ms = seconds(|| loaded = load_all::<L>(&buffer, SMALL_SQUARES)) * 1e3;

	assert!(
		same_contents(&store, &loaded),
		"{}: the saved world loads back unchanged",
		L::NAME
	);
	assert!(dirty_buffer.len() < buffer.len());
	black_box((&dirty_buffer, &loaded));
	Timings {
		place_ms,
		save_all_ms,
		save_dirty_ms,
		load_ms,
		records: buffer.len() / RECORD_BYTES,
		dirty_chunks,
	}
}

fn cell(s: &Stats) -> String {
	format!("{:.2} ({:.2} to {:.2})", s.median, s.min, s.max)
}

fn report<L: SquareLayout>() {
	one_repeat::<L>();
	let runs: Vec<Timings> = (0..REPEATS).map(|_| one_repeat::<L>()).collect();
	let column = |pick: fn(&Timings) -> f64| stats(runs.iter().map(pick).collect());
	let place = column(|t| t.place_ms);
	let save = column(|t| t.save_all_ms);
	let save_dirty = column(|t| t.save_dirty_ms);
	let load = column(|t| t.load_ms);
	let records = runs[0].records;
	println!(
		"| {} | {} | {:.0} | {} | {} | {} | {:.1} | {:.1} |",
		L::NAME,
		cell(&place),
		place.median * 1e6 / BASE_OBJECTS as f64,
		cell(&save),
		cell(&save_dirty),
		cell(&load),
		save.median * 1e6 / records as f64,
		load.median * 1e6 / records as f64,
	);
}

pub fn bench_big_base() {
	println!(
		"\n### Big base: {BASE_OBJECTS} player-built packed objects into {AREA_CHUNKS} chunks, then save and load, {REPEATS} repeats\n"
	);
	println!(
		"Store before the burst: {SMALL_SQUARES} squares, about 150,000 objects; record {RECORD_BYTES} bytes; times in ms, median (min to max)\n"
	);
	println!(
		"| layout | place burst (ms) | ns / placement | save all records (ms) | save dirty chunks only (ms) | load all records (ms) | save ns / record | load ns / record |"
	);
	println!("|---|---|---:|---|---|---|---:|---:|");
	report::<super::edit_layouts::VecPerSquare>();
	report::<super::edit_layouts::InlineFour>();
	report::<super::edit_layouts::SmallVecFour>();
	report::<super::edit_layouts::TightArenas>();
	report::<super::edit_layouts::RoomyArenas>();
	println!(
		"\nThe burst has to fit in {ONE_SECOND_MS:.0} ms; every layout's saved world loaded back with identical lists."
	);
}
