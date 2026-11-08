//! Behaviour of characters in the tick loop: the body update, moodles, carrying capacity, and the clock and options that feed them.
//! Expected numbers come from `spec/sim/body-skills.md`, `spec/sim/movement-combat.md` and `spec/time/frame-time-multiplier.md`.

use pz_actors::SimTunables;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::body_rates::{SleepRules, StatsDecrease};
use pz_actors::logic::combat::CombatKey;
use pz_actors::logic::moodles::MoodleType;
use pz_actors::logic::movement::MovementQuirks;
use pz_actors::logic::perks::Perk;
use pz_actors::logic::stats::Stat;
use pz_actors::{CharacterSpec, SimOptions};
use pz_time::SimMode;

/// The raw multiplier of the spec's worked example (B1: hunger from 0 rises by 1.44e-5 at 90 minutes per day).
const EXAMPLE_RAW_MULTIPLIER: f64 = 4.5;
const EXAMPLE_HUNGER_STEP: f32 = 1.44e-5;
const STOCK_START_HOUR: f64 = 9.0;

fn host_with(setup: HostSetup) -> CharacterHost {
	let mut host = CharacterHost::ticking(7, SimMode::Server, setup);
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	host
}

fn host_at_example_rate() -> CharacterHost {
	host_with(HostSetup::default())
}

#[test]
fn one_update_of_an_idle_character_raises_hunger_by_the_specs_example_step() {
	let mut host = CharacterHost::new(1, HostSetup::default());
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	let player = host.spawn_character(CharacterSpec::default());

	host.update_character();

	let hunger = host.stat(player, Stat::Hunger).unwrap();
	assert!((hunger - EXAMPLE_HUNGER_STEP).abs() < 1e-9, "{hunger}");
}

#[test]
fn an_update_of_a_host_without_the_clock_plugins_leaves_the_clock_alone() {
	let mut host = CharacterHost::new(1, HostSetup::default());
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	host.spawn_character(CharacterSpec::default());
	let age_before = host.clock().age_hours();

	host.update_character();

	assert_eq!(host.clock().age_hours(), age_before);
}

#[test]
fn a_tick_moves_the_clock_and_then_the_characters() {
	let mut host = host_at_example_rate();
	let player = host.spawn_character(CharacterSpec::default());
	let start_age = host.clock().age_hours();

	host.step();

	assert!(host.clock().age_hours() > start_age);
	let hunger = host.stat(player, Stat::Hunger).unwrap();
	assert!((hunger - EXAMPLE_HUNGER_STEP).abs() < 1e-9);
}

#[test]
fn the_moodle_shows_the_level_of_the_statistics_at_the_start_of_the_update() {
	let mut host = host_at_example_rate();
	let player = host.spawn_character(CharacterSpec::default());
	// spec M1: hunger above 0.45 and not above 0.7 is level 3; the update itself moves hunger a little
	host.set_stat(player, Stat::Hunger, 0.5).unwrap();
	assert_eq!(host.moodle_level(player, MoodleType::Hungry).unwrap(), 0);

	host.step();

	assert_eq!(host.moodle_level(player, MoodleType::Hungry).unwrap(), 3);
}

#[test]
fn carrying_capacity_uses_strength_and_the_moodles_of_the_previous_update() {
	let mut host = host_at_example_rate();
	let player = host.spawn_character(CharacterSpec::default());
	host.set_perk_level_debug(player, Perk::Strength, 5).unwrap();
	host.set_stat(player, Stat::Hunger, 0.5).unwrap();

	host.step();
	// the first update sees no hunger moodle yet: spec S1 level 5 gives 12
	assert_eq!(host.max_carry_weight(player).unwrap(), 12.0);

	host.step();
	// hunger 0.5 is moodle level 3, which takes 2 off: spec S1 "hunger 0.5 (level 3) at level 5: 10"
	assert_eq!(host.max_carry_weight(player).unwrap(), 10.0);
}

#[test]
fn a_new_characters_maximum_weight_is_the_new_character_value_until_its_first_update() {
	let mut host = host_at_example_rate();
	let player = host.spawn_character(CharacterSpec::default());
	assert_eq!(host.max_carry_weight(player).unwrap(), 8.0);

	host.step();

	assert_eq!(host.max_carry_weight(player).unwrap(), 6.0);
}

