//! Rust mods on the whole simulation (ecs.md section 41): placebo plugins that read, replace and order systems of the integrated scene
//! through the public API only, and the plans they must be refused.

use std::collections::HashSet;

use pz_entities::hecs::Entity;
use pz_entities::{App, PlanError, Runner};
use pz_placebo_mods::broken::{
	HearingFromAnotherStagePlugin, HearingWithNoticesPlugin, HearingWithoutResponsesPlugin,
	PingPlugin, PongPlugin, ReplacesNothingPlugin, TallyAgainstTheOrderPlugin,
};
use pz_placebo_mods::reaction_tally::{ReactionTally, ReactionTallyPlugin, TallyBeforeGoalsPlugin};
use pz_placebo_mods::region_order::{RegionOrderPlugin, RegionWalkReport};
use pz_placebo_mods::senses::{
	DeafZombiesPlugin, KeenEarsByTunablesPlugin, KeenEarsOverDeafPlugin, KeenEarsPlugin,
};
use pz_placebo_mods::slow_metabolism::SlowMetabolismPlugin;
use pz_placebo_mods::spectator::{CrowdCentre, SpectatorPlugin, ZombieSightings};
use pz_sim_determinism::run::{self, HASH_EVERY};
use pz_sim_determinism::scene::{self, SceneError};
use pz_sim_determinism::state_hash::PartHashes;
use pz_sim_determinism::variation::{self, Variation};
use pz_stages::SimStage;
use pz_zombies::{Mind, Phase, ZombieStats};

/// Ticks of a run: long enough for the sounds, the horde call and the doors of the script.
const TICKS: u64 = 200;

/// The mods a run adds, as a function of the app.
type Mods = fn(&mut App);

fn no_mods(_: &mut App) {}

fn with_spectator(app: &mut App) {
	app.add_plugin(SpectatorPlugin);
}

fn with_region_order(app: &mut App) {
	app.add_plugin(RegionOrderPlugin);
}

fn with_deaf_zombies(app: &mut App) {
	app.add_plugin(DeafZombiesPlugin);
}

fn with_keen_ears(app: &mut App) {
	app.add_plugin(KeenEarsPlugin);
}

fn with_keen_ears_by_tunables(app: &mut App) {
	app.add_plugin(KeenEarsByTunablesPlugin);
}

fn with_deaf_then_keen(app: &mut App) {
	app.add_plugin(DeafZombiesPlugin);
	app.add_plugin(KeenEarsOverDeafPlugin);
}

fn with_slow_metabolism(app: &mut App) {
	app.add_plugin(SlowMetabolismPlugin);
}

fn with_reaction_tally(app: &mut App) {
	app.add_plugin(ReactionTallyPlugin);
}

fn with_tally_before_goals(app: &mut App) {
	app.add_plugin(TallyBeforeGoalsPlugin);
}

/// The parts of the state of a run in the reference way (serial).
fn reference_run(mods: Mods) -> Vec<PartHashes> {
	run::part_hashes(&Variation::REFERENCE, TICKS, mods)
}

/// Runs `mods` in every way of running the scene and says which ways gave another state than the serial run of the same mods.
fn disagreements(
	mods: Mods,
	reference: &[PartHashes],
) -> Vec<String> {
	variation::for_mods()
		.iter()
		.filter_map(|way| {
			let hashes = run::part_hashes(way, TICKS, mods);
			(hashes != reference).then(|| {
				let at = hashes.iter().zip(reference).position(|(a, b)| a != b);
				format!(
					"{}: first difference at tick {:?}",
					way.name,
					at.map(|n| (n as u64 + 1) * HASH_EVERY)
				)
			})
		})
		.collect()
}

fn assert_every_way_agrees(
	mods: Mods,
	reference: &[PartHashes],
) {
	let failures = disagreements(mods, reference);
	assert!(failures.is_empty(), "state differs from the serial run:\n{}", failures.join("\n"));
}

