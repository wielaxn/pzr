//! The footstep events of the walking nodes (animation-state AS19, AS21): two to a cycle, at 0.2 and 0.65 of the player's walk clip and at
//! 0.15 and 0.6 of the zombie's, announced to the plugins after the Animation stage.

mod support;

use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{AnimationEvent, AnimationVariables, FiredEvents};
use pz_entities::{In, Plugin, PluginCtx, ResMut};
use pz_stages::SimStage;
use support::{Rig, media};

#[derive(Default)]
struct Heard(Vec<(usize, AnimationEvent)>);

#[derive(Default)]
struct Ticks(usize);

fn listen(
	fired: In<FiredEvents>,
	mut heard: ResMut<Heard>,
	mut ticks: ResMut<Ticks>,
) {
	let tick = ticks.0;
	ticks.0 += 1;
	heard.0.extend(fired.0.iter().cloned().map(|event| (tick, event)));
}

struct Listener;

impl Plugin for Listener {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Heard::default());
		ctx.resources.insert(Ticks::default());
		ctx.add_system(SimStage::Vision, listen);
	}
}

fn rig_with_listener(
	kind: &str,
	folder: &str,
) -> Option<Rig> {
	let media = media()?;
	let library = pz_animation::install::load_animation_library(&media, &[kind]).ok()?;
	let clips = pz_animation::install::load_clip_store(&media, &[folder], 4).ok()?;
	let mut app = pz_entities::App::new(&SimStage::ALL);
	app.resources.insert(library);
	app.resources.insert(clips);
	app.add_plugin(pz_animation::ActorAnimationPlugin);
	app.add_plugin(Listener);
	let mut runner = app.finish().expect("the plugins plan");
	runner.set_stepping(pz_entities::Stepping::Fixed {
		tick_rate: 60.0,
		max_catch_up: 5,
	});
	Some(Rig {
		runner,
	})
}

/// The ticks at which footsteps with this parameter were heard, after the first `settle` ticks.
fn footstep_ticks(
	rig: &Rig,
	parameter: &str,
	settle: usize,
) -> Vec<usize> {
	let heard = rig.runner.resources.read::<Heard>().expect("the listener");
	heard
		.0
		.iter()
		.filter(|(tick, event)| {
			*tick >= settle && event.name == "Footstep" && event.parameter == parameter
		})
		.map(|(tick, _)| *tick)
		.collect()
}

/// The gaps between footsteps in seconds alternate between the two parts of the cycle.
fn assert_gaps(
	ticks: &[usize],
	cycle_seconds: f32,
	first_fraction: f32,
	second_fraction: f32,
) {
	let (short, long) = (
		(second_fraction - first_fraction) * cycle_seconds,
		(1.0 - second_fraction + first_fraction) * cycle_seconds,
	);
	assert!(ticks.len() >= 8, "{} footsteps", ticks.len());
	let gaps: Vec<f32> = ticks.windows(2).map(|pair| (pair[1] - pair[0]) as f32 / 60.0).collect();
	for pair in gaps.chunks(2).filter(|pair| pair.len() == 2) {
		let (a, b) = (pair[0].min(pair[1]), pair[0].max(pair[1]));
		assert!(
			(a - short).abs() < 0.04 && (b - long).abs() < 0.04,
			"gaps {a} and {b} against {short} and {long}: {gaps:?}"
		);
	}
}

#[test]
fn the_player_steps_at_two_fractions_of_the_walk_cycle() {
	let Some(mut rig) = rig_with_listener("player", "Bob") else {
		return;
	};
	let mut variables = player_defaults();
	variables.set_flag("isMoving", true);
	rig.spawn("player", variables);
	for _ in 0..360 {
		rig.tick();
	}
	let ticks = footstep_ticks(&rig, "walk", 60);
	// One walk cycle of 0.6667 s at the node speed 1.04.
	assert_gaps(&ticks, 0.6667 / 1.04, 0.2, 0.65);
}

#[test]
fn the_zombie_steps_at_two_fractions_of_its_cycle() {
	let Some(mut rig) = rig_with_listener("zombie", "Zombie") else {
		return;
	};
	let mut variables = AnimationVariables::default();
	variables.set_flag("bMoving", true);
	variables.set_text("zombieWalkType", "1");
	rig.spawn("zombie", variables);
	for _ in 0..480 {
		rig.tick();
	}
	let ticks = footstep_ticks(&rig, "walk", 60);
	// Type 1 plays `Zombie_Walk` (0.6667 s) at the node speed 0.92.
	assert_gaps(&ticks, 0.6667 / 0.92, 0.15, 0.6);
}
