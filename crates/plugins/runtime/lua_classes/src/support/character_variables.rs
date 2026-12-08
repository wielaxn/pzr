//! The variables of a character the Lua sets and reads, and the `Weapon` variable the hands give (spec timed-actions TA11, TA12; player-inventory
//! PN2).

use pz_actors::logic::held_hands::{
	CAN_SHOVE_PRIMARY_VARIABLE, CAN_SHOVE_SECONDARY_VARIABLE, HandsHeld, HeldWeapon, LEFT_HAND_MASK_VARIABLE,
	RANGED_WEAPON_VARIABLE, RIGHT_HAND_MASK_VARIABLE, WEAPON_VARIABLE, WeaponType,
};
use pz_actors::{CharacterState, CharacterVariables, HandModel};
use pz_entities::hecs::Entity;
use pz_items::inventory::Hand;
use pz_lua::Exception;

use crate::support::host::{Host, fail};

/// Runs `change` on the character's variables; a character that has none yet gets an empty set first.
pub fn change_variables<R>(
	host: &Host,
	character: Entity,
	change: impl FnOnce(&mut CharacterVariables) -> R,
) -> Result<R, Exception> {
	let mut world = host.world_mut()?;
	if world.part::<CharacterVariables>(character).is_err() {
		world.insert_part(character, CharacterVariables::default()).map_err(fail)?;
	}
	world.change_part(character, change).map_err(fail)
}

/// The character's variables; a character that never had one has none set.
fn variables_of(
	host: &Host,
	character: Entity,
) -> Result<CharacterVariables, Exception> {
	Ok(host.world()?.part(character).unwrap_or_default())
}

/// Writes the `Weapon` and `rangedWeapon` variables: the type, or cleared (and not ranged) when the primary hand holds no weapon.
fn write_weapon_variables(
	host: &Host,
	character: Entity,
	weapon: Option<WeaponType>,
) -> Result<(), Exception> {
	change_variables(host, character, |variables| {
		match weapon {
			Some(kind) => variables.set_text(WEAPON_VARIABLE, kind.as_text()),
			None => variables.clear(WEAPON_VARIABLE),
		}
		variables.set_flag(RANGED_WEAPON_VARIABLE, weapon.is_some_and(WeaponType::is_ranged));
	})
}

/// The items in the character's hands.
fn hands_of(
	host: &Host,
	character: Entity,
) -> Result<HandsHeld, Exception> {
	let inventory = host.world()?.inventory_of(character).map_err(fail)?;
	Ok(HandsHeld::of_inventory(&host.world()?.items(), inventory))
}

/// `restoreWeaponType` and the hand setters: the weapon type from the real hands.
pub fn restore_weapon_type(
	host: &Host,
	character: Entity,
) -> Result<(), Exception> {
	let hands = hands_of(host, character)?;
	let weapon = hands.weapon_type(&host.world()?.items());
	write_weapon_variables(host, character, weapon)
}

/// `overrideWeaponType`: the weapon type from the hand models an action shows instead of the hands.
pub fn override_weapon_type(
	host: &Host,
	character: Entity,
	primary: &HandModel,
	secondary: &HandModel,
) -> Result<(), Exception> {
	let weapon = match primary {
		HandModel::Item(item) => {
			let both = primary == secondary;
			HeldWeapon::of_item(host.world()?.items().item(*item)).map(|held| held.weapon_type(both))
		}
		HandModel::Empty | HandModel::Named(_) => None,
	};
	write_weapon_variables(host, character, weapon)
}

/// `getVariableString`: a variable the Lua set, and for the two hand masks and the two shove flags what the hands give (spec held-items HI5,
/// HI6): a mask a script set wins, the shove flags are always computed.
pub fn variable_text(
	host: &Host,
	character: Entity,
	name: &str,
) -> Result<String, Exception> {
	let variables = variables_of(host, character)?;
	if let Some(hand) = hand_of_mask_variable(name) {
		return Ok(hands_of(host, character)?.mask_variable(&host.world()?.items(), hand, &variables));
	}
	match hand_of_shove_variable(name) {
		Some(hand) => Ok(shove_flag(host, character, hand)?.to_string()),
		None => Ok(variables.text(name)),
	}
}

/// `getVariableBoolean`: as [`variable_text`], the value as a flag.
pub fn variable_flag(
	host: &Host,
	character: Entity,
	name: &str,
) -> Result<bool, Exception> {
	if let Some(flag) = attack_flag_named(name) {
		let state: CharacterState = host.world()?.part(character).unwrap_or_default();
		return Ok(flag(&state));
	}
	match hand_of_shove_variable(name) {
		Some(hand) => shove_flag(host, character, hand),
		None => Ok(variable_text(host, character, name)?.eq_ignore_ascii_case("true")),
	}
}

/// Reads one flag of a character's state.
type StateFlag = fn(&CharacterState) -> bool;

/// The reader of the animation variable `name` when it is one of the four attack flags the animation plugin publishes in the character's state.
fn attack_flag_named(name: &str) -> Option<StateFlag> {
	let readers: [(&str, StateFlag); 4] = [
		("initiateAttack", |state| state.initiate_attack),
		("AttackAnim", |state| state.attack_started),
		("bDoShove", |state| state.do_shove),
		("bDoStomp", |state| state.do_stomp),
	];
	readers.into_iter().find(|(known, _)| known.eq_ignore_ascii_case(name)).map(|(_, reader)| reader)
}

/// `getVariableFloat`: the number a script gave the variable, else `default`.
pub fn variable_number(
	host: &Host,
	character: Entity,
	name: &str,
	default: f32,
) -> Result<f32, Exception> {
	let world = host.world()?;
	let script: CharacterVariables = world.part(character).unwrap_or_default();
	Ok(script.number(name).unwrap_or(default))
}

fn shove_flag(
	host: &Host,
	character: Entity,
	hand: Hand,
) -> Result<bool, Exception> {
	Ok(hands_of(host, character)?.can_punch(&host.world()?.items(), hand))
}

fn hand_of_mask_variable(name: &str) -> Option<Hand> {
	hand_named(name, RIGHT_HAND_MASK_VARIABLE, LEFT_HAND_MASK_VARIABLE)
}

fn hand_of_shove_variable(name: &str) -> Option<Hand> {
	hand_named(name, CAN_SHOVE_PRIMARY_VARIABLE, CAN_SHOVE_SECONDARY_VARIABLE)
}

/// The hand whose variable `name` is, ignoring case.
fn hand_named(
	name: &str,
	primary: &str,
	secondary: &str,
) -> Option<Hand> {
	if name.eq_ignore_ascii_case(primary) {
		Some(Hand::Primary)
	} else if name.eq_ignore_ascii_case(secondary) {
		Some(Hand::Secondary)
	} else {
		None
	}
}
