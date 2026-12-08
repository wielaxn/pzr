//! The life of the running action: beginning it, the character's update of it, and the calls that stop it (spec timed-actions TA3 to TA10;
//! player-interaction PJ2, PJ3, PJ5). The world is never borrowed while a Lua callback runs: the callbacks call back into the character.

use pz_actors::logic::timed_action::{Ending, ending_of};
use pz_actors::{ActionId, InputFacts, StopCall, input_stop_calls};
use pz_entities::hecs::Entity;
use pz_lua::Exception;

use super::animation::stop_timed_action_anim;
use super::callbacks::{is_valid, lets_start, notify, notify_event};
use super::stack::{actions_of, head_of, set_actions};
use crate::support::host::Host;

/// `character:StartAction(action)`: the stack becomes this one action, and when the action is valid right now it is asked to start at once, inside
/// this call (TA3). An action that is not valid stays on the stack unstarted until the next update removes it.
pub fn start_action(
	host: &Host,
	character: Entity,
	id: ActionId,
) -> Result<(), Exception> {
	set_actions(host, character, vec![id])?;
	if is_valid(host, id) {
		start_when_it_lets(host, id);
	}
	Ok(())
}

/// Starts the action when its `waitToStart` says so (TA4): the force flags and the current time are cleared, then the Lua `start` runs.
fn start_when_it_lets(
	host: &Host,
	id: ActionId,
) {
	if !lets_start(host, id) {
		return;
	}
	host.timed_actions_mut().action_mut(id).begin();
	notify(host, id, "start");
}

/// The stop calls the player's own input makes this update (PJ5): walking or running by its own input, following a path, holding the aim input.
/// `facts` says what the player does; whether the head action owns the animation is read from the action.
pub fn stop_by_input(
	host: &Host,
	character: Entity,
	facts: InputFacts,
) -> Result<(), Exception> {
	let Some(id) = head_of(host, character)? else {
		return Ok(());
	};
	let facts = InputFacts {
		animation_overridden: host.timed_actions().action(id).override_animation,
		..facts
	};
	for call in input_stop_calls(facts) {
		stop_call(host, character, call)?;
	}
	Ok(())
}

/// One update of the character's action, counting `multiplier` (the game's update multiplier) of time. Nothing happens for a character without one.
pub fn update_character(
	host: &Host,
	character: Entity,
	multiplier: f32,
) -> Result<(), Exception> {
	let Some(id) = head_of(host, character)? else {
		return Ok(());
	};
	let valid = is_valid(host, id);
	if valid && !host.timed_actions().action(id).is_started() {
		start_when_it_lets(host, id);
	} else if valid && counts_time(host, id) {
		host.timed_actions_mut().action_mut(id).count(multiplier);
		notify(host, id, "update");
	}
	let ending = ending_of(host.timed_actions().action(id), valid);
	end_action(host, character, id, ending)
}

/// An animation event of the character reaches the action that runs, started or not (TA13).
pub fn deliver_event(
	host: &Host,
	character: Entity,
	event: &str,
	parameter: &str,
) -> Result<(), Exception> {
	if let Some(id) = head_of(host, character)? {
		notify_event(host, id, event, parameter);
	}
	Ok(())
}

/// An action that has not finished and is not forced to end has its time counted and its `update` called.
fn counts_time(
	host: &Host,
	id: ActionId,
) -> bool {
	let book = host.timed_actions();
	let action = book.action(id);
	!action.is_finished() && !action.force_complete && !action.force_stop
}

fn end_action(
	host: &Host,
	character: Entity,
	id: ActionId,
	ending: Ending,
) -> Result<(), Exception> {
	match ending {
		Ending::Continue => Ok(()),
		Ending::Stop => stop_running(host, character, id),
		Ending::Perform {
			then_stop,
		} => perform_and_complete(host, character, id, then_stop),
	}
}

/// The action ends its animation (TA11: the engine does it at `perform` unless the action loops, and at `stop`), then the Lua callback runs. A failure
/// to clear the variables is written to the console and does not stop the callback.
fn end_animation_then(
	host: &Host,
	id: ActionId,
	callback: &str,
) {
	if let Err(error) = stop_timed_action_anim(host, id) {
		host.client()
			.console
			.borrow_mut()
			.push(format!("stopping the action animation failed: {}", error.0));
	}
	notify(host, id, callback);
}

/// TA5: the Lua `perform` runs first (the shipped one begins the next queued action, whose `start` runs inside it and replaces the stack), then
/// `complete`. After that, when the action is not looped (read after `perform` returned) and is still the head, it is removed. With the stop flag
/// set as well (TA9) it is removed whatever its loop flag says, and its `stop` runs last.
fn perform_and_complete(
	host: &Host,
	character: Entity,
	id: ActionId,
	then_stop: bool,
) -> Result<(), Exception> {
	if host.timed_actions().action(id).looped {
		notify(host, id, "perform");
	} else {
		end_animation_then(host, id, "perform");
	}
	notify(host, id, "complete");
	let leaves = then_stop || !host.timed_actions().action(id).looped;
	if leaves && head_of(host, character)? == Some(id) {
		remove_from_stack(host, character, id)?;
	}
	host.timed_actions_mut().action_mut(id).force_complete = false;
	if then_stop {
		end_animation_then(host, id, "stop");
	}
	if leaves {
		host.timed_actions_mut().release_table(id);
	}
	Ok(())
}

/// An action that is stopped by the end rules: `stop` is called when it had started; one that never started is removed without a call (TA7).
fn stop_running(
	host: &Host,
	character: Entity,
	id: ActionId,
) -> Result<(), Exception> {
	remove_from_stack(host, character, id)?;
	if host.timed_actions().action(id).is_started() {
		end_animation_then(host, id, "stop");
	}
	host.timed_actions_mut().release_table(id);
	Ok(())
}

/// The action leaves the stack.
fn remove_from_stack(
	host: &Host,
	character: Entity,
	id: ActionId,
) -> Result<(), Exception> {
	let mut actions = actions_of(host, character)?;
	actions.retain(|held| *held != id);
	set_actions(host, character, actions)
}

/// The stop calls (TA6): when the call applies to the head action, its `stop` runs if it had started, else its `interruptWaitToStart` (the aiming call
/// never calls that), and the stack is emptied.
pub fn stop_call(
	host: &Host,
	character: Entity,
	call: StopCall,
) -> Result<(), Exception> {
	let Some(id) = head_of(host, character)? else {
		return Ok(());
	};
	let (applies, started) = {
		let book = host.timed_actions();
		(call.stops(book.action(id)), book.action(id).is_started())
	};
	if !applies {
		return Ok(());
	}
	set_actions(host, character, Vec::new())?;
	if started {
		end_animation_then(host, id, "stop");
	} else if call.interrupts_waiting_action() {
		notify(host, id, "interruptWaitToStart");
	}
	host.timed_actions_mut().release_table(id);
	Ok(())
}
