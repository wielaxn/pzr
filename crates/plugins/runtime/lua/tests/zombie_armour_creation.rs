//! The clothes of a fresh zombie in the stock's outfit `Generic01`: how many garments it wears, which, how many holes land on them when it is made and what share of
//! the hits a part of its body takes untouched (spec weapon-melee WM8a and "Measured on the stock: the zombie's clothes and the armour in the roll"; clothing-outfits
//! O6). The install is read at run time; without one the tests do nothing, and the golden test also does nothing without the stock's runs under `.local/golden`.
//!
//! The windows are the stock's own spread. The stock's creation numbers shift between its sessions by two to six times what chance inside a session of 12,000 zombies
//! gives (the cause is open, QUESTIONS `zombie.dressing.002`), so a test of 20,000 zombies of ours may not be tighter than two standard deviations between the six
//! sessions: factor 0.852 +- 0.011, bare 54.2 +- 2.4, jacket or better 23.5 +- 2.0, holes 2.92 +- 0.07, and each garment's share +- 4 points.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use pz_actors::ZombieDressing;
use pz_actors::combat::zombie_armour::{ArmourRules, HIT_PART_COUNT};
use pz_actors::looks::dressing::pinned::PinnedGarment;
use pz_actors::looks::install_world::AppearanceWorld;
use pz_core::local_config::repo_root;
use pz_core::rng::WorldRng;
use pz_lua_api::LuaHost;

const ZOMBIES: u64 = 20_000;
const OUTFIT: &str = "Generic01";
/// A factor at or below this is a jacket or better (45 and 55 percent through).
const JACKET_FACTOR: f64 = 0.551;
/// The stock's counts of garments of a `Generic01` zombie.
const FEWEST_GARMENTS: usize = 4;
const MOST_GARMENTS: usize = 10;

/// The stock's numbers (mean of six sessions of 12,000 zombies) and the window of each: two standard deviations between the sessions.
const STOCK_FACTOR: (f64, f64) = (0.852, 0.011);
const STOCK_BARE: (f64, f64) = (54.2, 2.4);
const STOCK_JACKET_OR_BETTER: (f64, f64) = (23.5, 2.0);
const STOCK_HOLES: (f64, f64) = (2.92, 0.07);
/// The stock's mean garments a zombie, 6.60 +- 0.15, of which its underwear (70.0 percent of the zombies, one garment each) is 0.70: ours has none (D1596).
const STOCK_GARMENTS_WITHOUT_UNDERWEAR: (f64, f64) = (6.60 - 0.70, 0.15);
/// A garment's share of the zombies may lie this many points from the stock's.
const SHARE_WINDOW: f64 = 4.0;
/// The stock's share of the arms and the torso (parts 2 to 7) and of the neck that no garment defends, with their window in points.
const STOCK_ARM_AND_TORSO_BARE: (f64, f64) = (31.6, 2.0);
const STOCK_NECK_BARE: (f64, f64) = (54.0, 2.0);
const FIRST_ARM_PART: usize = 2;
const LAST_TORSO_PART: usize = 7;
const NECK_PART: usize = 9;
/// The stock's neck factor behind a jacket alone: the jacket's neck counts half (script defense 25 and 10 halved, then `2 x (0.5 x 12.5 + 5)`).
const JACKET_NECK_FACTOR: f64 = 0.775;
/// How many windows of the golden's spread (standard deviations between sessions) ours may lie from the stock's mean.
const GOLDEN_SPREADS: f64 = 2.0;

/// The kinds of garment whose share the stock measured, in the order of `STOCK_SHARES`.
const KIND_NAMES: [&str; 10] = [
	"hoodie", "jumper", "jacket", "cap", "glasses", "ring", "watch", "t-shirt", "tank top", "underwear",
];
/// The stock's share of the zombies wearing each kind (percent; six sessions, 72,000 zombies).
const STOCK_SHARES: [f64; 10] = [20.9, 39.3, 49.0, 10.5, 10.3, 29.0, 31.3, 49.9, 50.1, 70.0];
const HOODIE: usize = 0;
const JUMPER: usize = 1;
const JACKET: usize = 2;
const UNDERWEAR: usize = 9;