/// Fails with the first checkpoint where two runs differ and the parts that differ there, not with the hashes of the whole runs.
fn assert_same_run(
	one: &[PartHashes],
	other: &[PartHashes],
	message: &str,
) {
	let at = one.iter().zip(other).position(|(a, b)| a != b);
	assert!(
		at.is_none() && one.len() == other.len(),
		"{message}: first difference at tick {:?}: {:?} against {:?}",
		at.map(|n| (n as u64 + 1) * HASH_EVERY),
		at.map(|n| one[n]),
		at.map(|n| other[n])
	);
}

fn last(hashes: &[PartHashes]) -> PartHashes {
	*hashes.last().expect("a run has hashes")
}

/// The ticks at which a part of the state differs between two runs, as the number of checkpoints that differ.
fn checkpoints_differing(
	one: &[PartHashes],
	other: &[PartHashes],
	part: fn(&PartHashes) -> u64,
) -> usize {
	one.iter().zip(other).filter(|(a, b)| part(a) != part(b)).count()
}

/// The zombies that were reacting to a sound (turning to it before they walk) at any tick of the run.
fn zombies_drawn_by_sounds(mods: Mods) -> usize {
	let mut drawn: HashSet<Entity> = HashSet::new();
	run::play(&Variation::REFERENCE, TICKS, mods, |runner, _| {
		let mut minds = runner.world.query::<(Entity, &Mind, &ZombieStats)>();
		for (entity, mind, _) in minds.iter() {
			if matches!(mind.phase, Phase::Reacting { .. }) {
				drawn.insert(entity);
			}
		}
	});
	drawn.len()
}

fn wave_of(
	runner: &Runner,
	stage: SimStage,
	system: &str,
) -> Option<usize> {
	let plan = runner.plan(stage)?;
	let node =
		plan.order.iter().copied().find(|&n| runner.system_name(stage, n) == Some(system))?;
	plan.waves.iter().position(|wave| wave.contains(&node))
}

/// The order of a stage with `mods`, where the replacement stands exactly where the replaced system stands without them.
fn assert_replaced_in_place(
	mods: Mods,
	stage: SimStage,
	(replacement, replaced): (&str, &str),
) {
	let vanilla = run::play(&Variation::REFERENCE, 1, no_mods, |_, _| {});
	let modded = run::play(&Variation::REFERENCE, 1, mods, |_, _| {});
	let expected: Vec<&str> = vanilla.runner.order(stage);
	let found: Vec<&str> = modded
		.runner
		.order(stage)
		.into_iter()
		.map(|name| {
			if name == replacement {
				replaced
			} else {
				name
			}
		})
		.collect();
	assert_eq!(found, expected, "{replacement} does not stand where {replaced} stood");
}

#[test]
fn the_spectator_changes_nothing_and_runs_beside_the_writers() {
	let vanilla = reference_run(no_mods);
	let watched = reference_run(with_spectator);
	assert_same_run(&vanilla, &watched, "the spectator moved the state");
	assert_every_way_agrees(with_spectator, &vanilla);

	let scene = run::play(&Variation::REFERENCE, TICKS, with_spectator, |_, _| {});
	let sightings = scene.runner.resources.read::<ZombieSightings>().expect("sightings");
	assert_eq!(sightings.ticks, TICKS);
	assert!(sightings.zombies > 3 * 90, "the spectator saw {} zombies", sightings.zombies);
	assert!(sightings.walking > 0);
	let crowd = scene.runner.resources.read::<CrowdCentre>().expect("crowd");
	assert!(crowd.placed > sightings.zombies && crowd.centre.0 > 10_000.0);

	let plan = scene.runner.plan(SimStage::Audio).expect("the audio stage");
	let mut spectating = 0;
	for &node in &plan.order {
		let name = scene.runner.system_name(SimStage::Audio, node).expect("a name");
		if name.starts_with("spectator::") {
			spectating += 1;
			assert!(
				plan.edges.iter().all(|&(a, b)| a != node && b != node),
				"{name} is ordered against another system of the stage"
			);
		}
	}
	assert_eq!(spectating, 2);
	let watcher = wave_of(&scene.runner, SimStage::Audio, "spectator::watch_zombies");
	let writer = wave_of(&scene.runner, SimStage::Audio, "audio::change_mix");
	assert_eq!(
		watcher, writer,
		"the spectator does not run in the wave of a writer: {:?}",
		plan.waves
	);
	assert!(
		plan.tasks.widest_wave() >= 3,
		"the spectator and the writer are not tasks side by side"
	);
}

