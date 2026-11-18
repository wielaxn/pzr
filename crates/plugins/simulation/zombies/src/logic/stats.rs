//! What a zombie is like when it is made: its speed kind and walk type, how well it sees and hears, how hard it thumps, and
//! the one roll that decides whether it notices a far-off player (spec `sim/zombie-behaviour.md` B1, B2, B4; `sim/client-rates.md` Z1).
//!
//! The sandbox options `ZombieLore.*` are read once, when the zombie is made, and drawn per zombie where they are random.

use pz_core::WorldRng;

use crate::logic::population::OptionLookup;
use crate::logic::tunables::SpeedTunables;

/// How a zombie moves: its kind of speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedKind {
	/// Runs.
	Sprinter,
	/// Walks quickly.
	FastShambler,
	/// Shuffles.
	Shambler,
	/// Crawls on the ground; made by a flag, whatever the speed option.
	Crawler,
}

/// The sandbox option `ZombieLore.Speed` (spec B1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedOption {
	/// 1: every zombie is a sprinter.
	Sprinters,
	/// 2: every zombie is a fast shambler.
	FastShamblers,
	/// 3: every zombie is a shambler.
	Shamblers,
	/// 4: a random mix; sprinters with the `SprinterPercentage`, the rest fast shamblers or shamblers evenly.
	Random,
}

/// The options `ZombieLore.Sight` and `ZombieLore.Hearing` (spec B4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcuityOption {
	/// 1, 2 or 3: every zombie has this statistic.
	Fixed(u8),
	/// 4: each zombie draws 1, 2 or 3.
	Random,
	/// 5 (the stock): each zombie draws 2 or 3.
	RandomNormalOrPoor,
}

/// The `ZombieLore` options the zombie rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieLore {
	/// `ZombieLore.Speed`.
	pub speed: SpeedOption,
	/// `ZombieLore.SprinterPercentage`, 0 to 100 (only read by the random speed option).
	pub sprinter_percentage: u8,
	/// `ZombieLore.Sight`.
	pub sight: AcuityOption,
	/// `ZombieLore.Hearing`.
	pub hearing: AcuityOption,
	/// `ZombieLore.Strength`: 1 superhuman, 2 normal, 3 weak, 4 random.
	pub strength_option: u8,
}

impl ZombieLore {
	/// The stock server: random speed with no sprinters, sight and hearing 5, normal strength.
	pub const STOCK: ZombieLore = ZombieLore {
		speed: SpeedOption::Random,
		sprinter_percentage: 0,
		sight: AcuityOption::RandomNormalOrPoor,
		hearing: AcuityOption::RandomNormalOrPoor,
		strength_option: 2,
	};
}

impl ZombieLore {
	/// The lore a game's sandbox variables give; an option the source does not have keeps the stock's value.
	pub fn from_lookup(source: &dyn OptionLookup) -> ZombieLore {
		let number = |name: &str, default: u8| source.number(name).map_or(default, |n| n as u8);
		let stock = ZombieLore::STOCK;
		ZombieLore {
			speed: match number("ZombieLore.Speed", 4) {
				1 => SpeedOption::Sprinters,
				2 => SpeedOption::FastShamblers,
				3 => SpeedOption::Shamblers,
				_ => SpeedOption::Random,
			},
			sprinter_percentage: number("ZombieLore.SprinterPercentage", stock.sprinter_percentage)
				.min(100),
			sight: acuity_of(number("ZombieLore.Sight", 5)),
			hearing: acuity_of(number("ZombieLore.Hearing", 5)),
			strength_option: number("ZombieLore.Strength", stock.strength_option),
		}
	}
}

/// The acuity options 1 to 5 (`ZombieLore.Sight`, `ZombieLore.Hearing`).
fn acuity_of(option: u8) -> AcuityOption {
	match option {
		1..=3 => AcuityOption::Fixed(option),
		4 => AcuityOption::Random,
		_ => AcuityOption::RandomNormalOrPoor,
	}
}

