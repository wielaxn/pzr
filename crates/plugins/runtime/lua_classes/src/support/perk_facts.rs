//! What the Lua side tells about each skill that the simulation does not need: the key of its display name, its number in the game's own
//! enumeration of skills, and the members of the table `Perks` that are no skill of the list.
//!
//! Measured on the stock client (oracle probe `tests/oracle/ui/skills_tab/skills_body.lua`, run `skillsA`); the keys are those of `spec/data/perks.tsv`.

use pz_actors::perks::Perk;
use pz_lua::{Lua, LuaError, Return, Value};

use super::enums::{EnumClass, EnumValue};
use super::host::Host;

/// The Lua facts of one skill.
pub struct PerkFact {
	/// The id the table `Perks` names the skill by.
	pub id: &'static str,
	/// The translation key of the skill's display name.
	pub name_key: &'static str,
	/// The skill's number in the game's enumeration (`index()`).
	pub index: i64,
}

const fn fact(
	id: &'static str,
	name_key: &'static str,
	index: i64,
) -> PerkFact {
	PerkFact {
		id,
		name_key,
		index,
	}
}

/// The facts of the 42 skills, in the order of the perk list.
pub const PERK_FACTS: [PerkFact; 42] = [
	fact("Combat", "IGUI_perks_CombatMelee", 34),
	fact("Axe", "IGUI_perks_Axe", 8),
	fact("Blunt", "IGUI_perks_Blunt", 7),
	fact("SmallBlunt", "IGUI_perks_SmallBlunt", 33),
	fact("LongBlade", "IGUI_perks_LongBlade", 32),
	fact("SmallBlade", "IGUI_perks_SmallBlade", 31),
	fact("Spear", "IGUI_perks_Spear", 29),
	fact("Maintenance", "IGUI_perks_Maintenance", 30),
	fact("Firearm", "IGUI_perks_CombatFirearms", 21),
	fact("Aiming", "IGUI_perks_Aiming", 14),
	fact("Reloading", "IGUI_perks_Reloading", 15),
	fact("Crafting", "IGUI_perks_Crafting", 4),
	fact("Woodwork", "IGUI_perks_Carpentry", 13),
	fact("Carving", "IGUI_perks_Carving", 41),
	fact("Cooking", "IGUI_perks_Cooking", 2),
	fact("Electricity", "IGUI_perks_Electricity", 24),
	fact("Doctor", "IGUI_perks_Doctor", 23),
	fact("Glassmaking", "IGUI_perks_Glassmaking", 43),
	fact("FlintKnapping", "IGUI_perks_FlintKnapping", 38),
	fact("Masonry", "IGUI_perks_Masonry", 39),
	fact("Blacksmith", "IGUI_perks_Blacksmith", 25),
	fact("Mechanics", "IGUI_perks_Mechanics", 28),
	fact("Pottery", "IGUI_perks_Pottery", 40),
	fact("Tailoring", "IGUI_perks_Tailoring", 35),
	fact("MetalWelding", "IGUI_perks_MetalWelding", 26),
	fact("Survivalist", "IGUI_perks_Survivalist", 17),
	fact("Fishing", "IGUI_perks_Fishing", 18),
	fact("PlantScavenging", "IGUI_perks_Foraging", 22),
	fact("Tracking", "IGUI_perks_Tracking", 36),
	fact("Trapping", "IGUI_perks_Trapping", 19),
	fact("PhysicalCategory", "IGUI_perks_PhysicalCategory", 45),
	fact("Fitness", "IGUI_perks_Fitness", 5),
	fact("Strength", "IGUI_perks_Strength", 6),
	fact("Agility", "IGUI_perks_Agility", 1),
	fact("Lightfoot", "IGUI_perks_Lightfooted", 9),
	fact("Nimble", "IGUI_perks_Nimble", 10),
	fact("Sprinting", "IGUI_perks_Sprinting", 11),
	fact("Sneak", "IGUI_perks_Sneaking", 12),
	fact("FarmingCategory", "IGUI_perks_FarmingCategory", 44),
	fact("Farming", "IGUI_perks_Farming", 16),
	fact("Husbandry", "IGUI_perks_Husbandry", 37),
	fact("Butchering", "IGUI_perks_Butchering", 42),
];

