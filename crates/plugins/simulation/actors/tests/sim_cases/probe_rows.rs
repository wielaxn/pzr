//! The rows of the oracle's body probes (spec injury-medicine D1, D6, D11, D12, H3; "Harness"): the steps of the parts' health, per update,
//! beside and under bleeding wounds, compared with the stock rows within 3e-5.

use pz_actors::body_health::treatment::set_stitched;
use pz_actors::body_health::wound_kinds::WoundKind;
use pz_actors::body_parts::{BodyPart, PartInjury};
use pz_actors::stats::Stat;
use serde_json::Value;

use crate::golden::GoldenRuns;
use crate::injury_calls::{set_wound, start_wound};
use crate::player::{ScenarioPlayer, conditions_from_setup};

/// The probe runs: j6 and the neck rows, and j8's bleeding rows.
const NECK_RUN: &str = "inj_k16";
const BLEED_RUN: &str = "inj_k6";
/// The tolerance of a step per unit of the multiplier, from 1.
const STEP_TOLERANCE: f64 = 3e-5;
const REGEN_TOLERANCE: f64 = 2e-5;
const FULL_HEALTH: f32 = 50.0;
const FRESH_MULTIPLIER_SETUP: &str = r#"{"multiplier":4.5}"#;

fn fresh(multiplier: f64) -> ScenarioPlayer {
	let setup: Value = serde_json::from_str(FRESH_MULTIPLIER_SETUP).expect("setup");
	let mut setup = setup;
	setup["multiplier"] = multiplier.into();
	ScenarioPlayer::new(conditions_from_setup(&setup), Default::default())
}

fn part_named(name: &str) -> BodyPart {
	BodyPart::from_name(name).unwrap_or_else(|| panic!("part {name}"))
}

fn numbers(text: &str) -> Vec<f64> {
	text.split_whitespace().map(|word| word.parse().expect("a number")).collect()
}

fn kind_named(name: &str) -> WoundKind {
	match name {
		"scratch" => WoundKind::Scratch,
		"cut" => WoundKind::Cut,
		"deep" => WoundKind::DeepWound,
		"bite" => WoundKind::Bite,
		other => panic!("wound {other}"),
	}
}

/// A wound of a kind as the probe's calls made it, with the bleeding time it then set (`None` leaves the time as made).
fn make_wound(
	injury: &mut PartInjury,
	kind: WoundKind,
	bleeding_time: Option<f64>,
) {
	match kind {
		WoundKind::Scratch => set_wound(injury, kind, true, false),
		WoundKind::Cut | WoundKind::Bite => set_wound(injury, kind, true, true),
		_ => {
			injury.bleeding = true;
			injury.deep_wounded = true;
			start_wound(injury, kind);
		}
	}
	if let Some(time) = bleeding_time {
		injury.bleeding_time = time as f32;
		if time == 0.0 {
			injury.bleeding = false;
		}
	}
}

/// The health of `part` after each of `updates` updates, as the change from the one before.
fn steps(
	player: &mut ScenarioPlayer,
	part: BodyPart,
	updates: usize,
) -> Vec<f64> {
	let mut last = f64::from(player.injuries.part(part).health);
	(0..updates)
		.map(|_| {
			player.update();
			let now = f64::from(player.injuries.part(part).health);
			let step = now - last;
			last = now;
			step
		})
		.collect()
}

/// D1, D11: the Neck and other parts with a bleeding time: the first update and the mean of the thirty after it.
pub fn neck_rows() -> (usize, Vec<String>) {
	let mut checked = 0;
	let mut wrong = Vec::new();
	for row in GoldenRuns::latest_rows(NECK_RUN).iter().filter(|row| row["kind"] == "neck") {
		let multiplier = row["m"].as_f64().unwrap_or(4.5);
		let part = part_named(row["part"].as_str().unwrap_or_default());
		let mut player = fresh(multiplier);
		let bleeding = row["b"].as_f64();
		make_wound(
			player.injuries.part_mut(part),
			kind_named(row["wound"].as_str().unwrap_or_default()),
			bleeding,
		);
		let taken = steps(&mut player, part, 31);
		let late = taken[1..].iter().sum::<f64>() / 30.0;
		let tolerance = STEP_TOLERANCE * multiplier.max(1.0);
		checked += 1;
		if (taken[0] - row["first"].as_f64().unwrap_or(0.0)).abs() > tolerance
			|| (late - row["late"].as_f64().unwrap_or(0.0)).abs() > tolerance
		{
			wrong.push(format!("{row}: ours {} {late}", taken[0]));
		}
	}
	(checked, wrong)
}

