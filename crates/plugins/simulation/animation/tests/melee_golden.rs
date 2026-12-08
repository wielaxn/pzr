//! Our melee damage roll against the stock's golden `wpn3_xp` (`.local/golden/wpn_probes3/`; task WPN-9+8c part 1; weapon-melee WM6, WM7, WM8, WM8a): for each of
//! the seven weapons of the experience block, the damage number `D` of the first hit of 300 of our swings at skill 0 (a fresh `Generic01` zombie each swing,
//! dressed with the garments and holes of a zombie made just now, endurance 1.0 before each swing, no panic or stress, Strength 5) is compared with the model of
//! the armour (`tests/oracle/sim/model_zombie_armour.py`) and with the 20 swings the stock made under the same held inputs.
//!
//! The stock's rolls are lower than the roll of the bare weapon because its zombies wear clothes (QUESTIONS `weapon.melee.xp.009`, answered); with the same
//! clothes drawn the means, the spread and the shape of ours are the stock's. The test reads `mod_output.jsonl` of the golden run and does nothing when the run
//! is not under `.local/golden` or there is no install.

mod support;

use std::sync::OnceLock;

use pz_actors::Skills;
use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::logic::perks::Perk;
use pz_core::local_config::{oracle_install, repo_root};
use pz_items::environment::ItemEnvironment;
use support::melee_game::{
	GENERIC_OUTFIT, dress_target, game_holding, place_target, swing, zombie_dressing,
};

const SWINGS: usize = 300;
/// The Strength level of the stock's solo character.
const STRENGTH_LEVEL: u8 = 5;
/// How many standard errors a mean may lie from the one it is compared with.
const MEAN_WINDOW: f64 = 3.0;
/// The most the Kolmogorov-Smirnov distance of the shapes may be (weapon-melee WM8a, evidence 2).
const SHAPE_DISTANCE_LIMIT: f64 = 0.08;

/// One weapon of the golden's experience block: its tag, the item, whether it is in both hands and how far ahead the stock placed the zombie.
struct Weapon {
	tag: &'static str,
	item: &'static str,
	both: bool,
	distance: f64,
	/// The mean of the first hit's `D` the model of the armour gives (`check_roll_armour.py`), at skill 0 and Strength 5.
	model_mean: f64,
}

const WEAPONS: [Weapon; 7] = [
	Weapon { tag: "xp.bat", item: "Base.BaseballBat", both: true, distance: 1.0, model_mean: 1.595 },
	Weapon { tag: "xp.axe", item: "Base.Axe", both: true, distance: 1.0, model_mean: 2.355 },
	Weapon { tag: "xp.machete", item: "Base.Machete", both: false, distance: 1.0, model_mean: 4.195 },
	Weapon { tag: "xp.knife", item: "Base.KitchenKnife", both: false, distance: 0.9, model_mean: 0.840 },
	Weapon { tag: "xp.hammer", item: "Base.Hammer", both: false, distance: 1.0, model_mean: 1.264 },
	Weapon { tag: "xp.spear", item: "Base.SpearCrafted", both: true, distance: 1.3, model_mean: 2.019 },
	Weapon { tag: "xp.plank", item: "Base.Plank", both: true, distance: 1.0, model_mean: 0.839 },
];

/// The first hit's `D` of each swing the golden recorded under `tag`, from the folder of the run `wpn3_xp-*`; none when the run is not there.
fn stock_rolls(tag: &str) -> Option<Vec<f64>> {
	let runs = repo_root().join(".local/golden/wpn_probes3");
	let run = std::fs::read_dir(runs)
		.ok()?
		.filter_map(Result::ok)
		.find(|entry| entry.file_name().to_string_lossy().starts_with("wpn3_xp-"))?;
	let text = std::fs::read_to_string(run.path().join("mod_output.jsonl")).ok()?;
	let rolls: Vec<f64> = text
		.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["ev"] == "m1_swing" && row["tag"].as_str() == Some(tag))
		.filter_map(|row| row["hits"].as_str()?.split(',').next()?.parse().ok())
		.collect();
	(!rolls.is_empty()).then_some(rolls)
}

/// One weapon's 300 swings: the `D` of each first hit, the weapon's `MaxDamage` and the stock's rolls.
struct Series {
	ours: Vec<f64>,
	max_damage: f64,
}

/// The `D` of the first hit of 300 swings of ours, each at a fresh `Generic01` zombie.
fn our_rolls(weapon: &Weapon) -> Option<Series> {
	let mut game = game_holding(weapon.item, weapon.both)?;
	let scripts = ItemEnvironment::load_install(&oracle_install().ok()?).ok()?;
	let max_damage = f64::from(scripts.weapon_script(weapon.item)?.max_damage);
	zombie_dressing()?;
	game.runner
		.world
		.get::<&mut Skills>(game.player)
		.expect("skills")
		.set_level_debug(Perk::Strength, STRENGTH_LEVEL);
	let target = place_target(&mut game, weapon.distance, 0.0, TargetPosture::Standing);
	let ours = (0..SWINGS as u64)
		.map(|serial| {
			dress_target(&mut game, target, GENERIC_OUTFIT, serial);
			let seen = swing(&mut game);
			let [hit] = seen.hits.as_slice() else {
				panic!("{}: one hit a swing: {seen:?}", weapon.item);
			};
			f64::from(hit.damage_number)
		})
		.collect();
	Some(Series {
		ours,
		max_damage,
	})
}

