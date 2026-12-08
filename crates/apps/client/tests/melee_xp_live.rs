//! The experience of a melee hit in the played game and the Lua events of the hit (task WPN-8b; spec sim/weapon-melee.md WM16, WM18, WM19): the shipped handler of
//! `OnWeaponHitXp` awards the weapon's category perk, Strength and Fitness through the engine's `addXp`, the engine adds Strength 2 for a hit that leaves its
//! target alive, and the events of the hit fire in order with their arguments. The shipped Lua runs as shipped.

#[path = "common/melee_game.rs"]
mod melee_game;

use std::collections::BTreeMap;

use melee_game::{Game, SETUP, started_in_debug};

/// What every scenario records: the events of a hit in order (each as a line of text), and the arguments of each `OnWeaponHitXp`.
const RECORDER: &str = r#"
PZR_EV, PZR_HITS, PZR_CHARS = {}, {}, {}
local function add(text) PZR_EV[#PZR_EV + 1] = text end
Events.OnHitZombie.Add(function(z, a, part, w) add('OnHitZombie:' .. tostring(part) .. ':' .. w:getType()) end)
Events.OnWeaponHitCharacter.Add(function(a, t, w, d) PZR_CHARS[#PZR_CHARS + 1] = d add('OnWeaponHitCharacter:' .. w:getType() .. ':' .. d) end)
Events.OnPlayerGetDamage.Add(function(t, kind, d) add('OnPlayerGetDamage:' .. kind .. ':' .. d) end)
Events.OnZombieDead.Add(function(z)
	local inventory = z:getInventory()
	add('OnZombieDead:inventory=' .. tostring(inventory ~= nil) .. ':items=' .. (inventory and inventory:getItems():size() or -1))
end)
Events.OnWeaponHitXp.Add(function(a, w, t, d, c)
	add('OnWeaponHitXp:' .. w:getType())
	PZR_HITS[#PZR_HITS + 1] = { d = d, c = c, last = a:getLastHitCount(), endurance = a:getStats():get(CharacterStat.ENDURANCE) }
end)
Events.AddXP.Add(function(a, perk, amount) add('AddXP:' .. tostring(perk) .. ':' .. amount) end)
Events.LevelPerk.Add(function(a, perk, level, gained) add('LevelPerk:' .. tostring(perk) .. ':' .. level .. ':' .. tostring(gained)) end)
function PZR_EV_TEXT() local s = table.concat(PZR_EV, ' ') PZR_EV = {} return s end
function PZR_HITS_TEXT()
	local parts = {}
	for _, hit in ipairs(PZR_HITS) do parts[#parts + 1] = hit.d .. ',' .. hit.c .. ',' .. hit.last .. ',' .. hit.endurance end
	PZR_HITS = {}
	return table.concat(parts, ' ')
end
function PZR_CHARS_TEXT()
	local text = table.concat(PZR_CHARS, ' ')
	PZR_CHARS = {}
	return text
end
function PZR_XP_TEXT()
	local parts = {}
	for name, perk in pairs(Perks) do
		local ok, points = pcall(function() return p:getXp():getXP(perk) end)
		if ok and type(points) == 'number' then parts[#parts + 1] = name .. '=' .. points end
	end
	return table.concat(parts, ' ')
end
"#;

/// The golden run of the experience block, the stock's `wpn3_xp-*` under `.local/golden/wpn_probes3`: one row per swing, with its events as text.
fn stock_swing_rows() -> Option<Vec<serde_json::Value>> {
	let runs = pz_core::local_config::repo_root().join(".local/golden/wpn_probes3");
	let run = std::fs::read_dir(runs)
		.ok()?
		.filter_map(Result::ok)
		.find(|entry| entry.file_name().to_string_lossy().starts_with("wpn3_xp-"))?;
	let text = std::fs::read_to_string(run.path().join("mod_output.jsonl")).ok()?;
	let rows: Vec<serde_json::Value> = text
		.lines()
		.filter_map(|line| serde_json::from_str(line).ok())
		.filter(|row: &serde_json::Value| row["ev"] == "m1_swing")
		.collect();
	(!rows.is_empty()).then_some(rows)
}

/// What the golden's events of one swing say, as the names of the events of the hits in order: the character events, `addxp:Perk`, `levelperk:Perk`, `hitxp`,
/// `zombiedead` (the swing's own, the heavy load and the animation events left out).
fn stock_event_names(row: &serde_json::Value) -> Vec<String> {
	let text = row["events"].as_str().unwrap_or_default();
	text.split_whitespace()
		.filter_map(|token| {
			let (name, rest) = token.split_once('@')?;
			let arguments: Vec<&str> = rest.split(':').skip(1).collect();
			match name {
				"hitzombie" | "hitchar" | "hitxp" | "zombiedead" => Some(name.to_owned()),
				"getdamage" if arguments.first() == Some(&"WEAPONHIT") => Some(name.to_owned()),
				"addxp" | "levelperk" => Some(format!("{name}:{}", arguments.first()?)),
				_ => None,
			}
		})
		.collect()
}

/// What the events of ours say, in the stock's words (`stock_event_names`).
fn our_event_names(events: &[String]) -> Vec<String> {
	events
		.iter()
		.filter_map(|event| {
			let mut parts = event.split(':');
			let name = match parts.next()? {
				"OnHitZombie" => "hitzombie",
				"OnWeaponHitCharacter" => "hitchar",
				"OnPlayerGetDamage" => "getdamage",
				"OnWeaponHitXp" => "hitxp",
				"OnZombieDead" => "zombiedead",
				"AddXP" => return Some(format!("addxp:{}", short_perk(parts.next()?))),
				"LevelPerk" => return Some(format!("levelperk:{}", short_perk(parts.next()?))),
				_ => return None,
			};
			Some(name.to_owned())
		})
		.collect()
}

/// The perk's name without the class it prints with (`Perks.Strength`).
fn short_perk(text: &str) -> &str {
	text.rsplit('.').next().unwrap_or(text)
}

/// The Maintenance amount (before nothing: the amount the event carries, after the boost) of the events of one swing, if it awarded any.
fn maintenance_amount(events: &[String]) -> Option<f64> {
	events.iter().find_map(|event| {
		let mut parts = event.split(':');
		(parts.next() == Some("AddXP") && short_perk(parts.next()?) == "Maintenance")
			.then(|| parts.next()?.parse().ok())
			.flatten()
	})
}

/// The experience of each skill by name.
type Experience = BTreeMap<String, f64>;

/// One event `OnWeaponHitXp` as the recorder saw it.
#[derive(Debug, Clone, Copy)]
struct HitEvent {
	damage: f64,
	count: f64,
	last_hit_count: f64,
	endurance: f64,
}

/// Endurance above which the shipped handler trains Fitness (the stock's `getEnduranceWarning`).
const ENDURANCE_WARNING: f64 = 0.5;
/// The most Blunt-like experience one hit can add before the boost: `min(0.9 D, 3)`.
const MOST_RAW_EXPERIENCE: f64 = 3.0;
/// What an untrained skill's boost makes of the raw amount.
const UNTRAINED_BOOST: f64 = 0.25;

impl Game {
	fn experience(&self) -> Experience {
		self.text("PZR_XP_TEXT()")
			.split_whitespace()
			.filter_map(|pair| pair.split_once('='))
			.filter_map(|(name, points)| Some((name.to_owned(), points.parse().ok()?)))
			.collect()
	}

	/// The events since the last call, in order.
	fn events(&self) -> Vec<String> {
		self.text("PZR_EV_TEXT()").split_whitespace().map(str::to_owned).collect()
	}

	/// The `OnWeaponHitXp` events since the last call.
	fn hit_events(&self) -> Vec<HitEvent> {
		self.text("PZR_HITS_TEXT()")
			.split_whitespace()
			.map(|line| {
				let numbers: Vec<f64> =
					line.split(',').map(|number| number.parse().expect("a number")).collect();
				HitEvent {
					damage: numbers[0],
					count: numbers[1],
					last_hit_count: numbers[2],
					endurance: numbers[3],
				}
			})
			.collect()
	}

	/// The damage of each `OnWeaponHitCharacter` since the last call: the damage number of the hit while the zombie was hit fewer than four times.
	fn character_hit_damages(&self) -> Vec<f64> {
		self.text("PZR_CHARS_TEXT()")
			.split_whitespace()
			.map(|damage| damage.parse().expect("a number"))
			.collect()
	}

	/// Takes the zombies away, places one `east` squares east of the player with `words`, and swings once at it; the updates after the swing let the hit land.
	fn swing_at_fresh_zombie(
		&mut self,
		east: f64,
		words: &str,
	) {
		assert!(self.menu.current_game_mut().expect("the game").give_zombie_commands("clear"));
		self.place_zombie(east, words);
		let seen = self.swing();
		assert!(seen.hit_point.is_some(), "the swing reached its collision moment: {seen:?}");
		self.frames_aiming(8, true, false);
		// the melee delay of the swing runs out before the next press
		self.frames_aiming(30, true, false);
	}

	fn set_multi_hit(
		&self,
		on: bool,
	) {
		let game = self.menu.current_game().expect("the game");
		game.runner()
			.resources
			.write::<pz_actors::SimOptions>()
			.expect("the options")
			.multi_hit_zombies = on;
	}
}

fn started_with_recorder() -> Option<Game> {
	let game = started_in_debug()?;
	game.lua(SETUP);
	game.lua(RECORDER);
	Some(game)
}

fn gain(
	before: &Experience,
	after: &Experience,
	perk: &str,
) -> f64 {
	after.get(perk).copied().unwrap_or(0.0) - before.get(perk).copied().unwrap_or(0.0)
}

/// One weapon of the gate of (b): the item to make, whether it is in both hands, how far east a zombie stands to be in reach, the perk it trains and whether
/// a hit that leaves the target alive trains Strength 2.
struct Weapon {
	item: &'static str,
	/// The weapon's name in the golden's tags (`xp.bat`).
	label: &'static str,
	both: bool,
	distance: f64,
	perk: &'static str,
	survivor_strength: bool,
	/// The endurance the series starts at: a series that starts near 0.5 crosses the Fitness gate.
	start_endurance: f64,
	/// The weapon's hits can earn Maintenance experience (not the plank, whose script carries the tag `nomaintenancexp`), and the amount one earns after the
	/// boost of an untrained skill: `0.25 x 2 x min(1, 10 / ConditionLowerChanceOneIn)`.
	checked_for_wear: bool,
	maintenance_amount: f64,
}

const WEAPONS: [Weapon; 7] = [
	Weapon {
		item: "Base.BaseballBat",
		label: "bat",
		both: true,
		distance: 1.0,
		perk: "Blunt",
		survivor_strength: true,
		start_endurance: 1.0,
		checked_for_wear: true,
		maintenance_amount: 0.25,
	},
	Weapon {
		item: "Base.Axe",
		label: "axe",
		both: true,
		distance: 1.0,
		perk: "Axe",
		survivor_strength: true,
		start_endurance: 0.6,
		checked_for_wear: true,
		maintenance_amount: 0.142857,
	},
	Weapon {
		item: "Base.Machete",
		label: "machete",
		both: false,
		distance: 1.0,
		perk: "LongBlade",
		survivor_strength: false,
		start_endurance: 1.0,
		checked_for_wear: true,
		maintenance_amount: 0.2,
	},
	Weapon {
		item: "Base.KitchenKnife",
		label: "knife",
		both: false,
		distance: 0.9,
		perk: "SmallBlade",
		survivor_strength: false,
		start_endurance: 1.0,
		checked_for_wear: true,
		maintenance_amount: 0.5,
	},
	Weapon {
		item: "Base.Hammer",
		label: "hammer",
		both: false,
		distance: 1.0,
		perk: "SmallBlunt",
		survivor_strength: true,
		start_endurance: 1.0,
		checked_for_wear: true,
		maintenance_amount: 0.166667,
	},
	Weapon {
		item: "Base.SpearCrafted",
		label: "spear",
		both: true,
		distance: 1.3,
		perk: "Spear",
		survivor_strength: false,
		start_endurance: 1.0,
		checked_for_wear: true,
		maintenance_amount: 0.5,
	},
	Weapon {
		item: "Base.Plank",
		label: "plank",
		both: true,
		distance: 1.0,
		perk: "Blunt",
		survivor_strength: false,
		start_endurance: 1.0,
		checked_for_wear: false,
		maintenance_amount: 0.0,
	},
];

const SWINGS: usize = 20;
/// The stock's own 120 swings earned Maintenance 60 times: 60 plus or minus 11.
const MAINTENANCE_LEAST: usize = 49;
const MAINTENANCE_MOST: usize = 71;
/// The category perks the shipped handler can award.
const CATEGORY_PERKS: [&str; 6] =
	["Axe", "Blunt", "LongBlade", "SmallBlade", "SmallBlunt", "Spear"];

// ledger: weapon.melee.xp.001, weapon.melee.xp.002, weapon.melee.events.001, weapon.wear.xp.001
// spec weapon-melee WM16, WM19: each weapon trains the perk of its categories by min(0.9 D, 3) times the boost of an untrained skill, Fitness while the endurance
// is above 0.5, Strength by the last hit count and, for a weapon that does not switch it off, 2 more; no other skill moves.
#[test]
fn the_shipped_handler_awards_the_category_perk_fitness_and_strength_of_each_weapon() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	let mut wrong = Vec::new();
	let mut earned = 0;
	let mut swings_checked = 0;
	for weapon in &WEAPONS {
		game.lua(&format!(
			"PZR_W = instanceItem('{}') p:getInventory():AddItem(PZR_W)",
			weapon.item
		));
		game.ready_weapon("PZR_W", weapon.both);
		game.lua(&format!("p:getStats():set(CharacterStat.ENDURANCE, {})", weapon.start_endurance));
		let before = game.experience();
		let _ = game.events();
		let _ = game.character_hit_damages();
		let mut sequences = Vec::new();
		for _ in 0..SWINGS {
			game.swing_at_fresh_zombie(weapon.distance, "health=1000");
			sequences.push(game.events());
		}
		let after = game.experience();
		let hits = game.hit_events();
		let told = game.character_hit_damages();
		// the damage number of the experience event is the one of the character-hit event, to 1e-4 (a fresh zombie each swing: no hit-counter inflation)
		let agree = told.len() == hits.len()
			&& told.iter().zip(&hits).all(|(told, hit)| (told - hit.damage).abs() < 1e-4);
		if !agree {
			wrong.push(format!(
				"{}: the damage of OnWeaponHitXp {hits:?} against OnWeaponHitCharacter {told:?}",
				weapon.item
			));
		}
		if hits.len() != SWINGS {
			wrong.push(format!("{}: {} hit events in {SWINGS} swings", weapon.item, hits.len()));
			continue;
		}
		check_awards(weapon, &before, &after, &hits, &mut wrong);
		check_maintenance(weapon, &before, &after, &sequences, &mut wrong);
		check_against_the_stock(weapon, &sequences, &mut wrong);
		earned += sequences.iter().filter(|events| weapon.checked_for_wear && maintenance_amount(events).is_some()).count();
		swings_checked += if weapon.checked_for_wear { SWINGS } else { 0 };
	}
	// the stock's own count: 60 of 120 swings (60 +- 11 is two standard deviations)
	if swings_checked > 0 && !(MAINTENANCE_LEAST..=MAINTENANCE_MOST).contains(&earned) {
		wrong.push(format!("{earned} of {swings_checked} swings earned Maintenance experience"));
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
	let raised =
		game.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
	assert!(raised.is_empty(), "handlers raised: {raised:?}");
}

fn check_awards(
	weapon: &Weapon,
	before: &Experience,
	after: &Experience,
	hits: &[HitEvent],
	wrong: &mut Vec<String>,
) {
	let label = weapon.item;
	eprintln!(
		"{label}: {} gained {:.4}, Strength {:.3}, Fitness {:.3}, endurance at the events {:.3} to {:.3}",
		weapon.perk,
		gain(before, after, weapon.perk),
		gain(before, after, "Strength"),
		gain(before, after, "Fitness"),
		hits.iter().map(|hit| hit.endurance).fold(f64::MAX, f64::min),
		hits.iter().map(|hit| hit.endurance).fold(f64::MIN, f64::max),
	);
	if hits.iter().any(|hit| hit.count != 1.0 || hit.last_hit_count != 1.0) {
		wrong.push(format!(
			"{label}: the count and the last hit count are 1 for one target: {hits:?}"
		));
	}
	check_experience_per_hit_against_the_stock(weapon, hits, wrong);
	let expected_perk: f64 =
		hits.iter().map(|hit| UNTRAINED_BOOST * (0.9 * hit.damage).min(MOST_RAW_EXPERIENCE)).sum();
	let got_perk = gain(before, after, weapon.perk);
	if (got_perk - expected_perk).abs() > 1e-3 * SWINGS as f64 {
		wrong.push(format!("{label}: {} gained {got_perk}, expected {expected_perk}", weapon.perk));
	}
	for perk in CATEGORY_PERKS.into_iter().filter(|perk| *perk != weapon.perk) {
		let moved = gain(before, after, perk);
		if moved != 0.0 {
			wrong.push(format!("{label}: {perk} moved by {moved}"));
		}
	}
	let fitness_hits = hits.iter().filter(|hit| hit.endurance > ENDURANCE_WARNING).count() as f64;
	let got_fitness = gain(before, after, "Fitness");
	if (got_fitness - fitness_hits).abs() > 1e-3 {
		wrong.push(format!("{label}: Fitness gained {got_fitness}, expected {fitness_hits}"));
	}
	let survivor = if weapon.survivor_strength {
		2.0
	} else {
		0.0
	};
	let expected_strength = hits.len() as f64 * (1.0 + survivor);
	let got_strength = gain(before, after, "Strength");
	if (got_strength - expected_strength).abs() > 1e-3 * SWINGS as f64 {
		wrong
			.push(format!("{label}: Strength gained {got_strength}, expected {expected_strength}"));
	}
	let others: Vec<String> = after
		.keys()
		.filter(|name| {
			!CATEGORY_PERKS.contains(&name.as_str())
				&& !["Fitness", "Strength", "Maintenance"].contains(&name.as_str())
		})
		.filter(|name| gain(before, after, name) != 0.0)
		.cloned()
		.collect();
	if !others.is_empty() {
		wrong.push(format!("{label}: other skills moved: {others:?}"));
	}
}

/// The raw experience of one hit, before the boost of an untrained skill: `min(0.9 D, 3)`.
fn raw_experience(damage: f64) -> f64 {
	(0.9 * damage).min(MOST_RAW_EXPERIENCE)
}

/// The mean of the values and the standard error of the mean.
fn mean_and_error(values: &[f64]) -> (f64, f64) {
	let mean = values.iter().sum::<f64>() / values.len() as f64;
	let variance = values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() as f64 - 1.0);
	(mean, (variance / values.len() as f64).sqrt())
}

/// How many standard errors the means of ours and the stock's may lie apart.
const EXPERIENCE_WINDOW: f64 = 3.0;

/// WM8a, WM16 against the golden `wpn3_xp`: the raw category experience of a hit, `min(0.9 D, 3)`, averages what the stock's 20 swings gave (bat 1.50, hammer
/// 1.08, knife 0.73, spear 1.79, plank 0.85, machete 2.83), within 3 standard errors of the two. The axe series starts below full endurance and is left out.
/// Nothing is checked when the golden is not there.
fn check_experience_per_hit_against_the_stock(
	weapon: &Weapon,
	hits: &[HitEvent],
	wrong: &mut Vec<String>,
) {
	if weapon.start_endurance < 1.0 {
		return;
	}
	let Some(rows) = stock_swing_rows() else {
		return;
	};
	let tag = format!("xp.{}", weapon.label);
	let stock: Vec<f64> = rows
		.iter()
		.filter(|row| row["tag"].as_str() == Some(tag.as_str()))
		.filter_map(|row| row["hits"].as_str()?.split(',').next()?.parse::<f64>().ok())
		.map(raw_experience)
		.collect();
	if stock.len() < 2 {
		return;
	}
	let ours: Vec<f64> = hits.iter().map(|hit| raw_experience(hit.damage)).collect();
	let ((ours_mean, ours_error), (stock_mean, stock_error)) =
		(mean_and_error(&ours), mean_and_error(&stock));
	let z = (stock_mean - ours_mean) / ours_error.hypot(stock_error);
	eprintln!(
		"{}: the raw experience per hit {ours_mean:.2} +- {ours_error:.2}, the stock's {stock_mean:.2} +- {stock_error:.2} ({z:+.2} standard errors)",
		weapon.item
	);
	if z.abs() > EXPERIENCE_WINDOW {
		wrong.push(format!("{}: the raw experience per hit is {z:+.2} standard errors from the stock's", weapon.item));
	}
}

/// WW8, measured: every Maintenance award of a weapon is the table's amount, none for a weapon with the tag, and the skill gains the sum of them.
fn check_maintenance(
	weapon: &Weapon,
	before: &Experience,
	after: &Experience,
	sequences: &[Vec<String>],
	wrong: &mut Vec<String>,
) {
	let amounts: Vec<f64> = sequences.iter().filter_map(|events| maintenance_amount(events)).collect();
	if amounts.iter().any(|amount| (amount - weapon.maintenance_amount).abs() > 1e-3) {
		wrong.push(format!("{}: Maintenance amounts {amounts:?}, the table's {}", weapon.item, weapon.maintenance_amount));
	}
	if !weapon.checked_for_wear && !amounts.is_empty() {
		wrong.push(format!("{}: a weapon with the tag nomaintenancexp earned Maintenance {amounts:?}", weapon.item));
	}
	let gained = gain(before, after, "Maintenance");
	if (gained - amounts.iter().sum::<f64>()).abs() > 1e-3 {
		wrong.push(format!("{}: Maintenance gained {gained}, the events carry {amounts:?}", weapon.item));
	}
}

/// WM16, WM18, WM19 against the golden `wpn3_xp`: every swing's events, with the `AddXP` of each perk in its place, are in the stock's order: the shape of each of
/// ours is one the stock made for this weapon. Nothing is checked when the golden is not there.
fn check_against_the_stock(
	weapon: &Weapon,
	sequences: &[Vec<String>],
	wrong: &mut Vec<String>,
) {
	let Some(rows) = stock_swing_rows() else {
		eprintln!("skipped the comparison with the stock: no run `wpn3_xp-*` under .local/golden/wpn_probes3");
		return;
	};
	let tag = format!("xp.{}", weapon.label);
	// a series that starts at a low endurance crosses the Fitness gate: the Fitness award is left out of both sides
	let comparable = |names: Vec<String>| -> Vec<String> {
		names
			.into_iter()
			.filter(|name| weapon.start_endurance >= 1.0 || name != "addxp:Fitness")
			.collect()
	};
	let stock: std::collections::BTreeSet<Vec<String>> = rows
		.iter()
		.filter(|row| row["tag"].as_str() == Some(tag.as_str()))
		.map(|row| comparable(stock_event_names(row)))
		.collect();
	for events in sequences {
		let ours = comparable(our_event_names(events));
		if !stock.contains(&ours) {
			wrong.push(format!("{}: ours {ours:?} is not one of the stock's {stock:?}", weapon.item));
			return;
		}
	}
}

/// One swing of `item` (in both hands) at zombies placed at the golden's places, east and south of the player in tiles; the events of the swing and the
/// Strength it gave.
fn swing_at_zombies(
	game: &mut Game,
	places: &[(f64, f64)],
) -> (Vec<String>, f64) {
	assert!(game.menu.current_game_mut().expect("the game").give_zombie_commands("clear"));
	for (east, south) in places {
		let line = format!("place {east} {south} facing=180 health=1000");
		assert!(game.menu.current_game_mut().expect("the game").give_zombie_commands(&line));
	}
	game.frames(10);
	// the stock rests the character before each swing
	game.lua("p:getStats():set(CharacterStat.ENDURANCE, 1.0)");
	let before = game.experience();
	let _ = game.events();
	let seen = game.swing();
	assert!(seen.hit_point.is_some(), "{seen:?}");
	game.frames_aiming(8, true, false);
	game.frames_aiming(30, true, false);
	let events = game.events();
	let strength = gain(&before, &game.experience(), "Strength");
	(events, strength)
}

/// The stock's events of the swings tagged `tag` (the golden's `xpmulti` blocks), without Maintenance (it comes with chance 1 in 2).
fn stock_shapes_without_maintenance(tag: &str) -> Option<std::collections::BTreeSet<Vec<String>>> {
	let rows = stock_swing_rows()?;
	Some(
		rows.iter()
			.filter(|row| row["tag"].as_str() == Some(tag))
			.map(|row| without_maintenance(stock_event_names(row)))
			.collect(),
	)
}

fn without_maintenance(names: Vec<String>) -> Vec<String> {
	names.into_iter().filter(|name| name != "addxp:Maintenance").collect()
}

/// `swings` swings at the golden's places with the item the Lua expression `item` names: each swing's events are one of the stock's shapes for `tag` (one
/// target's whole sequence after the other's), each event's last hit count is `targets`, and the Strength is `targets x (targets + 2)`.
fn check_multi_hit_swings(
	game: &mut Game,
	(item, tag): (&str, &str),
	places: &[(f64, f64)],
	swings: usize,
) {
	let targets = places.len();
	game.set_multi_hit(true);
	game.ready_weapon(item, true);
	let stock = stock_shapes_without_maintenance(tag);
	for number in 0..swings {
		let (events, strength) = swing_at_zombies(game, places);
		let hits = game.hit_events();
		assert_eq!(hits.len(), targets, "swing {number}: {events:?}");
		assert!(
			hits.iter().all(|hit| hit.count == 1.0 && hit.last_hit_count == targets as f64),
			"swing {number}: {hits:?}"
		);
		assert!((strength - (targets * (targets + 2)) as f64).abs() < 1e-3, "swing {number}: Strength {strength}");
		let ours = without_maintenance(our_event_names(&events));
		let by_target: Vec<&str> = ours.iter().map(String::as_str).filter(|name| !name.starts_with("addxp")).collect();
		let expected: Vec<&str> = ["hitzombie", "hitchar", "getdamage", "hitxp"].repeat(targets);
		assert_eq!(by_target, expected, "swing {number}: one target's sequence after the other's");
		if let Some(stock) = &stock {
			assert!(stock.contains(&ours), "swing {number}: ours {ours:?} is not one of the stock's {stock:?}");
		}
	}
}

// ledger: weapon.melee.xp.001, weapon.melee.events.001
// spec weapon-melee WM16 (e), WM18; golden `wpn3_xp` `xpmulti.two.on`: two zombies in reach (MultiHitZombies) give two events, Strength 2 in each by the last hit
// count, and one target's whole sequence comes after the other's.
#[test]
fn two_zombies_in_reach_give_two_events_one_target_after_the_other_as_the_stock_does() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.lua("PZR_W = instanceItem('Base.BaseballBat') p:getInventory():AddItem(PZR_W)");
	// the stock's places: the nearer zombie 1.085 tiles ahead, the other 1.36 tiles at 21 degrees
	check_multi_hit_swings(&mut game, ("PZR_W", "xpmulti.two.on"), &[(1.085, -0.05), (1.26, 0.5)], 10);
}

// ledger: weapon.melee.xp.001, weapon.melee.events.001
// spec weapon-melee WM16 (e), WM18; golden `wpn3_xp` `xpmulti.three_sledge.on`: the sledgehammer's list holds three: three events, last hit count 3, Strength 15.
#[test]
fn three_zombies_in_reach_of_the_sledgehammer_give_three_events_one_target_after_the_other() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.lua("PZR_W = instanceItem('Base.Sledgehammer') p:getInventory():AddItem(PZR_W)");
	// the stock's places: 1.1 tiles ahead, and two 1.47 tiles at 18 degrees to either side
	check_multi_hit_swings(&mut game, ("PZR_W", "xpmulti.three_sledge.on"), &[(1.1, 0.01), (1.4, 0.45), (1.4, -0.45)], 5);
}

// ledger: weapon.melee.xp.001, weapon.melee.xp.002, weapon.melee.events.001
// spec weapon-melee WM16 (a), WM18, WM19: a shove at a standing zombie fires the hit events with the bare-hands weapon, no experience event, and gives Strength 2.
#[test]
fn a_shove_fires_no_experience_event_and_gives_strength_two() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_the_bat();
	let before = game.experience();
	let _ = game.events();
	game.swing_at_fresh_zombie(0.4, "health=1000");
	let events = game.events();
	let after = game.experience();
	assert!(!events.iter().any(|event| event.starts_with("OnWeaponHitXp")), "{events:?}");
	assert!(
		events
			.iter()
			.any(|event| event.starts_with("OnHitZombie:") && event.ends_with(":BareHands")),
		"{events:?}"
	);
	assert!(
		events.iter().any(|event| event.starts_with("OnWeaponHitCharacter:BareHands")),
		"{events:?}"
	);
	assert!((gain(&before, &after, "Strength") - 2.0).abs() < 1e-3, "{before:?} {after:?}");
	assert_eq!(gain(&before, &after, "Blunt"), 0.0);
	assert_eq!(gain(&before, &after, "Fitness"), 0.0);
}

// ledger: weapon.melee.events.001, weapon.melee.xp.002
// spec weapon-melee WM18, WM19: a killing hit fires its events in order, the zombie has its inventory when it dies, and the kill gives no survivor Strength.
#[test]
fn a_killing_hit_fires_its_events_in_order_and_gives_no_survivor_strength() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_the_bat();
	let before = game.experience();
	let _ = game.events();
	game.swing_at_fresh_zombie(1.0, "health=0.01");
	let events = game.events();
	let names: Vec<&str> = events
		.iter()
		.map(|event| event.split(':').next().unwrap_or_default())
		.filter(|name| !matches!(*name, "AddXP" | "LevelPerk"))
		.collect();
	assert_eq!(
		names,
		[
			"OnHitZombie",
			"OnWeaponHitCharacter",
			"OnPlayerGetDamage",
			"OnZombieDead",
			"OnWeaponHitXp"
		],
		"{events:?}"
	);
	// D1581: the dying zombie's inventory holds the garments it was dressed in (the stock's kills held 5 to 8; a `Generic01` zombie of ours wears 4 to 10)
	let items = events
		.iter()
		.find_map(|event| event.strip_prefix("OnZombieDead:inventory=true:items="))
		.and_then(|count| count.parse::<usize>().ok());
	assert!(items.is_some_and(|count| (4..=10).contains(&count)), "the garments of the dead: {items:?} in {events:?}");
	// the golden's killing hits (`xpkill.bat`, zombie health 0.05): the same order, with the awards of the handler after the death and no survivor's Strength
	if let Some(stock) = stock_shapes_without_maintenance("xpkill.bat") {
		let ours = without_maintenance(our_event_names(&events));
		assert!(stock.contains(&ours), "ours {ours:?} is not one of the stock's {stock:?}");
	}
	let after = game.experience();
	// the handler's own Strength for the one character hit, and no survivor's 2
	assert!((gain(&before, &after, "Strength") - 1.0).abs() < 1e-3, "{before:?} {after:?}");
}

// ledger: weapon.melee.xp.001
// spec weapon-melee WM19: an addition that crosses a level fires `LevelPerk` once, and `AddXP` fires once for each addition.
#[test]
fn a_hit_that_takes_blunt_over_its_first_level_fires_the_level_event_once() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_the_bat();
	game.lua("p:getXp():AddXP(Perks.Blunt, 74.9, false, false, false)");
	assert_eq!(game.text("p:getPerkLevel(Perks.Blunt)"), "0");
	let _ = game.events();
	game.swing_at_fresh_zombie(1.0, "health=1000");
	let events = game.events();
	let levels: Vec<&String> =
		events.iter().filter(|event| event.starts_with("LevelPerk:")).collect();
	assert_eq!(levels.len(), 1, "{events:?}");
	assert!(
		levels[0].ends_with("Blunt:1:true")
			|| levels[0].contains("Blunt") && levels[0].ends_with(":1:true"),
		"{levels:?}"
	);
	assert_eq!(game.text("p:getPerkLevel(Perks.Blunt)"), "1");
	// Fitness, the handler's Strength, the survivor's Strength and Blunt: four awards, four events (and the weapon check's Maintenance, one time in two)
	let awards = events
		.iter()
		.filter(|event| event.starts_with("AddXP:") && !event.contains("Maintenance"))
		.count();
	assert_eq!(awards, 4, "{events:?}");
	// the order of the stock (golden `wpn3_xp` `xplevel.bat`): Strength, Fitness, Strength, then the level, then the crossing addition's own event
	let order = without_maintenance(our_event_names(&events));
	let expected = [
		"hitzombie",
		"hitchar",
		"getdamage",
		"addxp:Strength",
		"addxp:Fitness",
		"addxp:Strength",
		"levelperk:Blunt",
		"addxp:Blunt",
		"hitxp",
	];
	assert_eq!(order, expected, "{events:?}");
	if let Some(stock) = stock_shapes_without_maintenance("xplevel.bat") {
		assert!(stock.contains(&order), "ours {order:?} is not one of the stock's {stock:?}");
	}
}