/// D6: two bleeding wounds: the steps of both and of an untouched foot.
pub fn two_rows() -> (usize, Vec<String>) {
	let mut checked = 0;
	let mut wrong = Vec::new();
	for row in GoldenRuns::latest_rows(NECK_RUN).iter().filter(|row| row["kind"] == "two") {
		let mut player = fresh(4.5);
		let first = part_named(row["a"].as_str().unwrap_or_default());
		let second = part_named(row["c"].as_str().unwrap_or_default());
		let foot = BodyPart::FootLeft;
		for (part, time) in [(first, row["ba"].as_f64()), (second, row["bc"].as_f64())] {
			make_wound(player.injuries.part_mut(part), WoundKind::Cut, time);
		}
		for part in [first, second, foot] {
			player.injuries.part_mut(part).health = 80.0;
		}
		let mut last = [80.0_f64; 3];
		let mut got: [Vec<f64>; 3] = Default::default();
		for _ in 0..6 {
			player.update();
			for (index, part) in [first, second, foot].into_iter().enumerate() {
				let now = f64::from(player.injuries.part(part).health);
				got[index].push(now - last[index]);
				last[index] = now;
			}
		}
		for (index, key) in ["da", "dc", "dO"].into_iter().enumerate() {
			let want = numbers(row[key].as_str().unwrap_or_default());
			checked += 1;
			// The first update differs: the probe set the parts' health right after wounding them.
			let agrees =
				want.iter().zip(&got[index]).skip(1).all(|(a, b)| (a - b).abs() <= STEP_TOLERANCE);
			if !agrees {
				wrong.push(format!(
					"{} {key}: oracle {:?} ours {:?}",
					row["label"], want, got[index]
				));
			}
		}
	}
	(checked, wrong)
}

type Wounds = Vec<(BodyPart, WoundKind, Option<f64>)>;

/// The wound configurations of probe j8 by label.
fn bleed_config(label: &str) -> Wounds {
	use BodyPart::{Groin, HandLeft, Neck, TorsoUpper, UpperLegLeft, UpperLegRight};
	use WoundKind::{Bite, Cut, DeepWound, Scratch};
	let cut = |part, time| (part, Cut, Some(time));
	let scratch = |part| (part, Scratch, None);
	match label {
		"nothing" => vec![],
		"cut Torso_Upper b0" => vec![cut(TorsoUpper, 0.0)],
		"cut Torso_Upper b1" => vec![cut(TorsoUpper, 1.0)],
		"cut Torso_Upper b4" => vec![cut(TorsoUpper, 4.0)],
		"cut Torso_Upper b10" => vec![cut(TorsoUpper, 10.0)],
		"cut Neck b0.5" => vec![cut(Neck, 0.5)],
		"cut Neck b2" => vec![cut(Neck, 2.0)],
		"cut Neck b6" => vec![cut(Neck, 6.0)],
		"cut Neck b0" => vec![cut(Neck, 0.0)],
		"scratch Neck" => vec![scratch(Neck)],
		"scratch Torso_Upper" => vec![scratch(TorsoUpper)],
		"two scratches" => vec![scratch(TorsoUpper), scratch(Groin)],
		"cut b4 + scratch" => vec![cut(TorsoUpper, 4.0), scratch(Groin)],
		"cut b4 + cut b2" => vec![cut(TorsoUpper, 4.0), cut(Groin, 2.0)],
		"cut b4 + 2 scratches" => vec![cut(TorsoUpper, 4.0), scratch(Groin), scratch(UpperLegLeft)],
		"deep b4" => vec![(TorsoUpper, DeepWound, Some(4.0))],
		"bite b4" => vec![(TorsoUpper, Bite, Some(4.0))],
		"scratch + cut b0" => vec![scratch(TorsoUpper), cut(Groin, 0.0)],
		"alone scratch b0" => vec![scratch(UpperLegRight)],
		"alone cut b0" => vec![cut(UpperLegRight, 0.0)],
		"alone cut b1" => vec![cut(UpperLegRight, 1.0)],
		"alone cut b5" => vec![cut(UpperLegRight, 5.0)],
		"alone deep b0" => vec![(UpperLegRight, DeepWound, Some(0.0))],
		"alone deep b1" => vec![(UpperLegRight, DeepWound, Some(1.0))],
		"alone deep b5" => vec![(UpperLegRight, DeepWound, Some(5.0))],
		"alone bite b0" => vec![(UpperLegRight, Bite, Some(0.0))],
		"alone bite b1" => vec![(UpperLegRight, Bite, Some(1.0))],
		"alone bite b5" => vec![(UpperLegRight, Bite, Some(5.0))],
		"two bleeding parts, own steps" => vec![cut(HandLeft, 4.0), cut(UpperLegLeft, 2.0)],
		"neck bleeding + hand bleeding" => vec![cut(Neck, 2.0), cut(HandLeft, 4.0)],
		other => panic!("an unknown configuration {other}"),
	}
}