/// The member of `Perks` that a skill without a group names as its group (`getParent`).
pub const NO_GROUP: &str = "None";

/// The members of the table `Perks` that are no skill of the list, with their numbers in the game's enumeration.
pub const OTHER_MEMBERS: [(&str, i64); 5] =
	[("None", 0), ("Melee", 3), ("Passiv", 20), ("Melting", 27), ("MAX", 46)];

/// The facts of a skill.
pub fn fact_of(perk: Perk) -> &'static PerkFact {
	&PERK_FACTS[perk.index()]
}

/// The number of a `Perks` member in the game's enumeration.
pub fn index_of(value: EnumValue) -> Option<i64> {
	if let Some(perk) = value.perk() {
		return Some(fact_of(perk).index);
	}
	let other = usize::from(value.ordinal).checked_sub(PERK_FACTS.len())?;
	OTHER_MEMBERS.get(other).map(|(_, index)| *index)
}

/// The `Perks` member with this number in the game's enumeration.
pub fn member_with_index(index: i64) -> Option<EnumValue> {
	let name = PERK_FACTS
		.iter()
		.map(|fact| (fact.id, fact.index))
		.chain(OTHER_MEMBERS)
		.find(|(_, number)| *number == index)
		.map(|(name, _)| name)?;
	EnumValue::named(EnumClass::Perk, name)
}

/// The object the table `Perks` holds under a member name.
pub fn member_object(
	lua: &Lua,
	name: &str,
) -> Option<Value> {
	let Ok(Value::Table(table)) = lua.globals().get_str("Perks") else {
		return None;
	};
	table.get_str(name).ok().filter(|value| !value.is_nil())
}

/// Fills the field `PerkFactory.PerkList` with the 42 skills in list order.
// pzr:dev D1020 the perk list is made at install from fixed data; the stock fills it when its start-up calls `init`
pub fn install_perk_list(
	lua: &Lua,
	host: &Host,
) -> Result<(), LuaError> {
	let Value::Table(factory) = lua.globals().get_str("PerkFactory")? else {
		return Ok(());
	};
	let skills: Vec<Value> =
		PERK_FACTS.iter().filter_map(|fact| member_object(lua, fact.id)).collect();
	let Return::Object {
		bits,
		class,
	} = host.client().lists.make("ArrayList", skills)
	else {
		return Ok(());
	};
	factory.set_str("PerkList", &lua.make_object(bits, &class)?)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_facts_follow_the_perk_list_order() {
		let ids: Vec<&str> = Perk::all().map(Perk::id).collect();
		let fact_ids: Vec<&str> = PERK_FACTS.iter().map(|fact| fact.id).collect();
		assert_eq!(ids, fact_ids);
	}

	#[test]
	fn the_numbers_of_the_enumeration_are_all_different_and_run_from_0_to_46() {
		let mut numbers: Vec<i64> = PERK_FACTS
			.iter()
			.map(|fact| fact.index)
			.chain(OTHER_MEMBERS.iter().map(|(_, index)| *index))
			.collect();
		numbers.sort_unstable();
		assert_eq!(numbers, (0..=46).collect::<Vec<i64>>());
	}

	#[test]
	fn a_number_finds_its_member() {
		assert_eq!(member_with_index(13).map(EnumValue::name).as_deref(), Some("Woodwork"));
		assert_eq!(member_with_index(20).map(EnumValue::name).as_deref(), Some("Passiv"));
		assert_eq!(member_with_index(47), None);
	}

	#[test]
	fn only_fitness_and_strength_are_passive() {
		let passive: Vec<&str> =
			Perk::all().filter(|perk| perk.is_passive()).map(Perk::id).collect();
		assert_eq!(passive, ["Fitness", "Strength"]);
	}
}
