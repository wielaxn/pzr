//! The probe of ours for task WPN-10b: the scenes of the stock's `tests/oracle/weapons/shove_runs.lua` (the shove at a standing zombie 0.8 tiles ahead with the hands
//! empty and the bat, the stomp, the knife's click at a zombie 0.4 ahead, the shove cells) run through the scheduler, each swing one row of the shape `s4_shot`, so that
//! `python3 tests/oracle/weapons/wpn4_shove_report.py RUN` reads ours like the stock's run (the report's parts `shove`, `model`, `stomp`, `knife`, `geom`, `edge`).
//!
//! It runs when the variable `PZR_OURS_PROBE_DIR` names a folder (the rows go to `mod_output.jsonl` in it) and otherwise does nothing. What the rows hold is what the
//! simulation of ours knows: the events of the hit with their update offsets, the damage numbers, the noises, the endurance, the foot, the critical flag, the places of
//! the player and of the zombie at the collision moment, the knife's fate. The zombie's own states and slide are the real zombies' (the `pz-zombies` test
//! `shove_reaction`), not this probe's stand-in target, so the rows carry no `trans` and no `checks`.

mod support;

use std::fmt::Write as _;
use std::path::PathBuf;

use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::combat::hit_on_zombie::{ZombieHit, hit_zombie};
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::perks::Perk;
use pz_actors::{AttackReport, HitReport, Inventory, Skills};
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use serde_json::{Value, json};
use support::melee_game::{Swing, game_bare_handed, game_holding, place_target_looking, shove, swing};
use support::player_game::Game;

const LOOKING_AT_PLAYER: f64 = std::f64::consts::PI;
const BACK_TURNED: f64 = 0.0;
const ACROSS: f64 = std::f64::consts::FRAC_PI_2;

fn rows_file() -> Option<PathBuf> {
	let folder = PathBuf::from(std::env::var_os("PZR_OURS_PROBE_DIR")?);
	std::fs::create_dir_all(&folder).ok()?;
	Some(folder.join("mod_output.jsonl"))
}

fn set_strength(game: &mut Game, level: u8) {
	game.runner.world.get::<&mut Skills>(game.player).expect("skills").set_level_debug(Perk::Strength, level);
}

fn health_lost(report: &HitReport) -> f32 {
	let hit = ZombieHit {
		weapon: report.weapon,
		weapon_level: report.weapon_level,
		strength_level: report.strength_level,
		damage_number: report.damage_number,
		delta: report.delta,
		damage_multiplier: report.damage_multiplier,
		held_in_both_hands: report.held_in_both_hands,
		zombie_faces_attacker: true,
		recent_hits: 0,
		remote: report.remote,
		ignore_damage: report.ignore_damage,
	};
	hit_zombie(&hit).health_loss
}

