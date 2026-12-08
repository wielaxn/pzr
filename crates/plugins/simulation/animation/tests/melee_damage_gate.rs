//! The gate of task WPN-8: 300 swings per weapon at a zombie 1.0 tile ahead through the scheduler on the install's animation data; the mean damage the hit
//! applies, for the plain and for the critical swings, lies within 3 standard errors of the model `tests/oracle/sim/model_hit.py` extended by WM6, WM7 and WM9
//! (checked by `tests/oracle/sim/check_swing_damage.py`). Weapons: the bat in both hands and in one, the axe, the knife, the machete and the sledgehammer, and
//! the bat in both hands at Blunt 7 (the perk's damage modifier 1.2).

mod support;

use std::io::Write;

use pz_actors::Inventory;
use pz_actors::Skills;
use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::combat::hit_on_zombie::{ZombieHit, hit_zombie};
use pz_actors::combat::weapon_skills::perk_of_weapon_skill;
use pz_actors::logic::perks::Perk;
use pz_core::local_config::repo_root;
use pz_entities::hecs::Entity;
use pz_items::inventory::ItemStore;
use pz_items::weapon::{WeaponScript, WeaponSkill};
use support::melee_game::{game_holding, place_target, swing};
use support::player_game::Game;

const SWINGS: usize = 300;
const DISTANCE: f64 = 1.0;

/// One weapon of the gate: a label, the item, whether it is in both hands and the perk level of its skill.
struct Row {
	label: &'static str,
	item: &'static str,
	both: bool,
	perk_level: u8,
}

const ROWS: [Row; 7] = [
	Row {
		label: "bat_both",
		item: "Base.BaseballBat",
		both: true,
		perk_level: 0,
	},
	Row {
		label: "bat_one",
		item: "Base.BaseballBat",
		both: false,
		perk_level: 0,
	},
	Row {
		label: "axe_both",
		item: "Base.Axe",
		both: true,
		perk_level: 0,
	},
	Row {
		label: "knife",
		item: "Base.KitchenKnife",
		both: false,
		perk_level: 0,
	},
	Row {
		label: "machete",
		item: "Base.Machete",
		both: false,
		perk_level: 0,
	},
	Row {
		label: "sledge_both",
		item: "Base.Sledgehammer",
		both: true,
		perk_level: 0,
	},
	Row {
		label: "bat_both_L7",
		item: "Base.BaseballBat",
		both: true,
		perk_level: 7,
	},
];

fn category_of(skill: WeaponSkill) -> &'static str {
	match skill {
		WeaponSkill::Axe => "base:axe",
		WeaponSkill::Blunt => "base:blunt",
		WeaponSkill::SmallBlunt => "base:smallblunt",
		WeaponSkill::LongBlade => "base:longblade",
		WeaponSkill::SmallBlade => "base:smallblade",
		WeaponSkill::Spear => "base:spear",
	}
}

/// The script of the weapon in the primary hand.
fn held_script(game: &Game) -> WeaponScript {
	let inventory = game
		.runner
		.world
		.get::<&Inventory>(game.player)
		.expect("inventory")
		.container;
	let items = game.runner.resources.read::<ItemStore>().expect("items");
	let held = items.primary_hand(inventory).expect("a weapon");
	items.item(held).weapon().expect("a weapon").script
}

/// The damage the hit of a report applies to the zombie, which faces the attacker and has no recent hits.
fn applied(report: &pz_actors::HitReport) -> f32 {
	hit_zombie(&ZombieHit {
		weapon: report.weapon,
		weapon_level: report.weapon_level,
		strength_level: report.strength_level,
		damage_number: report.damage_number,
		delta: report.delta,
		damage_multiplier: report.damage_multiplier,
		held_in_both_hands: report.held_in_both_hands,
		zombie_faces_attacker: true,
		recent_hits: 0,
		remote: false,
		ignore_damage: false,
	})
	.damage_applied
}

/// 300 swings of one weapon; the JSON the checker reads.
fn run(row: &Row) -> Option<serde_json::Value> {
	let mut game = game_holding(row.item, row.both)?;
	let script = held_script(&game);
	let skill = perk_of_weapon_skill(script.skill);
	let strength_level = {
		let mut skills = game
			.runner
			.world
			.get::<&mut Skills>(game.player)
			.expect("skills");
		skills.set_level_debug(skill, row.perk_level);
		skills.level(Perk::Strength)
	};
	let _zombie: Entity = place_target(&mut game, DISTANCE, 0.0, TargetPosture::Standing);
	let mut swings = Vec::new();
	for _ in 0..SWINGS {
		let seen = swing(&mut game);
		let [hit] = seen.hits.as_slice() else {
			panic!("{}: one hit a swing: {seen:?}", row.label);
		};
		swings.push(serde_json::json!({ "critical": seen.critical, "applied": applied(hit) }));
	}
	Some(serde_json::json!({
		"label": row.label,
		"desc": {
			"rec": {
				"min_damage": script.min_damage,
				"max_damage": script.max_damage,
				"two_handed": script.two_handed,
				"categories": [category_of(script.skill)],
				"max_range": script.max_range,
				"crit_multiplier": script.critical_multiplier,
				"ranged": false,
				"perk": format!("{skill:?}"),
			},
			"both": row.both,
			"strength": strength_level,
			"skill": row.perk_level,
			"perk_level": row.perk_level,
			"distance": DISTANCE,
		},
		"swings": swings,
	}))
}

// ledger: weapon.melee.roll.001, weapon.melee.roll.terms.001, weapon.melee.input.001
#[test]
fn the_mean_damage_of_300_swings_per_weapon_is_within_three_standard_errors_of_the_model() {
	let rows: Vec<Option<serde_json::Value>> = std::thread::scope(|scope| {
		let handles: Vec<_> = ROWS
			.iter()
			.map(|row| scope.spawn(move || run(row)))
			.collect();
		handles
			.into_iter()
			.map(|handle| handle.join().expect("a weapon's swings ran"))
			.collect()
	});
	let Some(rows) = rows.into_iter().collect::<Option<Vec<_>>>() else {
		return;
	};
	let kept = std::env::var_os("PZR_SWING_SAMPLES").map(std::path::PathBuf::from);
	let path = kept.clone().unwrap_or_else(|| {
		std::env::temp_dir().join(format!("pz-swing-samples-{}.json", std::process::id()))
	});
	let mut file = std::fs::File::create(&path).expect("the samples file");
	file.write_all(serde_json::to_string(&rows).expect("json").as_bytes())
		.expect("written");
	let checker = repo_root().join("tests/oracle/sim/check_swing_damage.py");
	let output = std::process::Command::new("python3")
		.arg(&checker)
		.arg(&path)
		.output();
	let Ok(output) = output else {
		eprintln!("skipped the model comparison: no python3");
		return;
	};
	if kept.is_none() {
		let _ = std::fs::remove_file(&path);
	}
	eprintln!("{}", String::from_utf8_lossy(&output.stdout));
	assert!(
		output.status.success(),
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}