#[test]
fn walking_the_zombies_in_chunk_order_gives_the_same_state() {
	let vanilla = reference_run(no_mods);
	let scene = run::play(&Variation::REFERENCE, 1, with_region_order, |_, _| {});
	let order = scene.runner.order(SimStage::Zombies);
	assert!(order.contains(&"region_order::walk_in_chunk_order"), "{order:?}");
	assert!(!order.contains(&"zombies::follow_routes"), "{order:?}");
	let replaced = reference_run(with_region_order);
	assert_same_run(&vanilla, &replaced, "the chunk-order walk moved the state");
	assert_every_way_agrees(with_region_order, &vanilla);
	assert_replaced_in_place(
		with_region_order,
		SimStage::Zombies,
		("region_order::walk_in_chunk_order", "zombies::follow_routes"),
	);

	let played = run::play(&Variation::REFERENCE, TICKS, with_region_order, |_, _| {});
	let report = played.runner.resources.read::<RegionWalkReport>().expect("the walk report");
	println!("chunk-order walk: {report:?}");
	assert!(report.walked > 0, "no zombie was walked");
	assert!(
		report.ticks_reordered > 0,
		"the chunk order never differed from the order of the actions"
	);
}

#[test]
fn a_hearing_replacement_changes_only_what_the_zombies_do_about_sounds() {
	let vanilla = reference_run(no_mods);
	let deaf = reference_run(with_deaf_zombies);
	let keen = reference_run(with_keen_ears);
	let drawn_vanilla = zombies_drawn_by_sounds(no_mods);
	let drawn_deaf = zombies_drawn_by_sounds(with_deaf_zombies);
	let drawn_keen = zombies_drawn_by_sounds(with_keen_ears);
	println!(
		"zombies drawn by sounds: vanilla {drawn_vanilla}, deaf {drawn_deaf}, keen {drawn_keen}"
	);
	assert!(drawn_vanilla > 0, "the script's sounds draw no zombie");
	assert_eq!(drawn_deaf, 0, "a deaf zombie reacted to a sound");
	assert!(drawn_keen > drawn_vanilla, "wider ears did not draw more zombies");

	for (name, changed) in [("deaf", &deaf), ("keen", &keen)] {
		assert_ne!(
			last(changed).zombies,
			last(&vanilla).zombies,
			"{name}: the zombies did not change"
		);
		assert_eq!(
			last(changed).characters,
			last(&vanilla).characters,
			"{name}: the characters changed"
		);
		assert_eq!(last(changed).vision, last(&vanilla).vision, "{name}: the vision changed");
		assert_eq!(last(changed).audio, last(&vanilla).audio, "{name}: the audio changed");
		assert_eq!(last(changed).world, last(&vanilla).world, "{name}: the world changed");
		assert_eq!(last(changed).clocks, last(&vanilla).clocks, "{name}: the clocks changed");
		assert_eq!(checkpoints_differing(changed, &vanilla, |p| p.characters), 0);
		assert_eq!(checkpoints_differing(changed, &vanilla, |p| p.vision), 0);
		assert_eq!(checkpoints_differing(changed, &vanilla, |p| p.audio), 0);
		assert_eq!(checkpoints_differing(changed, &vanilla, |p| p.world), 0);
	}
	assert_replaced_in_place(
		with_deaf_zombies,
		SimStage::Zombies,
		("deaf_zombies::deaf_zombies", "zombies::perceive_hearing"),
	);
	assert_replaced_in_place(
		with_keen_ears,
		SimStage::Zombies,
		("keen_ears::keen_hearing", "zombies::perceive_hearing"),
	);
	assert_every_way_agrees(with_deaf_zombies, &deaf);
	assert_every_way_agrees(with_keen_ears, &keen);
}

