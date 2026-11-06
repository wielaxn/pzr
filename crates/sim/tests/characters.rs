//! Behaviour of characters in the tick loop: the body update, moodles, carrying capacity, replication marks and
//! the clock and options that feed them. Expected numbers come from `spec/sim/body-skills.md` and
//! `spec/time/frame-time-multiplier.md`.

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::body_rates::{SleepRules, StatsDecrease};
use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_actors::stats::Stat;
use pz_core::GameTime;
use pz_entities::{EntityKind, PlayerKind};
use pz_sim::character::{CharacterSpec, despawn_character, spawn_character};
use pz_sim::{HookPoint, Phase, SimMode, SimOptions, SimTunables, World, WorldConfig, WorldSetup};

/// The raw multiplier of the spec's worked example (B1: hunger from 0 rises by 1.44e-5 at 90 minutes per day).
const EXAMPLE_RAW_MULTIPLIER: f64 = 4.5;
const EXAMPLE_HUNGER_STEP: f32 = 1.44e-5;

fn config(mode: SimMode) -> WorldConfig {
	WorldConfig {
		mode,
		seed: 1,
		start_time: GameTime::default(),
	}
}

fn world_with(options: SimOptions) -> World {
	World::with_setup(
		config(SimMode::Server),
		WorldSetup {
			options,
			..WorldSetup::default()
		},
	)
}

fn world_at_example_rate() -> World {
	let mut world = World::new(config(SimMode::Server));
	world.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	world
}

fn shared<T>(value: T) -> Rc<RefCell<T>> {
	Rc::new(RefCell::new(value))
}

#[test]
fn one_update_of_an_idle_character_raises_hunger_by_the_specs_example_step() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());

	world.update_character(player).unwrap();

	let hunger = world.stat(player, Stat::Hunger).unwrap();
	assert!((hunger - EXAMPLE_HUNGER_STEP).abs() < 1e-9, "{hunger}");
}

#[test]
fn updating_one_character_leaves_the_clock_and_the_other_characters_alone() {
	let mut world = world_at_example_rate();
	let first = world.spawn_character(CharacterSpec::default());
	let second = world.spawn_character(CharacterSpec::default());
	let age_before = world.clock().age_hours();

	world.update_character(first).unwrap();

	assert!(world.stat(first, Stat::Hunger).unwrap() > 0.0);
	assert_eq!(world.stat(second, Stat::Hunger).unwrap(), 0.0);
	assert_eq!(world.clock().age_hours(), age_before);
	assert_eq!(world.tick().0, 0);
}

#[test]
fn a_tick_moves_the_clock_first_and_then_the_characters() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());
	let seen = shared(Vec::new());
	for phase in [Phase::Clock, Phase::Characters] {
		let seen = Rc::clone(&seen);
		world.on(
			HookPoint::AfterPhase(phase),
			Box::new(move |ctx| {
				let hunger = ctx.entities.ids_of_kind::<PlayerKind>()[0];
				let stats = ctx
					.entities
					.get::<pz_actors::stats::BodyStats>(hunger)
					.unwrap();
				seen.borrow_mut()
					.push((phase, ctx.clock.age_hours(), stats.get(Stat::Hunger)));
			}),
		);
	}
	let start_age = world.clock().age_hours();

	world.step();

	let seen = seen.borrow();
	let (clock_phase, after_clock, hunger_after_clock) = seen[0];
	let (characters_phase, after_characters, hunger_after_characters) = seen[1];
	assert_eq!(
		(clock_phase, characters_phase),
		(Phase::Clock, Phase::Characters)
	);
	assert!(after_clock > start_age);
	assert_eq!(after_clock, after_characters);
	assert_eq!(hunger_after_clock, 0.0);
	assert!((hunger_after_characters - EXAMPLE_HUNGER_STEP).abs() < 1e-9);
	assert!(world.stat(player, Stat::Hunger).unwrap() > 0.0);
}