fn dressing() -> Option<ZombieDressing> {
	let install = pz_core::local_config::oracle_install()
		.ok()
		.filter(|path| path.join("media/lua/shared").is_dir())?;
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let locations = lua.body_locations().human().expect("the Human group").clone();
	Some(ZombieDressing::new(
		Arc::new(AppearanceWorld::load(&install).expect("the appearance files load")),
		locations,
		lua.default_clothing(),
	))
}

/// Which kind of garment a worn item is: its body location (`base:sweater`) and item type (`Base.HoodieDOWN_WhiteTINT`), or none for the garments no gate names.
fn kind_of(
	location: &str,
	item_type: &str,
) -> Option<usize> {
	let place = location.rsplit(':').next()?;
	let name = item_type.rsplit('.').next()?;
	let kind = match place {
		"sweater" if name.starts_with("Hoodie") => HOODIE,
		"sweater" => JUMPER,
		"jacket" => JACKET,
		"hat" => 3,
		"eyes" => 4,
		"left_ringfinger" => 5,
		"leftwrist" => 6,
		"tshirt" => 7,
		"tanktop" => 8,
		"underwearbottom" => UNDERWEAR,
		_ => return None,
	};
	Some(kind)
}

/// One zombie as a number source saw it, ours or the stock's: its garments (body location, item type), its holes and the factor at each of the ten hit parts.
struct Zombie {
	garments: Vec<(String, String)>,
	holes: usize,
	factors: [f64; HIT_PART_COUNT],
}

/// The creation numbers of a set of zombies.
#[derive(Default)]
struct Tally {
	zombies: usize,
	garments: usize,
	garments_without_underwear: usize,
	fewest_garments: Option<usize>,
	most_garments: usize,
	two_in_a_location: usize,
	holes: usize,
	factor_sum: f64,
	bare: usize,
	jacket_or_better: usize,
	part_bare: [usize; HIT_PART_COUNT],
	kind_count: [usize; KIND_NAMES.len()],
}

impl Tally {
	fn add(
		&mut self,
		zombie: &Zombie,
	) {
		self.zombies += 1;
		let count = zombie.garments.len();
		self.garments += count;
		self.garments_without_underwear +=
			zombie.garments.iter().filter(|(place, item_type)| kind_of(place, item_type) != Some(UNDERWEAR)).count();
		self.fewest_garments = Some(self.fewest_garments.map_or(count, |fewest| fewest.min(count)));
		self.most_garments = self.most_garments.max(count);
		let mut places: Vec<&str> = zombie.garments.iter().map(|(place, _)| place.as_str()).collect();
		places.sort_unstable();
		places.dedup();
		self.two_in_a_location += usize::from(places.len() < count);
		self.holes += zombie.holes;
		for (part, &factor) in zombie.factors.iter().enumerate() {
			self.factor_sum += factor;
			let bare = factor >= 0.9999;
			self.bare += usize::from(bare);
			self.part_bare[part] += usize::from(bare);
			self.jacket_or_better += usize::from(factor <= JACKET_FACTOR);
		}
		let mut kinds: Vec<usize> = zombie
			.garments
			.iter()
			.filter_map(|(place, item_type)| kind_of(place, item_type))
			.collect();
		kinds.sort_unstable();
		kinds.dedup();
		for kind in kinds {
			self.kind_count[kind] += 1;
		}
	}

	fn pairs(&self) -> f64 {
		(self.zombies * HIT_PART_COUNT) as f64
	}

	fn percent_of_zombies(
		&self,
		count: usize,
	) -> f64 {
		100.0 * count as f64 / self.zombies as f64
	}

	fn mean_factor(&self) -> f64 {
		self.factor_sum / self.pairs()
	}

	fn bare_share(&self) -> f64 {
		100.0 * self.bare as f64 / self.pairs()
	}

	fn jacket_share(&self) -> f64 {
		100.0 * self.jacket_or_better as f64 / self.pairs()
	}

	fn mean_holes(&self) -> f64 {
		self.holes as f64 / self.zombies as f64
	}