/// The row of one swing, the fields the report reads.
fn row(
	tag: &str,
	how: &str,
	seen: &Swing,
	extra: Value,
) -> Value {
	let at = seen.hit_point.unwrap_or(0) as i64;
	let damages: Vec<String> = seen.hits.iter().map(|hit| format!("{:.4}", hit.damage_number)).collect();
	let parts: Vec<String> = seen
		.reports
		.iter()
		.filter_map(|report| match report {
			AttackReport::ZombieHit { part, .. } => Some(format!("{part:?}")),
			_ => None,
		})
		.collect();
	let mut events = format!("hitpoint@{at}");
	for (hit, part) in seen.hits.iter().zip(&parts) {
		let _ = write!(events, " hitzombie@{at}:{part}:BareHands hitchar@{at}:{:.4}:BareHands", hit.damage_number);
	}
	// the zombie's own states are the real zombies' (pz-zombies, shove_reaction): the row names the reaction the hit asked for, as the stock's states are named
	let knocked = seen.hits.first().is_some_and(|hit| hit.knocks_down);
	let reaction = if seen.hits.is_empty() {
		String::new()
	} else if knocked {
		format!("{}:StaggerBackState/staggerback-knockeddown/-SK", at + 1)
	} else {
		format!("{}:StaggerBackState/staggerback/-S-", at + 1)
	};
	let mut sounds = String::new();
	for noise in &seen.noises {
		let _ = write!(sounds, "{at}:{:.2}/{:.2} ", noise.radius as f32, noise.volume as f32);
	}
	let flags = [
		(seen.shoves, "ShoveAnim"),
		(seen.stomps, "StompAnim"),
		(seen.critical, "CriticalHit"),
	]
	.iter()
	.filter(|(on, _)| *on)
	.map(|(_, name)| *name)
	.collect::<Vec<_>>()
	.join(",");
	let lost = seen.hits.first().map_or(0.0, health_lost);
	let mut value = json!({
		"ev": "s4_shot", "tag": tag, "how": how,
		"events": events, "hits": damages.join(","), "nhit": seen.hits.len(),
		"atHit": { "flags": flags, "CombatSpeed": seen.combat_speed, "AttackType": seen.attack_type },
		"atSwing": { "flags": flags },
		"hitRel": at, "snd": sounds.trim(), "trans": reaction, "trans_source": "the hit report of ours, not a zombie's states",
		"endu": format!("-1:{:.4} 1:{:.4}", seen.endurance_before_hit, seen.endurance_at_hit),
		"h0": 1.0, "hf": 1.0 - lost, "hAfter": 1.0 - lost,
	});
	if let (Some(base), Some(more)) = (value.as_object_mut(), extra.as_object()) {
		base.extend(more.clone());
	}
	value
}

/// The right foot as the stock's probe prints it: `Foot_R=pain0.00,add5.00,hp95.00,`.
fn foot_text(game: &Game) -> String {
	let injuries = game.runner.world.get::<&Injuries>(game.player).expect("injuries");
	let foot = injuries.part(BodyPart::FootRight);
	format!(
		"Foot_R=pain{:.2},add{:.2},hp{:.2},;Foot_L=pain0.00,add0.00,hp100.00,",
		foot.additional_pain,
		foot.additional_pain,
		100.0 - foot.health
	)
}

fn reset_foot(game: &mut Game) {
	let mut injuries = game.runner.world.get::<&mut Injuries>(game.player).expect("injuries");
	let foot = injuries.part_mut(BodyPart::FootRight);
	foot.additional_pain = 0.0;
	foot.health = 100.0;
}

fn face_name(facing: f64) -> &'static str {
	if facing == LOOKING_AT_PLAYER {
		"toward"
	} else if facing == BACK_TURNED {
		"away"
	} else {
		"side"
	}
}

fn shove_block(rows: &mut Vec<Value>) -> Option<()> {
	for grip in ["bare", "bat"] {
		let mut game = if grip == "bat" { game_holding("Base.BaseballBat", true)? } else { game_bare_handed()? };
		for strength in [0_u8, 5, 10] {
			for (facing, count) in [(LOOKING_AT_PLAYER, 100), (ACROSS, 40), (BACK_TURNED, 40)] {
				let zombie = place_target_looking(&mut game, (0.8, 0.0), TargetPosture::Standing, (facing, false));
				for rep in 1..=count {
					set_strength(&mut game, strength);
					let seen = shove(&mut game);
					let extra = json!({
						"tag": format!("shove.{grip}"), "grip": grip, "strength": strength, "face": face_name(facing),
						"rep": rep, "dist": 0.8, "ang": 0, "places": "0.800,0.0,0",
					});
					rows.push(row(&format!("shove.{grip}"), "shove", &seen, extra));
				}
				game.runner.world.despawn(zombie).ok()?;
			}
		}
	}
	Some(())
}