/// The swings of every weapon, made once for the tests of this file.
fn all_series() -> Option<&'static Vec<Series>> {
	static SERIES: OnceLock<Option<Vec<Series>>> = OnceLock::new();
	SERIES.get_or_init(|| WEAPONS.iter().map(our_rolls).collect()).as_ref()
}

fn mean(values: &[f64]) -> f64 {
	values.iter().sum::<f64>() / values.len() as f64
}

/// The standard error of the mean.
fn standard_error(values: &[f64]) -> f64 {
	let average = mean(values);
	let variance = values.iter().map(|value| (value - average).powi(2)).sum::<f64>()
		/ (values.len() as f64 - 1.0);
	(variance / values.len() as f64).sqrt()
}

fn z_between(stock: &[f64], ours: &[f64]) -> f64 {
	let spread = standard_error(stock).hypot(standard_error(ours));
	(mean(stock) - mean(ours)) / spread
}

/// The Kolmogorov-Smirnov distance between two samples.
fn ks_distance(first: &[f64], second: &[f64]) -> f64 {
	let mut all: Vec<f64> = first.iter().chain(second).copied().collect();
	all.sort_by(f64::total_cmp);
	let share_below = |sample: &[f64], at: f64| {
		sample.iter().filter(|value| **value <= at).count() as f64 / sample.len() as f64
	};
	all.iter()
		.map(|&at| (share_below(first, at) - share_below(second, at)).abs())
		.fold(0.0, f64::max)
}

// ledger: weapon.melee.roll.armour.001, weapon.melee.roll.001
// spec weapon-melee WM6 to WM8a, the model `model_zombie_armour.py`: the mean of the first hit's D of 300 swings at a fresh Generic01 zombie is the model's, for
// each of the seven weapons, within 3 standard errors; no roll goes above twice the weapon's greatest damage.
#[test]
fn the_means_of_armoured_swings_are_the_models() {
	let Some(series) = all_series() else {
		eprintln!("skipped: no install to dress the zombies from");
		return;
	};
	let mut wrong = Vec::new();
	for (weapon, series) in WEAPONS.iter().zip(series) {
		let average = mean(&series.ours);
		let window = MEAN_WINDOW * standard_error(&series.ours);
		let most = series.ours.iter().copied().fold(f64::MIN, f64::max);
		eprintln!(
			"{}: ours {average:.3} +- {:.3} (model {:.3}), greatest {most:.3} of {:.3}",
			weapon.item,
			standard_error(&series.ours),
			weapon.model_mean,
			2.0 * series.max_damage,
		);
		if (average - weapon.model_mean).abs() > window {
			wrong.push(format!("{}: mean {average:.3}, the model's {:.3}", weapon.item, weapon.model_mean));
		}
		if most > 2.0 * series.max_damage * 1.001 {
			wrong.push(format!("{}: a roll of {most:.3} is above twice the weapon's greatest damage", weapon.item));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ledger: weapon.melee.roll.armour.001, weapon.melee.roll.001
// spec weapon-melee WM8a, golden `wpn3_xp`: each weapon's mean D is within 3 standard errors of the stock's pooled 20-swing mean, the seven z values combine to a
// z within 3, and the pooled shape of D / (2 x MaxDamage) is within 0.08 (Kolmogorov-Smirnov) of the stock's 140 swings.
#[test]
fn the_means_and_the_shape_of_armoured_swings_are_the_stocks() {
	let Some(series) = all_series() else {
		eprintln!("skipped: no install to dress the zombies from");
		return;
	};
	let mut wrong = Vec::new();
	let mut zs = Vec::new();
	let mut stock_shape = Vec::new();
	let mut our_shape = Vec::new();
	for (weapon, series) in WEAPONS.iter().zip(series) {
		let Some(stock) = stock_rolls(weapon.tag) else {
			eprintln!("skipped: no stock run `wpn3_xp-*` under .local/golden/wpn_probes3");
			return;
		};
		let z = z_between(&stock, &series.ours);
		eprintln!(
			"{}: ours {:.3}, the stock's {:.3} (n {}): {z:+.2} standard errors",
			weapon.item,
			mean(&series.ours),
			mean(&stock),
			stock.len(),
		);
		if z.abs() > MEAN_WINDOW {
			wrong.push(format!("{}: the stock's mean is {z:+.2} standard errors from ours", weapon.item));
		}
		zs.push(z);
		let scale = 2.0 * series.max_damage;
		stock_shape.extend(stock.iter().map(|d| d / scale));
		our_shape.extend(series.ours.iter().map(|d| d / scale));
	}
	let combined = zs.iter().sum::<f64>() / (zs.len() as f64).sqrt();
	let distance = ks_distance(&stock_shape, &our_shape);
	eprintln!("combined z {combined:+.2}, shape distance {distance:.3} (n {} against {})", stock_shape.len(), our_shape.len());
	if combined.abs() > MEAN_WINDOW {
		wrong.push(format!("the seven means combine to z {combined:+.2}"));
	}
	if distance > SHAPE_DISTANCE_LIMIT {
		wrong.push(format!("the shape of D / (2 x MaxDamage) is {distance:.3} from the stock's"));
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