impl Default for ZombieLore {
	fn default() -> Self {
		ZombieLore::STOCK
	}
}

/// What a zombie is, fixed when it is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZombieStats {
	/// The kind of speed.
	pub kind: SpeedKind,
	/// Squares per second when walking toward something (client-rates Z1).
	pub walk_speed: f64,
	/// The name of the walk the animation set picks the gait by: `sprint1` for sprinters, `1` to `5` for fast shamblers, `slow1` to `slow3` for
	/// shamblers, `crawler` for crawlers (animation-state AS-Z, zombie-behaviour B1).
	pub walk_type: &'static str,
	/// How well it sees: 1 eagle, 2 normal, 3 poor.
	pub sight: u8,
	/// How well it hears: 1 sharp (reach times 3), 2 normal, 3 poor (reach times 0.45).
	pub hearing: u8,
	/// The damage number of a thump (B2: 5, 3 or 1; 1 to 4 from the random option).
	pub strength: i32,
	/// The zombie's own draw in [0, 1) for noticing a player far away: it notices when the roll is under the share at that distance.
	pub notice_roll: f64,
	/// The zombie's own draw in [0, 1) for noticing a player outside its cone.
	pub outside_cone_roll: f64,
}

/// Makes a zombie's stats from the options, with draws from `rng`.
pub fn draw_stats(
	lore: &ZombieLore,
	crawler: bool,
	speeds: &SpeedTunables,
	rng: &mut WorldRng,
) -> ZombieStats {
	let kind = if crawler {
		SpeedKind::Crawler
	} else {
		draw_speed_kind(lore, rng)
	};
	let (walk_speed, walk_type) = draw_walk(kind, speeds, rng);
	ZombieStats {
		kind,
		walk_speed,
		walk_type,
		sight: draw_acuity(lore.sight, rng),
		hearing: draw_acuity(lore.hearing, rng),
		strength: draw_strength(lore.strength_option, rng),
		notice_roll: rng.unit_f64(),
		outside_cone_roll: rng.unit_f64(),
	}
}

fn draw_speed_kind(
	lore: &ZombieLore,
	rng: &mut WorldRng,
) -> SpeedKind {
	match lore.speed {
		SpeedOption::Sprinters => SpeedKind::Sprinter,
		SpeedOption::FastShamblers => SpeedKind::FastShambler,
		SpeedOption::Shamblers => SpeedKind::Shambler,
		SpeedOption::Random => {
			if rng.chance(f64::from(lore.sprinter_percentage) / 100.0) {
				SpeedKind::Sprinter
			} else if rng.chance(0.5) {
				SpeedKind::FastShambler
			} else {
				SpeedKind::Shambler
			}
		}
	}
}

/// The walk type names of the fast shamblers (by their walk type number) and of the shamblers (by their place in the speed list).
const FAST_WALK_TYPE_NAMES: [&str; 6] = ["", "1", "2", "3", "4", "5"];
const SHAMBLER_WALK_TYPE_NAMES: [&str; 3] = ["slow1", "slow2", "slow3"];
/// Sprinters have five walk types in the data and one measured speed for all of them; the first stands for them.
// pzr:dev D1525 every sprinter shows the first sprint gait; the original draws one of five sprint walk types per sprinter
const SPRINTER_WALK_TYPE_NAME: &str = "sprint1";
const CRAWLER_WALK_TYPE_NAME: &str = "crawler";

