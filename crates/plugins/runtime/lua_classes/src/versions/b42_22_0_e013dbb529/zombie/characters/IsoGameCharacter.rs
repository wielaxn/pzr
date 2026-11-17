//! The Lua class `zombie.characters.IsoGameCharacter`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};

use crate::support::attached_members::attached_members;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_action_questions::character_action_questions;
use crate::support::character_calls::player;
use crate::support::character_eating_members::eating_members;
use crate::support::character_start_members::character_start_members;
use crate::support::character_variable_members::character_variable_members;
use crate::support::clothing_defense_members::clothing_defense_members;
use crate::support::hand_members::hand_members;
use crate::support::host::{Host, fail};
use crate::support::params::{FLOAT, INT, class, nothing};
use crate::support::path_members::path_members;
use crate::support::recipe_members::recipe_members;
use crate::support::sound::state::EmitterClass;
use crate::support::target::{Square, Target};
use crate::support::timed_action_members::timed_action_members;
use crate::support::trait_members::trait_members;
use crate::support::window_task_members::window_task_members;
use crate::support::worn_members::worn_members;

pub const LONG_NAME: &str = "zombie.characters.IsoGameCharacter";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "IsoGameCharacter", LONG_NAME).parent("IsoObject");
	let b = positions(b);
	let b = carrying(b);
	let b = hand_members(b);
	let b = worn_members(b);
	let b = clothing_defense_members(b);
	let b = attached_members(b);
	let b = skills_and_views(b);
	let b = trait_members(b);
	let b = character_start_members(b);
	let b = timed_action_members(b);
	let b = character_variable_members(b);
	let b = character_action_questions(b);
	let b = recipe_members(b);
	let b = eating_members(b);
	let b = window_task_members(b);
	let b = path_members(b);
	character_emitter(movement(b)).build()
}

fn positions(b: ClassBuilder) -> ClassBuilder {
	b.method("getX", &[], "float", |c| Ok(Return::Float(c.host.position(c.this()?)[0] as f32)))
		.method("getY", &[], "float", |c| Ok(Return::Float(c.host.position(c.this()?)[1] as f32)))
		.method("getZ", &[], "float", |c| Ok(Return::Float(c.host.position(c.this()?)[2] as f32)))
		.method("getCurrentSquare", &[], "IsoGridSquare", current_square)
		.method("getSquare", &[], "IsoGridSquare", current_square)
		.method("setX", &[FLOAT], "void", |c| set_axis(c, 0))
		.method("setY", &[FLOAT], "void", |c| set_axis(c, 1))
		.method("setZ", &[FLOAT], "void", |c| set_axis(c, 2))
}

/// The square the character stands on.
fn current_square(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let [x, y, z] = c.host.position(c.this()?);
	let square = Square {
		x: x.floor() as i32,
		y: y.floor() as i32,
		z: z.floor() as i32,
	};
	let world = c.host.world()?;
	Ok(c.host.object(&world, Target::Square(square)))
}

fn set_axis(
	c: &Ctx<'_, '_>,
	axis: usize,
) -> Result<Return, Exception> {
	let this = c.this()?;
	let mut position = c.host.position(this);
	position[axis] = c.float(0);
	c.host.set_position(this, position);
	nothing()
}

/// Carrying: the inventory and what the hands and back hold.
fn carrying(b: ClassBuilder) -> ClassBuilder {
	b.method("getInventory", &[], "ItemContainer", |c| {
		let world = c.host.world()?;
		let container = world.inventory_of(player(c)?).map_err(fail)?;
		Ok(c.host.object(&world, Target::Container(container)))
	})
	.method("getMaxWeight", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.max_carry_weight(player(c)?).map_err(fail)?))
	})
	.method("getWeightMod", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.weight_modifier(player(c)?).map_err(fail)?))
	})
	.method("getInventoryWeight", &[], "float", |c| {
		let world = c.host.world()?;
		let inventory = world.inventory_of(player(c)?).map_err(fail)?;
		Ok(Return::Float(world.items().carried_weight(inventory)))
	})
	.method("isOverEncumbered", &[], "boolean", |c| {
		let world = c.host.world()?;
		let inventory = world.inventory_of(player(c)?).map_err(fail)?;
		Ok(Return::Bool(world.items().is_over_encumbered(inventory)))
	})
	.method("setClothingItem_Back", &[class("InventoryItem")], "void", |c| {
		let (handle, item) = (player(c)?, c.item_arg(0)?);
		let mut world = c.host.world_mut()?;
		let inventory = world.inventory_of(handle).map_err(fail)?;
		world.items_mut().wear_on_back(inventory, Some(item));
		nothing()
	})
}

