//! What an action does to the character's animation variables and hand models (spec timed-actions TA11, TA12).

use pz_actors::logic::timed_action::{HandModel, HandOverride};
use pz_actors::{ActionId, ScriptVariable};
use pz_lua::Exception;

use crate::support::character_variables::{
	change_variables, override_weapon_type, restore_weapon_type,
};
use crate::support::host::Host;

/// The variable that names the action animation.
const PERFORMING_ACTION: &str = "PerformingAction";
/// The variable the action group's sub-state of actions waits for.
const IS_PERFORMING_AN_ACTION: &str = "IsPerformingAnAction";

/// `setAnimVariable`: the name goes into the action's list once and the character variable is set.
pub fn set_anim_variable(
	host: &Host,
	id: ActionId,
	name: &str,
	value: ScriptVariable,
) -> Result<(), Exception> {
	let character = {
		let mut book = host.timed_actions_mut();
		book.action_mut(id).remember_animation_variable(name);
		book.character_of(id)
	};
	change_variables(host, character, |variables| variables.set_for_action(name, value))
}

/// `setActionAnim`: the animation name, and the character counts as performing an action.
pub fn set_action_anim(
	host: &Host,
	id: ActionId,
	name: &str,
) -> Result<(), Exception> {
	set_anim_variable(host, id, PERFORMING_ACTION, ScriptVariable::Text(name.to_owned()))?;
	let character = host.timed_actions().character_of(id);
	change_variables(host, character, |variables| {
		variables.set_for_action(IS_PERFORMING_AN_ACTION, ScriptVariable::Flag(true))
	})
}

/// `stopTimedActionAnim`: every variable the action set is cleared, the character is no longer performing an action, and an override of the hand
/// models is taken off (the weapon type reads from the real hands again).
pub fn stop_timed_action_anim(
	host: &Host,
	id: ActionId,
) -> Result<(), Exception> {
	let (character, names, overrode_hands) = {
		let mut book = host.timed_actions_mut();
		let character = book.character_of(id);
		let action = book.action_mut(id);
		let names = std::mem::take(&mut action.animation_variables);
		(character, names, action.hand_override.take().is_some())
	};
	change_variables(host, character, |variables| {
		for name in &names {
			variables.clear_for_action(name);
		}
		variables.set_for_action(IS_PERFORMING_AN_ACTION, ScriptVariable::Flag(false));
	})?;
	if overrode_hands {
		restore_weapon_type(host, character)?;
	}
	Ok(())
}

/// `setOverrideHandModels...`: the action shows these models instead of the hands.
pub fn set_hand_override(
	host: &Host,
	id: ActionId,
	primary: HandModel,
	secondary: HandModel,
) {
	host.timed_actions_mut().action_mut(id).hand_override = Some(HandOverride {
		primary,
		secondary,
	});
}

/// `overrideWeaponType`: the weapon type from the override's models; with no override the hands are used.
pub fn override_weapon(
	host: &Host,
	id: ActionId,
) -> Result<(), Exception> {
	let (character, held) = {
		let book = host.timed_actions();
		(book.character_of(id), book.action(id).hand_override.clone())
	};
	match held {
		Some(held) => override_weapon_type(host, character, &held.primary, &held.secondary),
		None => restore_weapon_type(host, character),
	}
}

/// `restoreWeaponType`: the weapon type from the real hands.
pub fn restore_weapon(
	host: &Host,
	id: ActionId,
) -> Result<(), Exception> {
	let character = host.timed_actions().character_of(id);
	restore_weapon_type(host, character)
}