#[test]
fn a_replacement_of_a_replacement_collapses_onto_the_last() {
	let keen = reference_run(with_keen_ears);
	let chained = reference_run(with_deaf_then_keen);
	assert_same_run(&keen, &chained, "the chain did not collapse onto the keen hearing");
	let scene = run::play(&Variation::REFERENCE, 1, with_deaf_then_keen, |_, _| {});
	let order = scene.runner.order(SimStage::Zombies);
	assert!(order.contains(&"keen_ears_over_deaf::keen_hearing"), "{order:?}");
	assert!(
		!order
			.iter()
			.any(|name| name.contains("deaf_zombies") || name.contains("perceive_hearing"))
	);
}

#[test]
fn a_rule_with_its_numbers_in_a_resource_needs_no_replacement() {
	let keen = reference_run(with_keen_ears);
	let by_numbers = reference_run(with_keen_ears_by_tunables);
	assert_same_run(
		&keen,
		&by_numbers,
		"changing the numbers is not the same as replacing the system",
	);
	let scene = run::play(&Variation::REFERENCE, 1, with_keen_ears_by_tunables, |_, _| {});
	assert!(scene.runner.order(SimStage::Zombies).contains(&"zombies::perceive_hearing"));
}

#[test]
fn replacing_a_character_rule_changes_only_the_characters() {
	let vanilla = reference_run(no_mods);
	let slow = reference_run(with_slow_metabolism);
	assert_ne!(last(&slow).characters, last(&vanilla).characters, "the characters did not change");
	assert_eq!(last(&slow).zombies, last(&vanilla).zombies);
	assert_eq!(last(&slow).vision, last(&vanilla).vision);
	assert_eq!(last(&slow).audio, last(&vanilla).audio);
	assert_eq!(last(&slow).world, last(&vanilla).world);
	assert_eq!(last(&slow).clocks, last(&vanilla).clocks);
	for checkpoint in 0..slow.len() {
		assert_eq!(slow[checkpoint].zombies, vanilla[checkpoint].zombies);
		assert_eq!(slow[checkpoint].vision, vanilla[checkpoint].vision);
	}
	assert_replaced_in_place(
		with_slow_metabolism,
		SimStage::Characters,
		("slow_metabolism::update_body_stats_slowly", "actors::update_body_stats"),
	);
	assert_every_way_agrees(with_slow_metabolism, &slow);
}

#[test]
fn a_system_can_be_ordered_after_a_vanilla_system_without_moving_the_vanilla_ones() {
	let scene = run::play(&Variation::REFERENCE, 1, with_reaction_tally, |_, _| {});
	let order = scene.runner.order(SimStage::Zombies);
	let place = |name: &str| {
		order.iter().position(|n| *n == name).unwrap_or_else(|| panic!("{name} in {order:?}"))
	};
	let tally = place("reaction_tally::tally_reactions");
	assert!(place("zombies::decide_goal") < tally, "{order:?}");

	let vanilla = reference_run(no_mods);
	assert_same_run(&vanilla, &reference_run(with_reaction_tally), "the tally moved the state");
	assert_every_way_agrees(with_reaction_tally, &vanilla);
}

#[test]
fn a_mod_ordered_between_two_vanilla_systems_fits_there_and_moves_nothing() {
	let vanilla_run = run::play(&Variation::REFERENCE, 1, no_mods, |_, _| {});
	let tallied_run = run::play(&Variation::REFERENCE, 1, with_tally_before_goals, |_, _| {});
	let tallied = tallied_run.runner.order(SimStage::Zombies);
	let place = |name: &str| {
		tallied.iter().position(|n| *n == name).unwrap_or_else(|| panic!("{name} in {tallied:?}"))
	};
	let tally = place("tally_before_goals::tally_reactions");
	assert!(place("zombies::decide_goal") < tally, "{tallied:?}");
	assert!(tally < place("zombies::apply_goal_changes"), "{tallied:?}");
	let without_tally: Vec<&str> = tallied
		.iter()
		.copied()
		.filter(|name| *name != "tally_before_goals::tally_reactions")
		.collect();
	assert_eq!(
		without_tally,
		vanilla_run.runner.order(SimStage::Zombies),
		"the vanilla systems changed their order"
	);

	let vanilla = reference_run(no_mods);
	assert_same_run(
		&vanilla,
		&reference_run(with_tally_before_goals),
		"the tally between the goals moved the state",
	);
	assert_every_way_agrees(with_tally_before_goals, &vanilla);
}