/// The shoes worn have their full condition again before each stomp, as the stock's probe does.
fn refresh_shoes(game: &mut Game, container: pz_items::inventory::ContainerId) {
	let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
	if let Some(worn) = items.worn_at(container, "base:shoes") {
		let max = items.item(worn).condition().max();
		items.item_mut(worn).condition_mut().set_current(max);
	}
}

fn stomp_block(rows: &mut Vec<Value>) -> Option<()> {
	let mut game = game_bare_handed()?;
	let container = game.runner.world.get::<&Inventory>(game.player).ok()?.container;
	for shoes in ["shod", "bare"] {
		if shoes == "bare" {
			game.runner.resources.write::<ItemStore>().expect("the item store").clear_worn(container);
		}
		for strength in [0_u8, 5, 10] {
			for rep in 1..=100 {
				reset_foot(&mut game);
				refresh_shoes(&mut game, container);
				set_strength(&mut game, strength);
				let zombie = place_target_looking(&mut game, (0.5, 0.0), TargetPosture::Crawling, (LOOKING_AT_PLAYER, false));
				let seen = shove(&mut game);
				game.runner.world.despawn(zombie).ok()?;
				let extra = json!({
					"tag": format!("stomp.{shoes}"), "shoes": shoes, "strength": strength, "rep": rep, "dist": 0.5,
					"foot0": "Foot_R=pain0.00,add0.00,hp100.00,;Foot_L=pain0.00,add0.00,hp100.00,", "foot1": foot_text(&game),
				});
				rows.push(row(&format!("stomp.{shoes}"), "shove", &seen, extra));
			}
		}
	}
	Some(())
}

fn stomp_reach_block(rows: &mut Vec<Value>) -> Option<()> {
	let mut game = game_bare_handed()?;
	set_strength(&mut game, 5);
	let distances = [0.3, 0.4, 0.5, 0.52, 0.56, 0.58, 0.6, 0.7, 0.8, 0.9, 1.0, 1.02, 1.04, 1.1, 1.14, 1.16, 1.2, 1.4];
	for facing in [LOOKING_AT_PLAYER, BACK_TURNED, ACROSS] {
		for distance in distances {
			for rep in 1..=6 {
				let zombie = place_target_looking(&mut game, (distance, 0.0), TargetPosture::Crawling, (facing, false));
				let seen = shove(&mut game);
				game.runner.world.despawn(zombie).ok()?;
				let extra = json!({
					"tag": "stompreach", "face": face_name(facing), "dist": distance, "rep": rep, "strength": 5,
					"places": format!("{distance:.3},0.0,1"),
				});
				rows.push(row("stompreach", "shove", &seen, extra));
			}
		}
	}
	Some(())
}

fn hold_a_knife(game: &mut Game) {
	let scripts = ItemEnvironment::load_install(&oracle_install().expect("the install")).expect("the item scripts");
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
	if items.primary_hand(container).is_none() {
		let knife = scripts.make_item(&mut items, "Base.KitchenKnife").expect("the knife script");
		items.set_hand(container, Hand::Primary, Some(knife));
	}
}

fn knife_block(rows: &mut Vec<Value>) -> Option<()> {
	let mut game = game_holding("Base.KitchenKnife", false)?;
	set_strength(&mut game, 5);
	let container = game.runner.world.get::<&Inventory>(game.player).ok()?.container;
	for (chasers, facing, count) in [(0, BACK_TURNED, 300), (0, LOOKING_AT_PLAYER, 300), (1, BACK_TURNED, 100), (1, LOOKING_AT_PLAYER, 100)] {
		let zombie = place_target_looking(&mut game, (0.4, 0.0), TargetPosture::Standing, (facing, false));
		let chasing: Vec<_> = (0..chasers)
			.map(|_| place_target_looking(&mut game, (5.0, 25.0), TargetPosture::Standing, (LOOKING_AT_PLAYER, true)))
			.collect();
		for rep in 1..=count {
			hold_a_knife(&mut game);
			let seen = swing(&mut game);
			let held = game.runner.resources.read::<ItemStore>().expect("the item store").primary_hand(container);
			let stayed = held.is_none() && seen.critical;
			let extra = json!({
				"tag": "knife.close", "face": face_name(facing), "nchasers": chasers, "rep": rep, "dist": 0.4,
				"held": if stayed { "nil" } else { "KitchenKnife" },
				"zattached": if stayed { "KitchenKnife" } else { "" }, "dead": i32::from(seen.critical),
			});
			rows.push(row("knife.close", "click", &seen, extra));
		}
		game.runner.world.despawn(zombie).ok()?;
		for chaser in chasing {
			game.runner.world.despawn(chaser).ok()?;
		}
	}
	Some(())
}

