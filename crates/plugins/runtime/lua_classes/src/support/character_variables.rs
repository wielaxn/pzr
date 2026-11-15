//! The variables of a character the Lua sets and reads, and the `Weapon` variable the hands give (spec timed-actions TA11, TA12; player-inventory
//! PN2).

use pz_actors::logic::weapon_type::{HeldWeapon, WEAPON_VARIABLE, weapon_type};
use pz_actors::{CharacterVariables, HandModel};
use pz_entities::hecs::Entity;
use pz_items::inventory::{Hand, ItemId};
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
pub fn variables_of(
	host: &Host,
	character: Entity,
) -> Result<CharacterVariables, Exception> {
	Ok(host.world()?.part(character).unwrap_or_default())
}

/// What an item contributes to the weapon type.
fn held_weapon(
	host: &Host,
	item: Option<ItemId>,
) -> Result<HeldWeapon, Exception> {
	let Some(item) = item else {
		return Ok(HeldWeapon::default());
	};
	let world = host.world()?;
	Ok(world.items().item(item).weapon().map_or(HeldWeapon::default(), |weapon| HeldWeapon {
		is_weapon: true,
		two_handed: weapon.script.two_handed,
	}))
}

/// Writes the `Weapon` variable for what the primary hand holds: the type, or cleared when it holds no weapon.
fn write_weapon_variable(
	host: &Host,
	character: Entity,
	primary: HeldWeapon,
	in_both_hands: bool,
) -> Result<(), Exception> {
	change_variables(host, character, |variables| match weapon_type(primary, in_both_hands) {
		Some(kind) => variables.set_text(WEAPON_VARIABLE, kind),
		None => variables.clear(WEAPON_VARIABLE),
	})
}

/// `restoreWeaponType` and the hand setters: the weapon type from the real hands.
pub fn restore_weapon_type(
	host: &Host,
	character: Entity,
) -> Result<(), Exception> {
	let inventory = host.world()?.inventory_of(character).map_err(fail)?;
	let (primary, secondary) = {
		let world = host.world()?;
		let items = world.items();
		(items.hand_item(inventory, Hand::Primary), items.hand_item(inventory, Hand::Secondary))
	};
	let held = held_weapon(host, primary)?;
	write_weapon_variable(host, character, held, primary.is_some() && primary == secondary)
}

/// `overrideWeaponType`: the weapon type from the hand models an action shows instead of the hands.
pub fn override_weapon_type(
	host: &Host,
	character: Entity,
	primary: &HandModel,
	secondary: &HandModel,
) -> Result<(), Exception> {
	let item = match primary {
		HandModel::Item(item) => Some(*item),
		HandModel::Empty | HandModel::Named(_) => None,
	};
	let held = held_weapon(host, item)?;
	write_weapon_variable(host, character, held, item.is_some() && primary == secondary)
}