/// The antibiotic strength working in a character no rule has dosed: none.
const NO_ANTIBIOTIC_POWER: f32 = 0.0;

/// The objects a character hands out, and its skills.
fn skills_and_views(b: ClassBuilder) -> ClassBuilder {
	b.method("getStats", &[], "Stats", |c| view(c, Target::Stats))
		.method("getMoodles", &[], "Moodles", |c| view(c, Target::Moodles))
		.method("getXp", &[], "XP", |c| view(c, Target::Experience))
		.method("getCharacterTraits", &[], "CharacterTraits", |c| view(c, Target::Traits))
		.method("getDescriptor", &[], "SurvivorDesc", |c| view(c, Target::Descriptor))
		.method("getBodyDamage", &[], "BodyDamage", |c| view(c, Target::BodyDamage))
		// pzr:dev D1230 the antibiotic strength working in a character reads 0: no rule gives a dose of antibiotics a strength yet
		.method("getReduceInfectionPower", &[], "float", |c| {
			player(c)?;
			Ok(Return::Float(NO_ANTIBIOTIC_POWER))
		})
		.method("getNutrition", &[], "Nutrition", |c| view(c, Target::Nutrition))
		.method("getFitness", &[], "Fitness", |c| view(c, Target::Fitness))
		.method("getPerkLevel", &[class("Perk")], "int", |c| {
			let world = c.host.world()?;
			let level = world.perk_level(player(c)?, c.perk_arg(0)?).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.method("setPerkLevelDebug", &[class("Perk"), INT], "void", |c| {
			let (handle, perk) = (player(c)?, c.perk_arg(0)?);
			let level = c.int(1).clamp(0, i64::from(u8::MAX)) as u8;
			c.host.world_mut()?.set_perk_level_debug(handle, perk, level).map_err(fail)?;
			nothing()
		})
}

fn view(
	c: &Ctx<'_, '_>,
	make: fn(pz_entities::hecs::Entity) -> Target,
) -> Result<Return, Exception> {
	let target = make(player(c)?);
	let world = c.host.world()?;
	Ok(c.host.object(&world, target))
}

/// Walking and running: the speed variables and the gear that sets them (spec movement-combat V1 to V12).
fn movement(b: ClassBuilder) -> ClassBuilder {
	b.method("calculateBaseSpeed", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.calculate_base_speed(player(c)?).map_err(fail)?))
	})
	.method("getVariableFloat", &[ParamType::Text, FLOAT], "float", |c| {
		let world = c.host.world()?;
		let variables = world.movement(player(c)?).map_err(fail)?.variables;
		let value = match c.text(0)? {
			"WalkSpeed" => variables.walk,
			"RunSpeed" => variables.run,
			"WalkInjury" => variables.walk_injury,
			"IdleSpeed" => variables.idle,
			_ => c.float32(1),
		};
		Ok(Return::Float(value))
	})
	.method("getRunSpeedModifier", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(world.movement(player(c)?).map_err(fail)?.gear.shoe))
	})
	.method("updateSpeedModifiers", &[], "void", |c| {
		let handle = player(c)?;
		c.host.world_mut()?.update_speed_modifiers(handle).map_err(fail)?;
		nothing()
	})
}

/// `getEmitter`: the emitter that follows the character.
fn character_emitter(b: ClassBuilder) -> ClassBuilder {
	b.method("getEmitter", &[], "CharacterSoundEmitter", |c| {
		let owner = c.this()?;
		let slot = c.host.sound().emitter_of(owner, EmitterClass::Character);
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::SoundEmitter(slot)))
	})
}