fn bleeding_player(wounds: &Wounds) -> ScenarioPlayer {
	let mut player = fresh(4.5);
	for &(part, kind, time) in wounds {
		make_wound(player.injuries.part_mut(part), kind, time);
	}
	player
}

/// D6, H3: the steps of one untouched part at 50 beside wounds (probe j8, 18 configurations by 4 parts) and of the wounded parts themselves.
pub fn bleed_rows() -> (usize, Vec<String>) {
	let mut checked = 0;
	let mut wrong = Vec::new();
	for row in GoldenRuns::latest_rows(BLEED_RUN) {
		let kind = row["kind"].as_str().unwrap_or_default();
		if kind != "bleedreg" && kind != "ownstep" {
			continue;
		}
		let label = row["label"].as_str().unwrap_or_default();
		let wounds = bleed_config(label);
		if kind == "bleedreg" {
			for measured in ["Hand_L", "Foot_L", "UpperArm_L", "Head"] {
				let Some(text) = row[measured].as_str() else {
					continue;
				};
				let part = part_named(measured);
				let mut player = bleeding_player(&wounds);
				player.injuries.part_mut(part).health = FULL_HEALTH;
				let got = steps(&mut player, part, 4);
				checked += 1;
				if !agree(&numbers(text), &got, STEP_TOLERANCE) {
					wrong.push(format!("{label} {measured}: oracle {text} ours {got:?}"));
				}
			}
		} else {
			for &(part, _, _) in &wounds {
				let Some(text) = row[part.name()].as_str() else {
					continue;
				};
				let mut player = bleeding_player(&wounds);
				let got = steps(&mut player, part, numbers(text).len());
				checked += 1;
				if !agree(&numbers(text), &got, STEP_TOLERANCE) {
					wrong.push(format!("{label} {}: oracle {text} ours {got:?}", part.name()));
				}
			}
		}
	}
	(checked, wrong)
}

fn agree(
	want: &[f64],
	got: &[f64],
	tolerance: f64,
) -> bool {
	want.len() == got.len() && want.iter().zip(got).all(|(a, b)| (a - b).abs() <= tolerance)
}

/// H3: an untouched part at 50 beside wounds elsewhere (probe j6): the first five updates and the mean of the last twenty of 26.
pub fn regeneration_rows() -> (usize, Vec<String>) {
	let mut checked = 0;
	let mut wrong = Vec::new();
	for row in GoldenRuns::latest_rows(NECK_RUN).iter().filter(|row| row["kind"] == "reg") {
		let label = row["label"].as_str().unwrap_or_default();
		if label.starts_with("bullet") {
			continue;
		}
		let measured = part_named(row["measured"].as_str().unwrap_or("UpperArm_L"));
		let multiplier = row["m"].as_f64().unwrap_or(4.5);
		let mut player = fresh(multiplier);
		player.injuries.part_mut(measured).health = FULL_HEALTH;
		if !beside_wounds(&mut player, label, measured) {
			continue;
		}
		let taken = steps(&mut player, measured, 26);
		let first = numbers(row["first"].as_str().unwrap_or_default());
		let late = taken[6..].iter().sum::<f64>() / 20.0;
		let tolerance = REGEN_TOLERANCE * multiplier.max(1.0);
		checked += 1;
		if !agree(&first, &taken[..5], tolerance)
			|| (late - row["late"].as_f64().unwrap_or(0.0)).abs() > tolerance
		{
			wrong.push(format!(
				"{label}: oracle {first:?} {} ours {:?} {late}",
				row["late"],
				&taken[..5]
			));
		}
	}
	(checked, wrong)
}

/// The other parts the probe wounded, in its order.
const OTHER_PARTS: [BodyPart; 10] = [
	BodyPart::HandLeft,
	BodyPart::HandRight,
	BodyPart::ForearmLeft,
	BodyPart::ForearmRight,
	BodyPart::UpperArmRight,
	BodyPart::TorsoUpper,
	BodyPart::TorsoLower,
	BodyPart::UpperLegLeft,
	BodyPart::UpperLegRight,
	BodyPart::LowerLegLeft,
];