#[test]
fn a_mod_ordering_that_cannot_fit_between_the_vanilla_systems_is_refused() {
	fn mod_against_the_order(app: &mut App) {
		app.add_plugin(TallyAgainstTheOrderPlugin);
	}
	match refused_plan(mod_against_the_order) {
		PlanError::ModReordersVanilla {
			system,
			first,
			second,
		} => {
			assert_eq!(system, "tally_against_the_order::tally_reactions");
			let vanilla_run = run::play(&Variation::REFERENCE, 1, no_mods, |_, _| {});
			let order = vanilla_run.runner.order(SimStage::Zombies);
			let place =
				|name: &String| order.iter().position(|n| n == name).expect("a vanilla system");
			assert!(
				place(&first) < place(&second),
				"{first} and {second} are not in vanilla order"
			);
			// The mod asks for the tally after the action choice and before the goal changes; the refused pair is two
			// vanilla systems of the span between those two, whatever systems sit in it.
			let span_start = place(&"zombies::apply_goal_changes".to_owned());
			let span_end = place(&"zombies::choose_actions".to_owned());
			assert!(
				span_start <= place(&first) && place(&second) <= span_end,
				"{first} and {second} are not between the goal changes and the action choice"
			);
		}
		other => panic!("another refusal: {other:?}"),
	}
}

/// Reactions the tally counted in a run with `mods` (which must include the tally).
fn tallied_reactions(mods: Mods) -> u64 {
	let scene = run::play(&Variation::REFERENCE, TICKS, mods, |_, _| {});
	let tally = scene.runner.resources.read::<ReactionTally>().expect("the tally");
	tally.reactions
}

#[test]
fn a_mod_system_takes_the_handoff_of_a_replacement() {
	fn tally_and_keen(app: &mut App) {
		app.add_plugin(ReactionTallyPlugin);
		app.add_plugin(KeenEarsPlugin);
	}
	fn tally_and_deaf(app: &mut App) {
		app.add_plugin(ReactionTallyPlugin);
		app.add_plugin(DeafZombiesPlugin);
	}
	let vanilla = tallied_reactions(with_reaction_tally);
	let keen = tallied_reactions(tally_and_keen);
	let deaf = tallied_reactions(tally_and_deaf);
	println!("reactions counted: vanilla {vanilla}, keen {keen}, deaf {deaf}");
	assert!(vanilla > 0);
	assert!(keen > vanilla);
	assert_eq!(deaf, 0);
}

/// Adds the mods to the simulation's app and asks for the plan; hands back why it was refused.
fn refused_plan(mods: Mods) -> PlanError {
	let (mut app, _) = scene::vanilla_app().unwrap_or_else(|why: SceneError| panic!("{why:?}"));
	mods(&mut app);
	match app.finish() {
		Ok(_) => panic!("the plan was accepted"),
		Err(why) => why,
	}
}

#[test]
fn two_mods_replacing_one_system_are_refused() {
	fn both(app: &mut App) {
		app.add_plugin(DeafZombiesPlugin);
		app.add_plugin(KeenEarsPlugin);
	}
	match refused_plan(both) {
		PlanError::TwoReplacements {
			replaced,
			first,
			second,
		} => {
			assert_eq!(replaced, "perceive_hearing");
			assert_eq!(first, "deaf_zombies::deaf_zombies");
			assert_eq!(second, "keen_ears::keen_hearing");
		}
		other => panic!("another refusal: {other:?}"),
	}
}