	fn mean_garments(&self) -> f64 {
		self.garments as f64 / self.zombies as f64
	}

	/// The garments a zombie wears that are not underwear: ours has no underwear (D1596), so this is the count the two can be compared in.
	fn mean_garments_without_underwear(&self) -> f64 {
		self.garments_without_underwear as f64 / self.zombies as f64
	}

	fn part_bare_share(
		&self,
		part: usize,
	) -> f64 {
		self.percent_of_zombies(self.part_bare[part])
	}

	fn kind_share(
		&self,
		kind: usize,
	) -> f64 {
		self.percent_of_zombies(self.kind_count[kind])
	}

	/// The numbers the golden's sessions are compared in: the creation numbers, then the ten garment shares.
	fn metrics(&self) -> Vec<f64> {
		let mut numbers = vec![
			self.mean_factor(),
			self.bare_share(),
			self.jacket_share(),
			self.mean_holes(),
			self.mean_garments_without_underwear(),
		];
		numbers.extend((0..KIND_NAMES.len()).map(|kind| self.kind_share(kind)));
		numbers
	}
}

const METRIC_NAMES: [&str; 15] = [
	"factor", "bare", "jacket or better", "holes", "garments without underwear", "hoodie", "jumper", "jacket", "cap", "glasses", "ring", "watch", "t-shirt", "tank top", "underwear",
];

/// Ours: 20,000 `Generic01` zombies made as the game makes them, read once for all the tests.
fn ours() -> Option<&'static Tally> {
	static TALLY: OnceLock<Option<Tally>> = OnceLock::new();
	TALLY
		.get_or_init(|| {
			let dressing = dressing()?;
			let rules = ArmourRules::STOCK;
			let mut tally = Tally::default();
			for serial in 0..ZOMBIES {
				let clothes = dressing.dress_outfit(OUTFIT, false, &mut WorldRng::for_stream(2026, serial));
				tally.add(&Zombie {
					garments: clothes
						.worn
						.items
						.iter()
						.map(|item| (item.location.clone(), item.item_type.clone()))
						.collect(),
					holes: clothes.armour.hole_count(),
					factors: std::array::from_fn(|part| f64::from(clothes.armour.factor_at(part, &rules))),
				});
			}
			print_tally("ours", &tally);
			Some(tally)
		})
		.as_ref()
}

fn print_tally(
	who: &str,
	tally: &Tally,
) {
	eprintln!(
		"{who}: {} zombies, garments {} to {} (mean {:.3}), two in one location {}, holes {:.3}, mean factor {:.4}, bare {:.2} percent, jacket or better {:.2} percent",
		tally.zombies,
		tally.fewest_garments.unwrap_or(0),
		tally.most_garments,
		tally.mean_garments(),
		tally.two_in_a_location,
		tally.mean_holes(),
		tally.mean_factor(),
		tally.bare_share(),
		tally.jacket_share(),
	);
	let bare: Vec<String> = (0..HIT_PART_COUNT).map(|part| format!("{:.1}", tally.part_bare_share(part))).collect();
	eprintln!("{who}: bare share per part [{}]", bare.join(", "));
	let shares: Vec<String> = (0..KIND_NAMES.len())
		.map(|kind| format!("{} {:.1} (stock {:.1})", KIND_NAMES[kind], tally.kind_share(kind), STOCK_SHARES[kind]))
		.collect();
	eprintln!("{who}: garment shares {}", shares.join(", "));
}

