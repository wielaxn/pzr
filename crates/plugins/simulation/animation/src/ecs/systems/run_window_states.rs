//! Animation stage: the open-window and close-window states of the local player run (spec world-interaction WI11, WI12).
//!
//! The state is the action group's: it enters from `idle` on the event the task reported and leaves when its flag goes off. This step reads the events
//! of the nodes: the end of the start clip decides the outcome, an attempt of a struggle is drawn, the success event moves the sash, and the end of the
//! clip that finishes the state puts its flag off. It also ends the state on a movement key, counts the panic of a hammered interact key and smashes
//! the window above the limit.

use pz_actors::logic::perks::Perk;
use pz_actors::placement::Position;
use pz_actors::{
	LocalPlayer, Skills, WindowFlips, WindowTask, WindowTaskKind,
	ecs::components::known_traits::KnownTraits,
};
use pz_core::WorldRng;
use pz_entities::hecs::{Entity, World};
use pz_entities::{Resources, Time};
use pz_player::PlayerKeys;
use pz_player::logic::window::{Attempt, OpenOutcome, WindowPanic, attempt, open_outcome};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::{
	SquarePos, Terrain, WindowFound, WindowState, WindowToggleFacts, set_window_state_edit,
	toggle_window, toggle_window_edits, window_at,
};

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::ecs::resources::window_events::WindowEvents;
use crate::logic::window_states::{
	ANIM_LOOPED_EVENT, CLOSE_SUCCESS_EVENT, FAIL_PARAMETER, OPEN_ATTEMPT_EVENT, OPEN_SUCCESS_EVENT,
	OUTCOME_FAIL, OUTCOME_STRUGGLE, OUTCOME_SUCCESS, START_PARAMETER, SUCCESS_PARAMETER, end,
	is_in_state_of, set_outcome,
};
use crate::types::AnimationEvent;

const BURGLAR: &str = "base:burglar";

/// The event the machine climbs through a window on (player-traversal TV10).
const CLIMB_WINDOW_EVENT: &str = "EventClimbWindow";

/// For each local player with a window task: the task is followed through the state, the events of the nodes are acted on, and the task is dropped
/// when the state is over. The changes to the window are applied to the map at once.
pub fn run_window_states(
	world: &mut World,
	resources: &Resources,
) {
	let events = take_events(resources);
	let tasks: Vec<(Entity, WindowTask)> = world
		.query::<(Entity, &WindowTask, &LocalPlayer)>()
		.iter()
		.map(|(player, task, _)| (player, *task))
		.collect();
	for (player, task) in tasks {
		let mut step = Step {
			world,
			resources,
			player,
			task,
		};
		step.run(&events);
	}
}

fn take_events(resources: &Resources) -> Vec<AnimationEvent> {
	resources
		.write::<WindowEvents>()
		.map(|mut kept| std::mem::take(&mut kept.0))
		.unwrap_or_default()
}

/// One player's task in this update.
struct Step<'a> {
	world: &'a mut World,
	resources: &'a Resources,
	player: Entity,
	task: WindowTask,
}

