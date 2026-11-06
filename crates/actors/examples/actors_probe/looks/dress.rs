//! Dressing a survivor many times and summarising what comes out (the oracle's `dress` probe, as numbers).

use std::collections::BTreeMap;

use pz_actors::looks::dressing::worn::WornItems;
use pz_actors::looks::dressing::{DressSettings, Dresser};
use pz_core::rng::WorldRng;

use super::tables::Tables;
use super::world::World;
use crate::Json;

/// Draws are seeded by the case so that a rerun gives the same numbers.
const SEED_BASE: u64 = 0x5eed_0a99_ea2a_0001;

/// What one dressing case saw about one item type.
#[derive(Default)]
struct ItemStats {
	hues: BTreeMap<String, usize>,
	hue_sum: f64,
	hue_min: f64,
	hue_max: f64,
	tint_white: usize,
	tint_total: usize,
	brightness: Vec<f64>,
	saturation: Vec<f64>,
	red: Vec<f64>,
	green: Vec<f64>,
	blue: Vec<f64>,
	base: BTreeMap<i32, usize>,
	choice: BTreeMap<i32, usize>,
	decal: BTreeMap<String, usize>,
	count: usize,
}

pub fn run(
	world: &World,
	tables: &Tables,
	seed: u64,
	case_id: &str,
	outfit: &str,
	female: bool,
	times: usize,
) -> Json {
	let dresser = Dresser {
		data: &world.data,
		scripts: &world.scripts,
		locations: &tables.locations,
		defaults: &tables.defaults,
		settings: DressSettings::default(),
	};
	let mut rng =
		WorldRng::from_seed(SEED_BASE ^ fnv(case_id) ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
	let mut presence: BTreeMap<String, usize> = BTreeMap::new();
	let mut sequences: BTreeMap<String, usize> = BTreeMap::new();
	let mut stats: BTreeMap<String, ItemStats> = BTreeMap::new();
	let mut empty = 0;
	for _ in 0..times {
		let worn = dresser.dress(outfit, female, &mut rng);
		if worn.items.is_empty() {
			empty += 1;
		}
		*sequences.entry(worn.types().join(">")).or_default() += 1;
		record(&worn, &mut presence, &mut stats);
	}
	let top = sequences.iter().max_by_key(|(_, count)| **count);
	Json::object([
		("case".to_owned(), Json::text(case_id)),
		("kind".to_owned(), Json::text("dress")),
		("outfit".to_owned(), Json::text(outfit)),
		("female".to_owned(), female.into()),
		("n".to_owned(), times.into()),
		("empty".to_owned(), empty.into()),
		("presence".to_owned(), counts_object(&presence)),
		("sequences".to_owned(), sequences.len().into()),
		(
			"top".to_owned(),
			Json::text(top.map_or("", |(seq, _)| seq.as_str())),
		),
		(
			"top_count".to_owned(),
			top.map_or(0, |(_, count)| *count).into(),
		),
		("stats".to_owned(), stats_object(&stats)),
	])
}

fn record(
	worn: &WornItems,
	presence: &mut BTreeMap<String, usize>,
	stats: &mut BTreeMap<String, ItemStats>,
) {
	for item in &worn.items {
		*presence.entry(item.item_type.clone()).or_default() += 1;
		let entry = stats
			.entry(item.item_type.clone())
			.or_insert_with(|| ItemStats {
				hue_min: f64::MAX,
				hue_max: f64::MIN,
				..ItemStats::default()
			});
		entry.count += 1;
		let hue = f64::from(item.hue);
		entry.hue_sum += hue;
		entry.hue_min = entry.hue_min.min(hue);
		entry.hue_max = entry.hue_max.max(hue);
		*entry.hues.entry(format!("{hue:.2}")).or_default() += 1;
		entry.tint_total += 1;
		if item.tint.red == 1.0 && item.tint.green == 1.0 && item.tint.blue == 1.0 {
			entry.tint_white += 1;
		} else {
			entry.brightness.push(f64::from(item.tint.brightness()));
			entry.saturation.push(f64::from(item.tint.saturation()));
			entry.red.push(f64::from(item.tint.red));
			entry.green.push(f64::from(item.tint.green));
			entry.blue.push(f64::from(item.tint.blue));
		}
		*entry.base.entry(item.base_texture).or_default() += 1;
		*entry.choice.entry(item.texture_choice).or_default() += 1;
		*entry
			.decal
			.entry(item.decal.clone().unwrap_or_else(|| "nil".to_owned()))
			.or_default() += 1;
	}
}

fn counts_object<K: ToString>(counts: &BTreeMap<K, usize>) -> Json {
	let fields: Vec<(String, Json)> = counts
		.iter()
		.map(|(k, v)| (k.to_string(), (*v).into()))
		.collect();
	Json::object(fields)
}

fn range_object(values: &[f64]) -> Json {
	if values.is_empty() {
		return Json::Null;
	}
	let min = values.iter().copied().fold(f64::MAX, f64::min);
	let max = values.iter().copied().fold(f64::MIN, f64::max);
	let mean = values.iter().sum::<f64>() / values.len() as f64;
	Json::object([
		("min".to_owned(), Json::from(min)),
		("max".to_owned(), Json::from(max)),
		("mean".to_owned(), Json::from(mean)),
	])
}

fn stats_object(stats: &BTreeMap<String, ItemStats>) -> Json {
	let fields: Vec<(String, Json)> = stats
		.iter()
		.map(|(item, s)| {
			let body = Json::object([
				("count".to_owned(), s.count.into()),
				("hue_min".to_owned(), Json::from(s.hue_min)),
				("hue_max".to_owned(), Json::from(s.hue_max)),
				(
					"hue_mean".to_owned(),
					Json::from(s.hue_sum / s.count.max(1) as f64),
				),
				("hue_distinct".to_owned(), s.hues.len().into()),
				("tint_white".to_owned(), s.tint_white.into()),
				("tint_total".to_owned(), s.tint_total.into()),
				("brightness".to_owned(), range_object(&s.brightness)),
				("saturation".to_owned(), range_object(&s.saturation)),
				("red".to_owned(), range_object(&s.red)),
				("green".to_owned(), range_object(&s.green)),
				("blue".to_owned(), range_object(&s.blue)),
				("base".to_owned(), counts_object(&s.base)),
				("choice".to_owned(), counts_object(&s.choice)),
				("decal".to_owned(), counts_object(&s.decal)),
			]);
			(item.clone(), body)
		})
		.collect();
	Json::object(fields)
}

/// A small stable hash of the case name, to give each case its own seed.
fn fnv(text: &str) -> u64 {
	text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
		(hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
	})
}