#[test]
fn a_removed_character_is_gone_and_no_longer_updated() {
	let mut host = host_at_example_rate();
	let player = host.spawn_character(CharacterSpec::default());

	host.runner.world.despawn(player).unwrap();

	assert!(host.stat(player, Stat::Hunger).is_err());
	host.step();
}

#[test]
fn a_second_of_play_changes_the_body_the_same_in_every_mode() {
	// spec time-and-determinism: rules are per second, a mode's tick rate does not change the outcome. Hunger and thirst are per game
	// minute (B1, B2). Boredom in a room is not: it grows with the idleness of the previous update (B5, quirk Q089), so it differs by a
	// few percent between 10 and 60 updates per second and is left out.
	let mut after_a_second = Vec::new();
	for mode in [SimMode::Server, SimMode::Client, SimMode::Solo] {
		let mut host = CharacterHost::ticking(1, mode, HostSetup::default());
		let player = host.spawn_character(CharacterSpec::default());
		host.run_seconds(1.0).unwrap();
		after_a_second
			.push([Stat::Hunger, Stat::Thirst].map(|stat| host.stat(player, stat).unwrap()));
	}
	for other in &after_a_second[1..] {
		for (first, second) in after_a_second[0].iter().zip(other) {
			assert!((first - second).abs() <= first.abs() * 1e-3, "{after_a_second:?}");
		}
	}
	assert!(after_a_second[0][0] > 0.0);
}

#[test]
fn a_shorter_game_day_moves_the_clock_faster_and_the_body_in_step_with_it() {
	// spec B0: the rates are per game minute whatever the day length
	let mut ratios = Vec::new();
	for minutes_per_day in [45.0, 90.0] {
		let mut host = CharacterHost::ticking(
			1,
			SimMode::Server,
			HostSetup {
				options: SimOptions {
					day_length_minutes: minutes_per_day,
					..SimOptions::default()
				},
				..HostSetup::default()
			},
		);
		let player = host.spawn_character(CharacterSpec::default());
		// the stock start hour: a clock at exactly 07:00 counts a night at its first update (calendar-climate K4)
		host.set_clock_time(0, STOCK_START_HOUR);
		let age_before = host.clock().age_hours();
		host.run_seconds(1.0).unwrap();
		let game_hours = host.clock().age_hours() - age_before;
		ratios.push((game_hours, f64::from(host.stat(player, Stat::Thirst).unwrap())));
	}
	let (short_hours, short_thirst) = ratios[0];
	let (long_hours, long_thirst) = ratios[1];
	assert!((short_hours / long_hours - 2.0).abs() < 1e-9);
	assert!(
		(short_thirst / short_hours - long_thirst / long_hours).abs()
			< 1e-3 * (long_thirst / long_hours)
	);
}

#[test]
fn sleep_rules_decide_whether_fatigue_builds_up() {
	let mut fatigue_after_ten_updates = Vec::new();
	for allowed_and_needed in [false, true] {
		let mut host = host_with(HostSetup {
			options: SimOptions {
				sleep_rules: SleepRules {
					sleep_allowed: allowed_and_needed,
					sleep_needed: allowed_and_needed,
				},
				..SimOptions::default()
			},
			..HostSetup::default()
		});
		let player = host.spawn_character(CharacterSpec::default());
		for _ in 0..10 {
			host.step();
		}
		fatigue_after_ten_updates.push(host.stat(player, Stat::Fatigue).unwrap());
	}
	let [never_builds_up, builds_up] = [fatigue_after_ten_updates[0], fatigue_after_ten_updates[1]];
	assert!(never_builds_up > 0.0);
	assert!(builds_up > never_builds_up * 9.0, "{fatigue_after_ten_updates:?}");
}

#[test]
fn the_stats_decrease_option_scales_the_hunger_step() {
	let mut steps = Vec::new();
	for stats_decrease in [StatsDecrease::VeryFast, StatsDecrease::Normal] {
		let mut host = host_with(HostSetup {
			options: SimOptions {
				stats_decrease,
				..SimOptions::default()
			},
			..HostSetup::default()
		});
		let player = host.spawn_character(CharacterSpec::default());
		host.step();
		steps.push(host.stat(player, Stat::Hunger).unwrap());
	}
	// spec B1: StatsDecrease 1 (very fast) is 2.0, 3 (normal) is 1.0
	assert!((steps[0] / steps[1] - 2.0).abs() < 1e-5);
}