/// The walk type is drawn evenly among the types that have a measured speed (fast shamblers 1, 3, 4, 5; shamblers slow1 to slow3); its speed
/// and its name come together.
fn draw_walk(
	kind: SpeedKind,
	speeds: &SpeedTunables,
	rng: &mut WorldRng,
) -> (f64, &'static str) {
	match kind {
		SpeedKind::Sprinter => (speeds.sprinter, SPRINTER_WALK_TYPE_NAME),
		SpeedKind::Crawler => (speeds.crawler, CRAWLER_WALK_TYPE_NAME),
		SpeedKind::FastShambler => {
			let index = rng.below(speeds.fast_by_walk_type.len() as u64) as usize;
			let (walk_type, speed) = speeds.fast_by_walk_type[index];
			(speed, FAST_WALK_TYPE_NAMES[usize::from(walk_type)])
		}
		SpeedKind::Shambler => {
			let index = rng.below(speeds.shambler_by_walk_type.len() as u64) as usize;
			(speeds.shambler_by_walk_type[index], SHAMBLER_WALK_TYPE_NAMES[index])
		}
	}
}

fn draw_acuity(
	option: AcuityOption,
	rng: &mut WorldRng,
) -> u8 {
	match option {
		AcuityOption::Fixed(value) => value.clamp(1, 3),
		AcuityOption::Random => 1 + rng.below(3) as u8,
		AcuityOption::RandomNormalOrPoor => 2 + rng.below(2) as u8,
	}
}

