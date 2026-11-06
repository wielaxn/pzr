//! Combat of a world's characters: the live combat configuration, the critical chance, the weapon level and the jam
//! check (spec `sim/movement-combat.md`, C1, C3, F1, F3).

use pz_actors::combat::CombatConfig;
use pz_actors::combat::critical::{MeleeCritInputs, melee_critical_chance, ranged_critical_chance};
use pz_actors::combat::jam::{JamInputs, jam_probability};
use pz_actors::combat::weapon_skills::{perk_of_weapon_skill, weapon_level};
use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_entities::Handle;
use pz_items::inventory::ItemId;
use pz_items::weapon::WeaponScript;

use super::World;
use crate::error::SimError;

/// What a critical-chance question asks about its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackTarget {
	/// How far the target stands from the attacker, in tiles. Melee ignores it (C3); a ranged weapon reads it.
	pub distance_tiles: f32,
}

impl World {
	/// The combat configuration. The rules read it every time they run, so a change is seen by the next swing (C1).
	pub fn combat_config(&self) -> &CombatConfig {
		&self.state.combat_config
	}

	/// The combat configuration, to retune it (`getCombatConfig():set`).
	pub fn combat_config_mut(&mut self) -> &mut CombatConfig {
		&mut self.state.combat_config
	}

	/// The weapon numbers of an item.
	fn weapon_script(&self, item: ItemId) -> Result<WeaponScript, SimError> {
		self.state
			.items
			.item(item)
			.weapon()
			.map(|weapon| weapon.script)
			.ok_or(SimError::NotAWeapon)
	}

	/// The weapon in the character's primary hand.
	fn held_weapon(&self, handle: Handle) -> Result<ItemId, SimError> {
		let inventory = self.inventory_of(handle)?;
		let item = self
			.state
			.items
			.primary_hand(inventory)
			.ok_or(SimError::NoWeapon)?;
		self.weapon_script(item)?;
		Ok(item)
	}

	/// `getWeaponLevel`: the level the character reads for the weapon in the primary hand (C2 item 2).
	pub fn weapon_level(&self, handle: Handle) -> Result<u8, SimError> {
		let script = self.weapon_script(self.held_weapon(handle)?)?;
		let skill = self.perk_level(handle, perk_of_weapon_skill(script.skill))?;
		Ok(weapon_level(script.skill, skill))
	}

	/// `calculateCritChance`: the critical chance, in percent, of a fresh swing or shot with the weapon in the
	/// primary hand (C3, F3). A ranged weapon follows the firearm terms and reads the target's distance.
	pub fn critical_chance(&self, handle: Handle, target: AttackTarget) -> Result<i32, SimError> {
		let item = self.held_weapon(handle)?;
		let script = self.weapon_script(item)?;
		if script.ranged {
			return Ok(ranged_critical_chance(
				script.critical_chance,
				target.distance_tiles,
				&self.state.combat_config,
			));
		}
		let inventory = self.inventory_of(handle)?;
		let both_hands = self.state.items.secondary_hand(inventory) == Some(item);
		let level_of = |moodle| self.moodle_level(handle, moodle);
		Ok(melee_critical_chance(&MeleeCritInputs {
			script_chance: script.critical_chance,
			two_handed: script.two_handed,
			held_in_both_hands: both_hands,
			always_knockdown: script.always_knockdown,
			skill_level: self.perk_level(handle, perk_of_weapon_skill(script.skill))?,
			endurance_level: level_of(MoodleType::Endurance)?,
			heavy_load_level: level_of(MoodleType::HeavyLoad)?,
			panic_level: level_of(MoodleType::Panic)?,
			toughness: self.state.options.zombie_toughness,
		}))
	}

	/// `checkJam`: one jam check of a firearm held by the character. A draw below the chance jams the weapon; the
	/// result is whether it jammed (F1).
	pub fn check_jam(
		&mut self,
		handle: Handle,
		weapon: ItemId,
		racking: bool,
	) -> Result<bool, SimError> {
		let script = self.weapon_script(weapon)?;
		let condition = *self.state.items.item(weapon).condition();
		let probability = jam_probability(&JamInputs {
			script_chance: script.jam_chance,
			sandbox_multiplier: self.state.options.firearm_jam_multiplier,
			condition: condition.current(),
			condition_max: condition.max(),
			racking,
			ejects_by_hand: false,
			aiming_level: self.perk_level(handle, Perk::Aiming)?,
			strength_level: self.perk_level(handle, Perk::Strength)?,
		});
		let jams = self.state.rng.chance(f64::from(probability));
		if jams && let Some(state) = self.state.items.item_mut(weapon).weapon_mut() {
			state.jammed = true;
		}
		Ok(jams)
	}
}