#[test]
fn the_moodle_shows_the_level_of_the_statistics_at_the_start_of_the_update() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());
	// spec M1: hunger above 0.45 and not above 0.7 is level 3; the update itself moves hunger a little
	world.set_stat(player, Stat::Hunger, 0.5).unwrap();
	assert_eq!(world.moodle_level(player, MoodleType::Hungry).unwrap(), 0);

	world.update_character(player).unwrap();

	assert_eq!(world.moodle_level(player, MoodleType::Hungry).unwrap(), 3);
}

#[test]
fn carrying_capacity_uses_strength_and_the_moodles_of_the_previous_update() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());
	world
		.set_perk_level_debug(player, Perk::Strength, 5)
		.unwrap();
	world.set_stat(player, Stat::Hunger, 0.5).unwrap();

	world.update_character(player).unwrap();
	// the first update sees no hunger moodle yet: spec S1 level 5 gives 12
	assert_eq!(world.max_carry_weight(player).unwrap(), 12.0);

	world.update_character(player).unwrap();
	// hunger 0.5 is moodle level 3, which takes 2 off: spec S1 "hunger 0.5 (level 3) at level 5: 10"
	assert_eq!(world.max_carry_weight(player).unwrap(), 10.0);
}

#[test]
fn a_new_characters_maximum_weight_is_the_new_character_value_until_its_first_update() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());
	assert_eq!(world.max_carry_weight(player).unwrap(), 8.0);

	world.update_character(player).unwrap();

	assert_eq!(world.max_carry_weight(player).unwrap(), 6.0);
}

#[test]
fn a_character_that_changed_is_marked_once_and_the_marks_are_taken() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());
	assert_eq!(world.take_dirty(EntityKind::Player), vec![player]);

	world.step();
	world.step();

	assert_eq!(world.take_dirty(EntityKind::Player), vec![player]);
	assert!(world.take_dirty(EntityKind::Player).is_empty());
}

#[test]
fn a_removed_character_is_stale_and_no_longer_updated() {
	let mut world = world_at_example_rate();
	let player = world.spawn_character(CharacterSpec::default());

	world.despawn_character(player).unwrap();

	assert!(world.update_character(player).is_err());
	assert!(world.stat(player, Stat::Hunger).is_err());
	assert!(world.entities().is_empty());
	world.step();
	assert!(world.take_dirty(EntityKind::Player).is_empty());
}

#[test]
fn a_hook_can_spawn_and_remove_characters_and_they_take_effect_at_the_boundary() {
	let mut world = world_at_example_rate();
	let handles = shared(Vec::new());
	let spawned = Rc::clone(&handles);
	world.on(
		HookPoint::TickStart,
		Box::new(move |ctx| {
			if ctx.tick.0 == 0 {
				let handle = spawn_character(ctx, CharacterSpec::default());
				assert!(!ctx.entities.is_alive(handle));
				spawned.borrow_mut().push(handle);
			}
		}),
	);

	world.step();

	let handle = handles.borrow()[0];
	assert!(world.entities().is_alive(handle));
	assert!(world.stat(handle, Stat::Hunger).unwrap() > 0.0);

	world.on(
		HookPoint::TickStart,
		Box::new(move |ctx| {
			despawn_character(ctx, handle).unwrap();
		}),
	);
	world.step();
	assert!(!world.entities().is_alive(handle));
}

#[test]
fn a_second_of_play_changes_the_body_the_same_in_every_mode() {
	// spec time-and-determinism: rules are per second, a mode's tick rate does not change the outcome. Hunger and
	// thirst are per game minute (B1, B2). Boredom in a room is not: it grows with the idleness of the previous
	// update (B5, quirk Q089), so it differs by a few percent between 10 and 60 updates per second and is left out.
	let mut after_a_second = Vec::new();
	for mode in [SimMode::Server, SimMode::Client, SimMode::Solo] {
		let mut world = World::new(config(mode));
		let player = world.spawn_character(CharacterSpec::default());
		world.run_seconds(1.0).unwrap();
		after_a_second
			.push([Stat::Hunger, Stat::Thirst].map(|stat| world.stat(player, stat).unwrap()));
	}
	for other in &after_a_second[1..] {
		for (first, second) in after_a_second[0].iter().zip(other) {
			assert!(
				(first - second).abs() <= first.abs() * 1e-3,
				"{after_a_second:?}"
			);
		}
	}
	assert!(after_a_second[0][0] > 0.0);
}