impl Step<'_> {
	fn run(
		&mut self,
		events: &[AnimationEvent],
	) {
		if !self.task.started {
			return;
		}
		let state = self.state();
		if is_in_state_of(self.task.kind, &state) {
			self.remember_entered();
			self.act_on(events);
		} else {
			// The state is over (or the machine never took the event): the task ends with it.
			self.drop_task();
		}
	}

	fn state(&self) -> String {
		self.world
			.get::<&ActionMachine>(self.player)
			.map(|machine| machine.0.current.clone())
			.unwrap_or_default()
	}

	fn remember_entered(&mut self) {
		self.task.entered = true;
		if let Ok(mut task) = self.world.get::<&mut WindowTask>(self.player) {
			task.entered = true;
		}
	}

	fn act_on(
		&mut self,
		events: &[AnimationEvent],
	) {
		let player = self.player;
		for event in events.iter().filter(|event| event.actor == player) {
			self.on_event(event);
		}
		self.end_on_movement_key();
		self.count_panic();
	}

	fn on_event(
		&mut self,
		event: &AnimationEvent,
	) {
		match (event.name.as_str(), event.parameter.as_str()) {
			(ANIM_LOOPED_EVENT, START_PARAMETER) => self.decide_outcome(),
			(OPEN_ATTEMPT_EVENT, _) => self.resolve_attempt(),
			(OPEN_SUCCESS_EVENT | CLOSE_SUCCESS_EVENT, _) => self.move_the_sash(),
			(ANIM_LOOPED_EVENT, SUCCESS_PARAMETER | FAIL_PARAMETER) => self.end_state(),
			_ => {}
		}
	}

	/// The end of the start clip: opening is a struggle at a window nobody can open from here, else it gives way; shutting always gives way.
	fn decide_outcome(&mut self) {
		let outcome = match self.task.kind {
			WindowTaskKind::Close => OUTCOME_SUCCESS,
			WindowTaskKind::Open => {
				let Some(window) = self.window() else {
					return self.end_state();
				};
				match open_outcome(&window.state, self.player_is_outdoors()) {
					OpenOutcome::Success => OUTCOME_SUCCESS,
					OpenOutcome::Struggle => OUTCOME_STRUGGLE,
				}
			}
		};
		self.set_outcome(outcome);
	}

	// pzr:dev D568 the struggle's attempt spends no endurance, and the clips' own root motion does not move the player
	/// The end of one loop of a struggle.
	fn resolve_attempt(&mut self) {
		let Some(window) = self.window() else {
			return self.end_state();
		};
		let (strength, burglar) = self.strength_and_trait();
		let mut rng = self.rng();
		match attempt(&window.state, strength, burglar, |probability| rng.chance(probability)) {
			Attempt::Fails => self.set_outcome(OUTCOME_FAIL),
			Attempt::Opens => self.set_outcome(OUTCOME_SUCCESS),
			Attempt::LockBreaks => {
				let broken = WindowState {
					permanently_locked: true,
					..window.state
				};
				self.apply(vec![set_window_state_edit(&window, broken)]);
				self.end_state();
			}
			Attempt::Struggles => {}
		}
	}

	/// The success event: the sash moves, and the Lua is told a container changed.
	fn move_the_sash(&mut self) {
		let Some(window) = self.window() else {
			return;
		};
		let result = toggle_window(&WindowToggleFacts {
			window: window.state,
			by_zombie: false,
			zombies_trigger_alarms: false,
		});
		let edits = {
			let Some(terrain) = self.resources.read::<Terrain>() else {
				return;
			};
			let view = terrain.view();
			toggle_window_edits(&*view, &window, &result)
		};
		self.apply(edits);
		if let Some(mut flips) = self.resources.write::<WindowFlips>().filter(|_| result.flipped) {
			flips.0.push(self.player);
		}
	}

	// pzr:dev D567 only a movement key ends the state; the cancel-action key is not asked because the input has no such binding
	/// A movement key ends the state: the flag goes off and the machine leaves for `idle` in the next update.
	fn end_on_movement_key(&mut self) {
		let Some(keys) = self.resources.read::<PlayerKeys>() else {
			return;
		};
		let pressed =
			keys.moves.forward || keys.moves.backward || keys.moves.left || keys.moves.right;
		drop(keys);
		if pressed {
			self.end_state();
		}
	}

	// pzr:dev D564 the panic of a hammered interact key is a counter of the state itself that ends with it, where the original keeps a panic value of the player; the smash above the limit is source only and unconfirmed, and the climb that follows it is the traversal's
	fn count_panic(&mut self) {
		if self.task.kind != WindowTaskKind::Open {
			return;
		}
		let key_down = self.resources.read::<PlayerKeys>().is_some_and(|keys| keys.interact);
		let seconds = self.resources.read::<Time>().map_or(0.0, |time| time.delta());
		let mut panic = self
			.world
			.get::<&WindowPanic>(self.player)
			.map_or_else(|_| WindowPanic::starting(key_down), |panic| *panic);
		panic.update(key_down, seconds);
		let _ = self.world.insert_one(self.player, panic);
		if panic.smashes() {
			self.smash_and_climb();
		}
	}

	fn smash_and_climb(&mut self) {
		if let Some(window) = self.window() {
			let smashed = WindowState {
				smashed: true,
				glass_removed: false,
				..window.state
			};
			self.apply(vec![set_window_state_edit(&window, smashed)]);
		}
		if let Ok(mut events) = self.world.get::<&mut ReportedEvents>(self.player) {
			events.report(CLIMB_WINDOW_EVENT);
		}
		let _ = self.world.remove_one::<WindowPanic>(self.player);
	}

	fn set_outcome(
		&mut self,
		outcome: &str,
	) {
		if let Ok(mut variables) = self.world.get::<&mut AnimationVariables>(self.player) {
			set_outcome(self.task.kind, outcome, &mut variables);
		}
	}

	/// The flag goes off: that is the state's exit.
	fn end_state(&mut self) {
		if let Ok(mut variables) = self.world.get::<&mut AnimationVariables>(self.player) {
			end(self.task.kind, &mut variables);
		}
	}

	fn drop_task(&mut self) {
		self.end_state();
		let _ = self.world.remove_one::<WindowTask>(self.player);
		let _ = self.world.remove_one::<WindowPanic>(self.player);
	}

	fn window(&self) -> Option<WindowFound> {
		let terrain = self.resources.read::<Terrain>()?;
		let view = terrain.view();
		let [x, y, z] = self.task.square;
		window_at(&*view, SquarePos::new(x, y, z), self.task.index)
	}

	/// Whether the player stands where no room is: outdoors.
	fn player_is_outdoors(&self) -> bool {
		let Ok(position) = self.world.get::<&Position>(self.player) else {
			return false;
		};
		let square =
			SquarePos::new(position.x.floor() as i32, position.y.floor() as i32, position.level);
		drop(position);
		let Some(terrain) = self.resources.read::<Terrain>() else {
			return false;
		};
		let view = terrain.view();
		view.room_at(square).is_none()
	}

	fn strength_and_trait(&self) -> (i32, bool) {
		let strength = self
			.world
			.get::<&Skills>(self.player)
			.map_or(0, |skills| i32::from(skills.level(Perk::Strength)));
		let burglar =
			self.world.get::<&KnownTraits>(self.player).is_ok_and(|traits| traits.has(BURGLAR));
		(strength, burglar)
	}

	/// The stream of this player's draws in this update.
	fn rng(&self) -> WorldRng {
		let seed = self.resources.read::<WorldSeedNumber>().map_or(0, |seed| seed.0);
		let tick = self.resources.read::<Time>().map_or(0, |time| time.ticks());
		WorldRng::for_stream(
			WorldSeedNumber(seed).phase_seed(tick, SimStage::Animation),
			self.player.to_bits().get(),
		)
	}

	fn apply(
		&mut self,
		edits: Vec<WorldEdit>,
	) {
		if edits.is_empty() {
			return;
		}
		let mut commands = WorldCommands::new();
		edits.into_iter().for_each(|edit| commands.record(edit));
		if let Some(mut terrain) = self.resources.write::<Terrain>() {
			terrain.apply(&mut commands, self.world);
		}
	}
}