#[test]
fn a_changed_tunable_copied_at_start_changes_the_rate() {
	let mut tunables = SimTunables::default();
	tunables.body.hunger_increase *= 3.0;
	let mut host = host_with(HostSetup {
		tunables,
		..HostSetup::default()
	});
	let player = host.spawn_character(CharacterSpec::default());

	host.step();

	let hunger = host.stat(player, Stat::Hunger).unwrap();
	assert!((hunger / EXAMPLE_HUNGER_STEP - 3.0).abs() < 1e-5);
}

#[test]
fn the_same_host_gives_the_same_characters_after_the_same_ticks() {
	let run = || {
		let mut host = CharacterHost::ticking(1, SimMode::Solo, HostSetup::default());
		let first = host.spawn_character(CharacterSpec::default());
		let second = host.spawn_character(CharacterSpec {
			in_room: false,
			..CharacterSpec::default()
		});
		for _ in 0..300 {
			host.step();
		}
		[first, second]
			.map(|c| [Stat::Hunger, Stat::Thirst, Stat::Boredom].map(|s| host.stat(c, s).unwrap()))
	};
	assert_eq!(run(), run());
}

// Spec V2 examples: a healthy unshod character, endurance full, has walk 0.629 and run 0.5015 once updated.
#[test]
fn the_movement_stage_sets_the_speed_variables_of_every_character_each_tick() {
	let mut host = host_at_example_rate();
	let first = host.spawn_character(CharacterSpec::default());
	let second = host.spawn_character(CharacterSpec::default());
	host.set_stat(second, Stat::Endurance, 0.2).unwrap();
	for _ in 0..3 {
		host.step();
	}
	let healthy = host.movement(first).unwrap().variables;
	assert!((healthy.walk - 0.629).abs() < 3e-5 && (healthy.run - 0.5015).abs() < 3e-5);
	let worn_out = host.movement(second).unwrap().variables;
	assert!(worn_out.walk < healthy.walk, "endurance level 3 slows the walk");
}

// Spec V7: the added pain falls by 0.005 times the multiplier at every update; here three ticks at 4.5.
#[test]
fn added_pain_falls_by_a_little_every_tick() {
	let mut host = host_at_example_rate();
	let character = host.spawn_character(CharacterSpec::default());
	host.change_part(character, |injuries: &mut Injuries| {
		injuries.part_mut(BodyPart::UpperLegLeft).additional_pain = 50.0;
	})
	.unwrap();
	for _ in 0..3 {
		host.step();
	}
	let pain =
		host.part::<Injuries>(character).unwrap().part(BodyPart::UpperLegLeft).additional_pain;
	assert!((50.0 - pain - 0.0675).abs() < 1e-4, "{pain}");
}

// The kept quirk (V2): with the switch on (the default) a barefoot character with a wounded leg walks faster.
#[test]
fn the_barefoot_wounded_quirk_is_kept_by_default_and_can_be_turned_off() {
	let walk_with = |quirks: MovementQuirks| {
		let mut host = host_with(HostSetup {
			movement_quirks: quirks,
			..HostSetup::default()
		});
		let character = host.spawn_character(CharacterSpec::default());
		host.change_part(character, |injuries: &mut Injuries| {
			injuries.part_mut(BodyPart::UpperLegLeft).fracture_time = 5.0;
		})
		.unwrap();
		host.step();
		host.step();
		host.movement(character).unwrap().variables.walk
	};
	let faithful = walk_with(MovementQuirks::default());
	let plain = walk_with(MovementQuirks {
		barefoot_wounded_walks_faster: false,
		..MovementQuirks::default()
	});
	assert!((faithful - 0.74).abs() < 3e-5, "the shoe factor is dropped");
	assert!((plain - 0.629).abs() < 3e-5, "the shoe factor stays");
}

// Compatibility duty (C1): a mod's change of the combat configuration is what the next read sees.
#[test]
fn the_combat_configuration_is_one_live_resource() {
	let mut host = host_at_example_rate();
	assert_eq!(host.combat_config().get(CombatKey::BaseWeaponDamageMultiplier), 0.3);
	host.combat_config_mut().set(CombatKey::BaseWeaponDamageMultiplier, 0.6);
	assert_eq!(host.combat_config().get(CombatKey::BaseWeaponDamageMultiplier), 0.6);
}
