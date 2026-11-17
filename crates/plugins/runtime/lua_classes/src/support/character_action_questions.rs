//! What an action asks of the character that no rule of ours answers yet, or answers from the worn items: whether it sits, drags a corpse, is
//! driving, reads in the light it has, wears gloves that make it clumsy, and the calls of the animation and radio that follow an action (spec:
//! sim/timed-actions.md "Engine surface", TA26, TA32, TA40, TA53).

use pz_lua::{Exception, ParamType, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::{inventory, player};
use crate::support::character_start_members::state_of;
use crate::support::character_states::{AIM_STATE, IDLE_STATE, MOVEMENT_STATE, state_object};
use crate::support::params::{BOOLEAN, TEXT, nothing};
use crate::support::window_task_members::face_this_object;

/// The tag of the gloves that make the hands clumsy (the script's `AwkwardGloves`, in stored form).
const AWKWARD_GLOVES_TAG: &str = "base:awkwardgloves";

// pzr:dev D411 a character never sits, drags a corpse, drives, reads in too little light or has to turn: no sitting, dragging, vehicle, light or turn state exists yet, so the questions about them answer for a character who walks free in daylight
/// Adds the questions to `IsoGameCharacter`.
pub fn character_action_questions(b: ClassBuilder) -> ClassBuilder {
	let b = state_questions(b);
	let b = input_questions(b);
	let b = name_questions(b);
	worn_questions(b)
}

// pzr:dev D741 the state a character is in is one of three: aiming, moving by its own input, or standing (the stock's states for climbing, falling, sitting, attacking and the rest are not asked for yet)
/// The state object of the character: the value `State.instance()` gives for the state it is in.
fn current_state(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Ok(state) = state_of(c) else {
		return Ok(Return::Null);
	};
	let name = if state.aiming {
		AIM_STATE
	} else if state.moving {
		MOVEMENT_STATE
	} else {
		IDLE_STATE
	};
	state_object(c.lua(), name)
}

fn state_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("isSitting", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isSittingOnFurniture", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isDraggingCorpse", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isSeatedInVehicle", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("getVehicle", &[], "BaseVehicle", |_| Ok(Return::Null))
		// pzr:dev D745 no vehicle exists near a character or can be used by it: both questions answer nil
		.method("getNearVehicle", &[], "BaseVehicle", |_| Ok(Return::Null))
		.method("getUseableVehicle", &[], "BaseVehicle", |_| Ok(Return::Null))
		.method("getCurrentState", &[], "State", current_state)
		.method("tooDarkToRead", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("shouldBeTurning", &[], "boolean", |_| Ok(Return::Bool(false)))
}

// pzr:dev D412 the cancel-action key is not asked of the character: the cancel-action question answers false
fn input_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("pressedMovement", &[BOOLEAN], "boolean", |c| {
		Ok(Return::Bool(state_of(c)?.pressed_movement))
	})
		.method("pressedCancelAction", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("faceThisObject", &[ParamType::Object], "void", face_this_object)
		.method("updateEquippedRadioFreq", &[], "void", |_| nothing())
		.method("resetModel", &[], "void", |_| nothing())
		.method("transmitCompleteItemToClients", &[ParamType::Object], "void", |_| nothing())
		.method("playSound", &[TEXT], "long", |_| Ok(Return::Int(0)))
		.method("stopOrTriggerSound", &[ParamType::Long], "void", |_| nothing())
}

// pzr:dev D414 a character's full name is the forename and surname of the description the player made: the characters of a script have no names of their own
fn name_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("getFullName", &[], "String", |c| {
		let survivor = c.host.client().survivor.borrow();
		let name = format!("{} {}", survivor.forename, survivor.surname);
		Ok(Return::Text(name.trim().to_owned()))
	})
}

/// Gloves that make the hands clumsy are worn.
fn worn_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("isWearingAwkwardGloves", &[], "boolean", |c| {
		let inventory = inventory(c, player(c)?)?;
		let world = c.host.world()?;
		let items = world.items();
		let clumsy = items
			.worn_items(inventory)
			.into_iter()
			.any(|worn| items.item(worn).facts().has_tag(AWKWARD_GLOVES_TAG));
		Ok(Return::Bool(clumsy))
	})
}
