//! The weapon level, the critical chance and the jam check of a character (spec movement-combat C2, C3, F1, F3).

use pz_core::WorldRng;
use pz_items::inventory::{ItemId, ItemStore};
use pz_items::weapon::WeaponScript;

use crate::ecs::calls::error::CharacterCallError;
use crate::ecs::components::character::Inventory;
use crate::ecs::components::skills::Skills;
use crate::ecs::resources::options::SimOptions;
use crate::logic::combat::CombatConfig;
use crate::logic::combat::critical::{
	MeleeCritInputs, melee_critical_chance, ranged_critical_chance,
};
use crate::logic::combat::jam::{JamInputs, jam_probability};
use crate::logic::combat::weapon_skills::{perk_of_weapon_skill, weapon_level};
use crate::logic::moodles::{MoodleType, Moodles};
use crate::logic::perks::Perk;

/// What a critical-chance question asks about its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackTarget {
	/// How far the target stands from the attacker, in tiles. Melee ignores it (C3); a ranged weapon reads it.
	pub distance_tiles: f32,
}

/// The parts of the character a weapon question reads.
#[derive(Clone, Copy)]
pub struct Fighter<'a> {
	pub skills: &'a Skills,
	pub moodles: &'a Moodles,
	pub inventory: Inventory,
}

/// The weapon numbers of an item.
fn weapon_script(
	items: &ItemStore,
	item: ItemId,
) -> Result<WeaponScript, CharacterCallError> {
	items.item(item).weapon().map(|weapon| weapon.script).ok_or(CharacterCallError::NotAWeapon)
}

/// The weapon in the character's primary hand.
fn held_weapon(
	items: &ItemStore,
	fighter: &Fighter<'_>,
) -> Result<ItemId, CharacterCallError> {
	let item =
		items.primary_hand(fighter.inventory.container).ok_or(CharacterCallError::NoWeapon)?;
	weapon_script(items, item)?;
	Ok(item)
}

/// The level a firearm reads whatever the Aiming skill (measured, player-danger P1.2: a pistol reads 0 at every level).
const FIREARM_WEAPON_LEVEL: u8 = 0;

/// `getWeaponLevel`: the level the character reads for the weapon in the primary hand (C2 item 2).
pub fn held_weapon_level(
	items: &ItemStore,
	fighter: &Fighter<'_>,
) -> Result<u8, CharacterCallError> {
	let script = weapon_script(items, held_weapon(items, fighter)?)?;
	if script.ranged {
		return Ok(FIREARM_WEAPON_LEVEL);
	}
	let skill = fighter.skills.level(perk_of_weapon_skill(script.skill));
	Ok(weapon_level(script.skill, skill))
}

/// `calculateCritChance`: the critical chance, in percent, of a fresh swing or shot with the weapon in the primary hand (C3, F3). A
/// ranged weapon follows the firearm terms and reads the target's distance.
pub fn critical_chance(
	items: &ItemStore,
	config: &CombatConfig,
	options: &SimOptions,
	fighter: &Fighter<'_>,
	target: AttackTarget,
) -> Result<i32, CharacterCallError> {
	let item = held_weapon(items, fighter)?;
	let script = weapon_script(items, item)?;
	if script.ranged {
		return Ok(ranged_critical_chance(script.critical_chance, target.distance_tiles, config));
	}
	let both_hands = items.secondary_hand(fighter.inventory.container) == Some(item);
	let level_of = |moodle| fighter.moodles.level(moodle);
	Ok(melee_critical_chance(&MeleeCritInputs {
		script_chance: script.critical_chance,
		two_handed: script.two_handed,
		held_in_both_hands: both_hands,
		always_knockdown: script.always_knockdown,
		skill_level: fighter.skills.level(perk_of_weapon_skill(script.skill)),
		endurance_level: level_of(MoodleType::Endurance),
		heavy_load_level: level_of(MoodleType::HeavyLoad),
		panic_level: level_of(MoodleType::Panic),
		toughness: options.zombie_toughness,
	}))
}

/// `checkJam`: one jam check of a firearm held by the character. A draw below the chance jams the weapon; the result is whether it
/// jammed (F1).
pub fn check_jam(
	items: &mut ItemStore,
	options: &SimOptions,
	rng: &mut WorldRng,
	fighter: &Fighter<'_>,
	weapon: ItemId,
	racking: bool,
) -> Result<bool, CharacterCallError> {
	let script = weapon_script(items, weapon)?;
	let condition = *items.item(weapon).condition();
	let probability = jam_probability(&JamInputs {
		script_chance: script.jam_chance,
		sandbox_multiplier: options.firearm_jam_multiplier,
		condition: condition.current(),
		condition_max: condition.max(),
		racking,
		ejects_by_hand: false,
		aiming_level: fighter.skills.level(Perk::Aiming),
		strength_level: fighter.skills.level(Perk::Strength),
	});
	let jams = rng.chance(f64::from(probability));
	if jams && let Some(state) = items.item_mut(weapon).weapon_mut() {
		state.jammed = true;
	}
	Ok(jams)
}