fn draw_strength(
	option: u8,
	rng: &mut WorldRng,
) -> i32 {
	match option {
		1 => 5,
		3 => 1,
		4 => 1 + rng.below(4) as i32,
		_ => 3,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn many(
		lore: ZombieLore,
		count: usize,
	) -> Vec<ZombieStats> {
		let speeds = SpeedTunables::default();
		let mut rng = WorldRng::from_seed(7);
		(0..count).map(|_| draw_stats(&lore, false, &speeds, &mut rng)).collect()
	}

	fn share(
		stats: &[ZombieStats],
		keep: impl Fn(&ZombieStats) -> bool,
	) -> f64 {
		stats.iter().filter(|s| keep(s)).count() as f64 / stats.len() as f64
	}

	struct Listed(Vec<(&'static str, f64)>);

	impl OptionLookup for Listed {
		fn number(
			&self,
			name: &str,
		) -> Option<f64> {
			self.0.iter().find(|(own, _)| *own == name).map(|(_, value)| *value)
		}
	}

	#[test]
	fn the_lore_follows_the_sandbox_options_and_keeps_the_stock_for_the_missing() {
		assert_eq!(ZombieLore::from_lookup(&Listed(Vec::new())), ZombieLore::STOCK);
		let lore = ZombieLore::from_lookup(&Listed(vec![
			("ZombieLore.Speed", 1.0),
			("ZombieLore.Sight", 2.0),
			("ZombieLore.Hearing", 4.0),
			("ZombieLore.Strength", 1.0),
			("ZombieLore.SprinterPercentage", 250.0),
		]));
		assert_eq!(lore.speed, SpeedOption::Sprinters);
		assert_eq!(lore.sight, AcuityOption::Fixed(2));
		assert_eq!(lore.hearing, AcuityOption::Random);
		assert_eq!(lore.strength_option, 1);
		assert_eq!(lore.sprinter_percentage, 100);
	}

	// spec: zombie-behaviour B1. The options 1, 2 and 3 make every zombie one kind.
	#[test]
	fn a_fixed_speed_option_makes_every_zombie_that_kind() {
		for (option, kind) in [
			(SpeedOption::Sprinters, SpeedKind::Sprinter),
			(SpeedOption::FastShamblers, SpeedKind::FastShambler),
			(SpeedOption::Shamblers, SpeedKind::Shambler),
		] {
			let stats = many(
				ZombieLore {
					speed: option,
					..ZombieLore::STOCK
				},
				200,
			);
			assert!(stats.iter().all(|s| s.kind == kind));
		}
	}

	// spec: zombie-behaviour B1 (439 fast shamblers and 448 shamblers of 887, never a sprinter).
	#[test]
	fn the_stock_random_speed_is_an_even_split_without_sprinters() {
		let stats = many(ZombieLore::STOCK, 4000);
		assert!(stats.iter().all(|s| s.kind != SpeedKind::Sprinter));
		let fast = share(&stats, |s| s.kind == SpeedKind::FastShambler);
		// 5 sigma of a fair coin over 4000 draws
		assert!((fast - 0.5).abs() < 5.0 * 0.5 / (4000f64).sqrt(), "{fast}");
	}

	// spec: zombie-behaviour B4. Sight and hearing 5 give 2 or 3; 4 gives 1, 2 or 3.
	#[test]
	fn random_acuity_options_draw_from_their_sets() {
		let stock = many(ZombieLore::STOCK, 1000);
		assert!(stock.iter().all(|s| (2..=3).contains(&s.sight) && (2..=3).contains(&s.hearing)));
		assert!(stock.iter().any(|s| s.sight == 2) && stock.iter().any(|s| s.sight == 3));
		let any = many(
			ZombieLore {
				hearing: AcuityOption::Random,
				..ZombieLore::STOCK
			},
			1000,
		);
		for value in 1..=3 {
			assert!(any.iter().any(|s| s.hearing == value));
		}
	}

	// spec: zombie-behaviour B2. Strength 1 gives 5, 2 gives 3, 3 gives 1 for every zombie.
	#[test]
	fn the_strength_option_sets_the_thump_damage() {
		for (option, damage) in [(1, 5), (2, 3), (3, 1)] {
			let stats = many(
				ZombieLore {
					strength_option: option,
					..ZombieLore::STOCK
				},
				50,
			);
			assert!(stats.iter().all(|s| s.strength == damage));
		}
	}

	// spec: client-rates Z1. A crawler walks at 0.675 whatever the speed option.
	#[test]
	fn a_crawler_walks_at_the_crawler_speed() {
		let speeds = SpeedTunables::default();
		let mut rng = WorldRng::from_seed(1);
		let lore = ZombieLore {
			speed: SpeedOption::Sprinters,
			..ZombieLore::STOCK
		};
		assert_eq!(draw_stats(&lore, true, &speeds, &mut rng).walk_speed, 0.675);
	}

	// spec: client-rates Z1. Each kind's speed is one of its measured walk-type speeds.
	#[test]
	fn walk_speeds_are_the_measured_walk_type_speeds() {
		let fast = many(
			ZombieLore {
				speed: SpeedOption::FastShamblers,
				..ZombieLore::STOCK
			},
			400,
		);
		let measured = [1.217, 1.269, 1.428, 1.459];
		assert!(fast.iter().all(|s| measured.contains(&s.walk_speed)));
		for speed in measured {
			assert!(fast.iter().any(|s| s.walk_speed == speed));
		}
	}

	// spec: zombie-behaviour B1 and animation-state AS-Z: each kind's walk type has the name the animation set picks the gait by, and its speed.
	#[test]
	fn each_walk_type_has_its_name_and_its_own_speed() {
		let speeds = SpeedTunables::default();
		let kinds = [
			(
				SpeedOption::FastShamblers,
				vec![("1", 1.217), ("3", 1.269), ("4", 1.428), ("5", 1.459)],
			),
			(SpeedOption::Shamblers, vec![("slow1", 0.469), ("slow2", 0.639), ("slow3", 0.425)]),
			(SpeedOption::Sprinters, vec![("sprint1", 3.63)]),
		];
		for (option, types) in kinds {
			let drawn = many(
				ZombieLore {
					speed: option,
					..ZombieLore::STOCK
				},
				300,
			);
			assert!(drawn.iter().all(|s| types.contains(&(s.walk_type, s.walk_speed))));
			for expected in &types {
				assert!(drawn.iter().any(|s| (s.walk_type, s.walk_speed) == *expected));
			}
		}
		let mut rng = WorldRng::from_seed(1);
		let crawler = draw_stats(&ZombieLore::STOCK, true, &speeds, &mut rng);
		assert_eq!(crawler.walk_type, "crawler");
	}
}