/// The shove cells of the stock's golden `wpn4_geom`: the places the zombie had at the collision moment, one row each.
fn geom_block(rows: &mut Vec<Value>) -> Option<()> {
	let golden = pz_core::local_config::repo_root()
		.join(".local/golden/wpn_probes4/wpn4_geom-20261122T100923Z-3347a4/mod_output.jsonl");
	let text = std::fs::read_to_string(golden).ok()?;
	let mut game = game_bare_handed()?;
	let (east, south) = game.place();
	for line in text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
		let Some(tag) = line["tag"].as_str().filter(|tag| tag.starts_with("geom.")) else {
			continue;
		};
		let Some(numbers) = line["geom"]
			.as_str()
			.map(|geom| geom.split(',').take(6).filter_map(|n| n.parse::<f64>().ok()).collect::<Vec<_>>())
		else {
			continue;
		};
		let [px, py, ax, ay, zx, zy] = numbers[..] else {
			continue;
		};
		let length = ax.hypot(ay);
		// the cell is played in the frame of the probe's game: the same distance and angle from the aim, the zombie looking at the player
		let (dx, dy) = (zx - px, zy - py);
		let along = (dx * ax + dy * ay) / length;
		let left = (-dx * ay + dy * ax) / length;
		let facing = (-left).atan2(-along);
		let place = (along.hypot(left), left.atan2(along).to_degrees());
		let zombie = place_target_looking(&mut game, place, TargetPosture::Standing, (facing, false));
		let seen = shove(&mut game);
		game.runner.world.despawn(zombie).ok()?;
		let geom = format!("{east:.4},{south:.4},1.0,0.0,{:.4},{:.4}", east + along, south + left);
		let extra = json!({ "tag": tag, "dist": line["dist"], "ang": line["ang"], "grip": line["grip"], "rep": line["rep"], "geom": geom,
			"places": format!("{:.3},{:.1},0", place.0, place.1) });
		rows.push(row(tag, "shove", &seen, extra));
	}
	Some(())
}

#[test]
fn the_probe_of_ours_writes_the_shove_rows() {
	let Some(file) = rows_file() else {
		return;
	};
	let mut rows = Vec::new();
	// PZR_OURS_PROBE_BLOCKS names the blocks to run, separated by commas (shove, stomp, stompreach, knife, geom); all of them by default
	let blocks = std::env::var("PZR_OURS_PROBE_BLOCKS").unwrap_or_else(|_| "shove,stomp,stompreach,knife,geom".to_owned());
	let wanted = |name: &str| blocks.split(',').any(|block| block == name);
	let blocks: [(&str, fn(&mut Vec<Value>) -> Option<()>); 5] = [
		("shove", shove_block),
		("stomp", stomp_block),
		("stompreach", stomp_reach_block),
		("knife", knife_block),
		("geom", geom_block),
	];
	for (name, run) in blocks {
		if wanted(name) {
			assert!(run(&mut rows).is_some(), "the block {name} could not run (no install or golden?)");
		}
	}
	let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
	std::fs::write(&file, text).expect("the rows are written");
	eprintln!("{} rows in {}", rows.len(), file.display());
}