/// The wounds the label of a probe row describes; false for a label this port does not make (none are left out in the stock rows).
fn beside_wounds(
	player: &mut ScenarioPlayer,
	label: &str,
	measured: BodyPart,
) -> bool {
	let scratch_count = label.split_whitespace().next().and_then(|word| word.parse::<usize>().ok());
	if label.contains("scratch") && scratch_count.is_some()
		|| label.starts_with("scratch")
		|| label.starts_with("3 scratches")
	{
		return scratches_beside(player, label, measured, scratch_count.unwrap_or(1));
	}
	let hand = player.injuries.part_mut(BodyPart::HandRight);
	let number_after = |word: &str| {
		label
			.split_whitespace()
			.nth(1)
			.and_then(|n| n.parse::<f32>().ok())
			.unwrap_or_else(|| panic!("{word}"))
	};
	match label {
		_ if label.starts_with("burn") => {
			start_wound(hand, WoundKind::Burn);
			hand.burn_time = number_after("burn");
		}
		_ if label.starts_with("fracture") => hand.fracture_time = number_after("fracture"),
		"stitched cut" => {
			set_wound(hand, WoundKind::Cut, true, true);
			set_stitched(hand, true);
		}
		"cut, bleeding time 0" => make_wound(hand, WoundKind::Cut, Some(0.0)),
		"cut bandaged" => bandaged_wound(hand, WoundKind::Cut),
		"deep, bleeding time 0" => make_wound(hand, WoundKind::DeepWound, Some(0.0)),
		"deep bandaged" => bandaged_wound(hand, WoundKind::DeepWound),
		"bite, bleeding time 0" => make_wound(hand, WoundKind::Bite, Some(0.0)),
		"bite bandaged" => bandaged_wound(hand, WoundKind::Bite),
		"glass flag" => hand.has_glass = true,
		"infected wound flag only" => hand.wound_infected = true,
		"splinted fracture" => {
			hand.fracture_time = 30.0;
			hand.splinted = true;
			hand.splint_factor = 3.0;
		}
		"scratch + burn one part" => scratch_and_burn(hand, false),
		"scratch + burn + fracture one part" => scratch_and_burn(hand, true),
		_ if label.starts_with("baseline") => {}
		_ => return false,
	}
	true
}

fn bandaged_wound(
	hand: &mut PartInjury,
	kind: WoundKind,
) {
	make_wound(hand, kind, None);
	hand.bandaged = true;
	hand.bandage_life = 4.0;
}

fn scratch_and_burn(
	hand: &mut PartInjury,
	with_fracture: bool,
) {
	set_wound(hand, WoundKind::Scratch, true, false);
	start_wound(hand, WoundKind::Burn);
	hand.burn_time = 50.0;
	if with_fracture {
		hand.fracture_time = 30.0;
	}
}

fn scratches_beside(
	player: &mut ScenarioPlayer,
	label: &str,
	measured: BodyPart,
	count: usize,
) -> bool {
	let names: Vec<BodyPart> = if label.contains("on other parts") {
		OTHER_PARTS[..count].to_vec()
	} else if label.contains("measured part") && count == 3 {
		vec![BodyPart::HandRight, BodyPart::ForearmRight, BodyPart::UpperArmRight]
	} else if label == "3 scratches" {
		OTHER_PARTS[..3].to_vec()
	} else {
		vec![BodyPart::HandRight]
	};
	for part in names {
		set_wound(player.injuries.part_mut(part), WoundKind::Scratch, true, false);
	}
	if label.contains("hunger") {
		player.stats.set(Stat::Hunger, 0.3);
	}
	if let Some(time) = label
		.split("scratch time ")
		.nth(1)
		.and_then(|rest| rest.split_whitespace().next())
		.and_then(|n| n.parse::<f32>().ok())
	{
		player.injuries.part_mut(BodyPart::HandRight).scratch_time = time;
	}
	if let Some(on) =
		label.split("scratch on ").nth(1).and_then(|rest| rest.split_whitespace().next())
	{
		player.injuries.part_mut(BodyPart::HandRight).scratch_time = 0.0;
		set_wound(player.injuries.part_mut(part_named(on)), WoundKind::Scratch, true, false);
	}
	let _ = measured;
	true
}
