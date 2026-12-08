//! The hit cases of the combat wave (spec `sim/combat-hit.md` H1 to H5, H8: 1,267 cases) run on the rules of a hit on a zombie and
//! compared with the recorded oracle reads: damage applied, health left, hit force, stagger time, hit counter, stagger flag, dead,
//! hitting modifier and weapon level.
//!
//! The cases are committed (`tests/sim/cases/combat/hit*.jsonl`); the oracle results are golden output under `.local/golden/sim/` and
//! are never committed. Without them the test says so and passes.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use pz_actors::combat::hit_on_zombie::{
	HitKind, HitWeapon, ZombieHit, health_after, hit_zombie, hitting_mod, zombie_faces_attacker,
};
use pz_actors::combat::weapon_skills::weapon_level;
use pz_items::weapon::WeaponSkill;
use pz_probe_kit::config::repo_root;
use pz_probe_kit::files::read_json_lines;
use serde_json::Value;

/// A case file and the golden run its results are in.
const CASE_FILES: [(&str, &str); 3] =
	[("hit", "combatw"), ("hit2", "combatw4"), ("hit3", "combatw6")];
/// The reads are 32-bit floats and the products of several of them differ in the last bits.
const TOLERANCE: f64 = 1e-6;

/// The oracle reads of every case of a golden run, by case id, over all the run folders (later ones win).
fn golden_reads(run_name: &str) -> HashMap<String, Vec<Value>> {
	let dir = repo_root().join(".local/golden/sim").join(run_name);
	let mut folders: Vec<PathBuf> = fs::read_dir(&dir)
		.map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
		.unwrap_or_default();
	folders.retain(|path| path.is_dir() && path.to_string_lossy().contains("T0"));
	folders.sort();
	let mut reads = HashMap::new();
	for folder in folders {
		for line in read_json_lines(&folder.join("out.jsonl")).unwrap_or_default() {
			let ok = line["ok"].as_bool().unwrap_or(false);
			if let (true, Some(id), Some(values)) =
				(ok, line["id"].as_str(), line["reads"].as_array())
			{
				reads.insert(id.to_owned(), values.clone());
			}
		}
	}
	reads
}

fn skill_of(perk: &str) -> WeaponSkill {
	match perk {
		"Axe" => WeaponSkill::Axe,
		"SmallBlunt" => WeaponSkill::SmallBlunt,
		"LongBlade" => WeaponSkill::LongBlade,
		"SmallBlade" => WeaponSkill::SmallBlade,
		"Spear" => WeaponSkill::Spear,
		_ => WeaponSkill::Blunt,
	}
}

fn has_category(
	desc: &Value,
	category: &str,
) -> bool {
	desc["rec"]["categories"].as_array().is_some_and(|all| all.iter().any(|c| c == category))
}

/// What the rules are asked for a case, and what they read back, in the order of the oracle's reads.
fn rules_reads(desc: &Value) -> Vec<f64> {
	let rec = &desc["rec"];
	let kind = if rec["thrown"] == true {
		HitKind::Thrown
	} else if rec["ranged"] == true {
		HitKind::Ranged
	} else {
		HitKind::Melee
	};
	let skill = desc["skill"].as_u64().unwrap_or(0) as u8;
	let level = match rec["perk"].as_str() {
		Some(perk) if kind != HitKind::Ranged => weapon_level(skill_of(perk), skill),
		_ => 0,
	};
	let strength = desc["strength"].as_u64().unwrap_or(0) as u8;
	let recent_hits = desc["hit_time"].as_u64().unwrap_or(0) as u32;
	let direction_to_attacker = desc["bearing"].as_f64().unwrap_or(0.0) + 180.0;
	let hit = ZombieHit {
		weapon: HitWeapon {
			kind,
			two_handed: rec["two_handed"] == true,
			push_back: rec["push_back"].as_f64().unwrap_or(0.0) as f32,
			small_blade: has_category(desc, "base:smallblade"),
			axe: has_category(desc, "base:axe"),
		},
		weapon_level: level,
		strength_level: strength,
		damage_number: desc["damage"].as_f64().unwrap_or(0.0) as f32,
		delta: desc["delta"].as_f64().unwrap_or(1.0) as f32,
		damage_multiplier: 1.0,
		held_in_both_hands: desc["both"] == true,
		zombie_faces_attacker: zombie_faces_attacker(
			desc["face"].as_f64().unwrap_or(0.0),
			direction_to_attacker,
		),
		recent_hits,
		remote: desc["remote"] == true,
		ignore_damage: desc["ignore"] == true,
	};
	let result = hit_zombie(&hit);
	let health = health_after(desc["health"].as_f64().unwrap_or(100.0) as f32, result.health_loss);
	let counter = recent_hits + u32::from(result.adds_recent_hit);
	vec![
		f64::from(result.damage_applied),
		f64::from(health),
		f64::from(result.hit_force),
		f64::from(result.stagger_time_mod),
		f64::from(counter),
		f64::from(u8::from(result.staggers_back)),
		f64::from(u8::from(health <= 0.0)),
		f64::from(hitting_mod(strength)),
		f64::from(level),
	]
}

fn as_number(value: &Value) -> f64 {
	value
		.as_bool()
		.map_or_else(|| value.as_f64().unwrap_or(f64::NAN), |flag| f64::from(u8::from(flag)))
}

fn differs(
	oracle: f64,
	rules: f64,
) -> bool {
	(oracle - rules).abs() > TOLERANCE * oracle.abs().max(1.0)
}

#[test]
fn a_hit_on_a_zombie_reads_what_the_oracle_read() {
	let mut compared = 0;
	let mut differences = Vec::new();
	for (file, run_name) in CASE_FILES {
		let path = repo_root().join("tests/sim/cases/combat").join(format!("{file}.jsonl"));
		let (Some(cases), reads) = (read_json_lines(&path), golden_reads(run_name)) else {
			eprintln!("no case file {file}: not compared");
			continue;
		};
		for case in cases {
			let id = case["id"].as_str().unwrap_or_default();
			let Some(oracle) = reads.get(id) else {
				continue;
			};
			compared += 1;
			let rules = rules_reads(&case["desc"]);
			let wrong = oracle.iter().map(as_number).zip(&rules).position(|(o, r)| differs(o, *r));
			if let Some(place) = wrong {
				differences.push(format!("{id}: read {place}: oracle {oracle:?} rules {rules:?}"));
			}
		}
	}
	eprintln!("hit cases compared with the oracle: {compared}, differing: {}", differences.len());
	assert!(
		differences.is_empty(),
		"{}",
		differences.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
	);
}