fn assert_within(
	what: &str,
	value: f64,
	(stock, window): (f64, f64),
) {
	assert!((value - stock).abs() <= window, "{what}: {value} is not {stock} +- {window}");
}

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a: 20,000 `Generic01` zombies wear 4 to 10 garments (6.60 +- 0.15 on average, 5.90 without the underwear that ours lacks, D1596) and never two in one body location, 2.92 (+- 0.07) holes land
// on them, the factor of a hit averages 0.852 (+- 0.011) over the zombies and the ten parts, 54.2 (+- 2.4) percent of the pairs are bare and 23.5 (+- 2.0) percent are
// a jacket's or better: the stock's six sessions' means with two standard deviations between the sessions as the window.
#[test]
fn a_fresh_zombie_has_the_garments_and_holes_of_the_stock() {
	let Some(tally) = ours() else {
		return;
	};
	let fewest = tally.fewest_garments.unwrap_or(0);
	assert!(fewest >= FEWEST_GARMENTS && tally.most_garments <= MOST_GARMENTS, "garments {fewest} to {}", tally.most_garments);
	assert_eq!(tally.two_in_a_location, 0, "two garments in one body location");
	assert_within("garments a zombie without underwear", tally.mean_garments_without_underwear(), STOCK_GARMENTS_WITHOUT_UNDERWEAR);
	assert_within("holes a zombie", tally.mean_holes(), STOCK_HOLES);
	assert_within("mean factor", tally.mean_factor(), STOCK_FACTOR);
	assert_within("bare share", tally.bare_share(), STOCK_BARE);
	assert_within("jacket or better share", tally.jacket_share(), STOCK_JACKET_OR_BETTER);
}

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a: the share of zombies wearing each kind of garment is the stock's within 4 points (the stock's own sessions differ by 1 to 2.6 points sd).
// The underwear is the difference D1596 (ours has none, the stock's 70.0 percent), so it is left out here and in the golden's comparison.
#[test]
fn the_shares_of_the_kinds_of_garment_are_the_stocks() {
	let Some(tally) = ours() else {
		return;
	};
	for kind in (0..KIND_NAMES.len()).filter(|&kind| kind != UNDERWEAR) {
		assert_within(KIND_NAMES[kind], tally.kind_share(kind), (STOCK_SHARES[kind], SHARE_WINDOW));
	}
}

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a: hands and head are always bare; the arms and the torso are bare in 31.6 (+- 2) percent of the zombies, the neck in 54.0 (+- 2).
#[test]
fn the_parts_are_bare_as_often_as_the_stocks() {
	let Some(tally) = ours() else {
		return;
	};
	for part in [0, 1, 8] {
		assert_eq!(tally.part_bare_share(part), 100.0, "part {part}");
	}
	for part in FIRST_ARM_PART..=LAST_TORSO_PART {
		assert_within(&format!("bare share of part {part}"), tally.part_bare_share(part), STOCK_ARM_AND_TORSO_BARE);
	}
	assert_within("bare share of the neck", tally.part_bare_share(NECK_PART), STOCK_NECK_BARE);
}

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a, clothing D1: a jacket alone (scratch 25, bite 10) lets 0.775 of a hit through at the neck, whose defense it counts half, and 0.55 at the torso.
#[test]
fn a_jackets_neck_counts_half() {
	let Some(dressing) = dressing() else {
		return;
	};
	let jacket = [PinnedGarment {
		item_type: "Base.Jacket_WhiteTINT".to_string(),
		tint: None,
	}];
	let rules = ArmourRules::STOCK;
	let (mut neck_seen, mut torso_seen) = (0, 0);
	for serial in 0..200 {
		let clothes = dressing.dress_pinned(&jacket, &mut WorldRng::for_stream(7, serial)).expect("the jacket is dressed");
		let neck = f64::from(clothes.armour.factor_at(NECK_PART, &rules));
		let torso = f64::from(clothes.armour.factor_at(6, &rules));
		assert!(neck == 1.0 || (neck - JACKET_NECK_FACTOR).abs() < 1e-6, "neck {neck}");
		assert!(torso == 1.0 || (torso - 0.55).abs() < 1e-6, "torso {torso}");
		neck_seen += usize::from(neck < 1.0);
		torso_seen += usize::from(torso < 1.0);
	}
	assert!(neck_seen > 0 && torso_seen > 0, "a jacket without a hole is seen: neck {neck_seen}, torso {torso_seen}");
}

/// The factor of a part from the scratch and bite defense the stock's character call returned (sandbox factor 2, maximum 85, the scratch counting half).
fn stock_factor(
	scratch: f64,
	bite: f64,
) -> f64 {
	let combined = 0.5 * scratch.min(100.0) + bite.min(100.0);
	(1.0 - (combined * 2.0).min(85.0) / 100.0).abs()
}