#[test]
fn replacements_in_a_ring_are_refused() {
	fn ring(app: &mut App) {
		app.add_plugin(PingPlugin);
		app.add_plugin(PongPlugin);
	}
	assert!(matches!(refused_plan(ring), PlanError::ReplacementCycle { .. }));
}

#[test]
fn a_replacement_that_drops_a_handoff_leaves_its_taker_without_a_producer() {
	fn mod_that_drops(app: &mut App) {
		app.add_plugin(HearingWithoutResponsesPlugin);
	}
	match refused_plan(mod_that_drops) {
		PlanError::NoProducer {
			system,
		} => assert_eq!(system, "zombies::decide_goal"),
		other => panic!("another refusal: {other:?}"),
	}
}

#[test]
fn a_replacement_that_makes_a_handoff_another_system_makes_is_refused() {
	fn mod_that_doubles(app: &mut App) {
		app.add_plugin(HearingWithNoticesPlugin);
	}
	assert!(matches!(refused_plan(mod_that_doubles), PlanError::TwoProducers { .. }));
}

#[test]
fn a_replacement_in_another_stage_is_refused() {
	fn mod_in_vision(app: &mut App) {
		app.add_plugin(HearingFromAnotherStagePlugin);
	}
	assert!(matches!(refused_plan(mod_in_vision), PlanError::ReplacementInOtherStage { .. }));
}

#[test]
fn a_replacement_of_a_system_nobody_registered_is_refused() {
	fn mod_for_nothing(app: &mut App) {
		app.add_plugin(ReplacesNothingPlugin);
	}
	assert!(matches!(refused_plan(mod_for_nothing), PlanError::ReplacesNothing { .. }));
}

/// Systems that hold several rules in one, so that a mod can replace the whole or none: (stage, system, the rules inside it that a mod
/// cannot replace one by one). The list for the next splitting (ecs.md section 41); asserted so that it is kept when a system is split.
const COARSE_SYSTEMS: [(SimStage, &str, &str); 12] = [
	(
		SimStage::Characters,
		"actors::update_body_stats",
		"boredom, thirst, fatigue, stress, hunger and idleness: private helpers of one function",
	),
	(SimStage::Characters, "actors::refresh_moodles", "every moodle's level from the statistics"),
	(
		SimStage::Movement,
		"actors::set_speed_variables",
		"walk, run, injury walk and idle variables, and the gear factors",
	),
	(
		SimStage::Zombies,
		"zombies::perceive_hearing",
		"who hears a sound, how long the reaction takes, and the spot it walks to",
	),
	(
		SimStage::Zombies,
		"zombies::perceive_sight",
		"the cone, the distance and the chance of noticing a player",
	),
	(
		SimStage::Zombies,
		"zombies::follow_routes",
		"walking a route and the crossing of doors, windows and fences",
	),
	(
		SimStage::Zombies,
		"zombies::plan_routes",
		"when a zombie asks for a new route (turn, no route, door, moved target)",
	),
	(
		SimStage::World,
		"zombies::update_population",
		"spawning, absence, arrivals, indoor placement and outfits of the population",
	),
	(
		SimStage::World,
		"world::apply_world_edits",
		"every kind of edit of an object (open, close, lock, break)",
	),
	(
		SimStage::Zombies,
		"nav::run_path_searches",
		"the search itself, the cost of a step and the doors",
	),
	(
		SimStage::Vision,
		"vision::work_out_sight",
		"could-see and can-see flags with the windows, doors and the field",
	),
	(
		SimStage::Audio,
		"audio::play_sound_requests",
		"choosing the sound, its placement and the start",
	),
];

#[test]
fn the_systems_that_hold_several_rules_are_one_system_each() {
	let scene = run::play(&Variation::REFERENCE, 1, no_mods, |_, _| {});
	for (stage, system, rules) in COARSE_SYSTEMS {
		let order = scene.runner.order(stage);
		assert_eq!(
			order.iter().filter(|name| **name == system).count(),
			1,
			"{system} in {order:?}: {rules}"
		);
	}
}