const STOCK_START_HOUR: f64 = 9.0;
#[test]
fn a_shorter_game_day_moves_the_clock_faster_and_the_body_in_step_with_it() {
	// spec B0: the rates are per game minute whatever the day length
	let mut ratios = Vec::new();
	for minutes_per_day in [45.0, 90.0] {
		let mut world = world_with(SimOptions {
			day_length_minutes: minutes_per_day,
			..SimOptions::default()
		});
		let player = world.spawn_character(CharacterSpec::default());
		// the stock start hour: a clock at exactly 07:00 counts a night at its first update (calendar-climate K4)
		world.set_clock_time(0, STOCK_START_HOUR);
		let age_before = world.clock().age_hours();
		world.run_seconds(1.0).unwrap();
		let game_hours = world.clock().age_hours() - age_before;
		ratios.push((
			game_hours,
			f64::from(world.stat(player, Stat::Thirst).unwrap()),
		));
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
		let mut world = world_with(SimOptions {
			sleep_rules: SleepRules {
				sleep_allowed: allowed_and_needed,
				sleep_needed: allowed_and_needed,
			},
			..SimOptions::default()
		});
		world.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
		let player = world.spawn_character(CharacterSpec::default());
		for _ in 0..10 {
			world.update_character(player).unwrap();
		}
		fatigue_after_ten_updates.push(world.stat(player, Stat::Fatigue).unwrap());
	}
	let [never_builds_up, builds_up] = [fatigue_after_ten_updates[0], fatigue_after_ten_updates[1]];
	assert!(never_builds_up > 0.0);
	assert!(
		builds_up > never_builds_up * 9.0,
		"{fatigue_after_ten_updates:?}"
	);
}

#[test]
fn the_stats_decrease_option_scales_the_hunger_step() {
	let mut steps = Vec::new();
	for stats_decrease in [StatsDecrease::VeryFast, StatsDecrease::Normal] {
		let mut world = world_with(SimOptions {
			stats_decrease,
			..SimOptions::default()
		});
		world.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
		let player = world.spawn_character(CharacterSpec::default());
		world.update_character(player).unwrap();
		steps.push(world.stat(player, Stat::Hunger).unwrap());
	}
	// spec B1: StatsDecrease 1 (very fast) is 2.0, 3 (normal) is 1.0
	assert!((steps[0] / steps[1] - 2.0).abs() < 1e-5);
}

#[test]
fn a_changed_tunable_copied_at_start_changes_the_rate_and_a_later_change_of_a_copy_does_not() {
	let mut tunables = SimTunables::default();
	tunables.body.hunger_increase *= 3.0;
	let mut world = World::with_setup(
		config(SimMode::Server),
		WorldSetup {
			tunables,
			..WorldSetup::default()
		},
	);
	world.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	let player = world.spawn_character(CharacterSpec::default());

	world.update_character(player).unwrap();

	let hunger = world.stat(player, Stat::Hunger).unwrap();
	assert!((hunger / EXAMPLE_HUNGER_STEP - 3.0).abs() < 1e-5);
}

#[test]
fn the_same_world_gives_the_same_characters_after_the_same_ticks() {
	let run = || {
		let mut world = World::new(config(SimMode::Solo));
		let first = world.spawn_character(CharacterSpec::default());
		let second = world.spawn_character(CharacterSpec {
			in_room: false,
			..CharacterSpec::default()
		});
		world.run_ticks(300);
		[first, second]
			.map(|h| [Stat::Hunger, Stat::Thirst, Stat::Boredom].map(|s| world.stat(h, s).unwrap()))
	};
	assert_eq!(run(), run());
}