/// One of the stock's zombie rows (`arm_z`): none when a number of it did not read.
fn stock_zombie(row: &serde_json::Value) -> Option<Zombie> {
	let defense = row["def"].as_str()?;
	let (bites, scratches) = defense.split_once(';')?;
	let numbers = |text: &str| -> Option<Vec<f64>> { text.split(',').map(|value| value.parse().ok()).collect() };
	let (bites, scratches) = (numbers(bites)?, numbers(scratches)?);
	let garments = row["worn"]
		.as_str()?
		.split(';')
		.filter(|item| !item.is_empty())
		.filter_map(|item| {
			let mut fields = item.split('|');
			Some((fields.next()?.to_string(), fields.next()?.to_string()))
		})
		.collect();
	Some(Zombie {
		garments,
		holes: usize::try_from(row["holes"].as_u64()?).ok()?,
		factors: std::array::from_fn(|part| stock_factor(scratches[part], bites[part])),
	})
}

/// The creation numbers of each stock session of `wpn_probes5` that dressed zombies (`wpn5_armour-*` and `wpn5_dress-*`); none when the runs are not there.
fn stock_sessions() -> Option<Vec<Tally>> {
	let runs: PathBuf = repo_root().join(".local/golden/wpn_probes5");
	let mut sessions = Vec::new();
	for entry in std::fs::read_dir(runs).ok()?.filter_map(Result::ok) {
		let name = entry.file_name().to_string_lossy().to_string();
		if !(name.starts_with("wpn5_armour-") || name.starts_with("wpn5_dress-")) {
			continue;
		}
		let Ok(text) = std::fs::read_to_string(entry.path().join("mod_output.jsonl")) else {
			continue;
		};
		let mut seen = std::collections::HashSet::new();
		let mut tally = Tally::default();
		for row in text.lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok()) {
			if row["ev"] != "arm_z" || !seen.insert(row["k"].to_string()) {
				continue;
			}
			if let Some(zombie) = stock_zombie(&row) {
				tally.add(&zombie);
			}
		}
		if tally.zombies > 0 {
			sessions.push(tally);
		}
	}
	(sessions.len() >= 3).then_some(sessions)
}

fn mean_and_spread(values: &[f64]) -> (f64, f64) {
	let mean = values.iter().sum::<f64>() / values.len() as f64;
	let variance = values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64;
	(mean, variance.sqrt())
}

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a, golden `.local/golden/wpn_probes5/` (WPN-PROBE-ARMOUR-1: six stock sessions of 12,000 fresh `Generic01` zombies, read through the stock's
// own character call and item getters): ours' creation numbers (garments a zombie, holes, mean factor, bare share, jacket or better share) and the share of zombies
// in each kind of garment lie within two standard deviations between the stock's sessions of the stock's mean.
#[test]
fn ours_are_the_stocks_numbers_within_the_spread_between_sessions() {
	let (Some(tally), Some(sessions)) = (ours(), stock_sessions()) else {
		return;
	};
	let per_session: Vec<Vec<f64>> = sessions.iter().map(Tally::metrics).collect();
	let ours = tally.metrics();
	let mut outside = Vec::new();
	for (index, name) in METRIC_NAMES.iter().enumerate().filter(|&(_, name)| *name != "underwear") {
		let column: Vec<f64> = per_session.iter().map(|session| session[index]).collect();
		let (mean, spread) = mean_and_spread(&column);
		eprintln!("{name}: stock {mean:.4} +- {spread:.4} between {} sessions, ours {:.4}", sessions.len(), ours[index]);
		if (ours[index] - mean).abs() > GOLDEN_SPREADS * spread {
			outside.push(format!("{name}: ours {:.4}, stock {mean:.4} +- {spread:.4}", ours[index]));
		}
	}
	assert_eq!(sessions.iter().map(|session| session.two_in_a_location).sum::<usize>(), 0, "the stock puts two garments in one location");
	assert!(outside.is_empty(), "outside {GOLDEN_SPREADS} spreads of the stock: {outside:?}");
}
