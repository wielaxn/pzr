//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use pz_actors::traits::TraitSet;
use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_sim::AttackTarget;
use pz_sim::character::CharacterSpec;

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::target::Target;

const FLOAT: ParamType = ParamType::Float;
const INT: ParamType = ParamType::Int;
const BOOLEAN: ParamType = ParamType::Boolean;

fn class(name: &str) -> ParamType {
	ParamType::Class(name.to_owned())
}

/// The character the call was made on, when it is an entity of the world.
fn player(ctx: &Ctx<'_, '_>) -> Result<pz_entities::Handle, Exception> {
	match ctx.this()? {
		Target::Player(handle) => Ok(handle),
		_ => Err(fail("this character is not in the world")),
	}
}

fn nothing() -> Result<Return, Exception> {
	Ok(Return::Void)
}

/// The classes of this file.
pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![
		game_character(host),
		player_class(host),
		zombie_class(host),
		stats(host),
		moodles(host),
		experience(host),
		trait_list(host),
		descriptor(host),
		body_damage(host),
		body_part(host),
	]
}

fn game_character(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(
		host,
		"IsoGameCharacter",
		"zombie.characters.IsoGameCharacter",
	);
	let b = positions(b);
	let b = carrying(b);
	let b = skills_and_views(b);
	movement(b).build()
}

fn positions(b: ClassBuilder) -> ClassBuilder {
	b.method("getX", &[], "float", |c| {
		Ok(Return::Float(c.host.position(c.this()?)[0] as f32))
	})
	.method("getY", &[], "float", |c| {
		Ok(Return::Float(c.host.position(c.this()?)[1] as f32))
	})
	.method("getZ", &[], "float", |c| {
		Ok(Return::Float(c.host.position(c.this()?)[2] as f32))
	})
	.method("setX", &[FLOAT], "void", |c| set_axis(c, 0))
	.method("setY", &[FLOAT], "void", |c| set_axis(c, 1))
	.method("setZ", &[FLOAT], "void", |c| set_axis(c, 2))
}

fn set_axis(c: &Ctx<'_, '_>, axis: usize) -> Result<Return, Exception> {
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
		Ok(Return::Float(
			world.max_carry_weight(player(c)?).map_err(fail)?,
		))
	})
	.method("getWeightMod", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(
			world.weight_modifier(player(c)?).map_err(fail)?,
		))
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
	.method(
		"setPrimaryHandItem",
		&[class("InventoryItem")],
		"void",
		|c| {
			let (handle, item) = (player(c)?, c.item_arg(0)?);
			let mut world = c.host.world_mut()?;
			let inventory = world.inventory_of(handle).map_err(fail)?;
			world.items_mut().set_primary_hand(inventory, Some(item));
			nothing()
		},
	)
	.method(
		"setSecondaryHandItem",
		&[class("InventoryItem")],
		"void",
		|c| {
			let (handle, item) = (player(c)?, c.item_arg(0)?);
			let mut world = c.host.world_mut()?;
			let inventory = world.inventory_of(handle).map_err(fail)?;
			world.items_mut().set_secondary_hand(inventory, Some(item));
			nothing()
		},
	)
	.method(
		"setClothingItem_Back",
		&[class("InventoryItem")],
		"void",
		|c| {
			let (handle, item) = (player(c)?, c.item_arg(0)?);
			let mut world = c.host.world_mut()?;
			let inventory = world.inventory_of(handle).map_err(fail)?;
			world.items_mut().wear_on_back(inventory, Some(item));
			nothing()
		},
	)
	.method(
		"setWornItem",
		&[class("ItemBodyLocation"), class("InventoryItem")],
		"void",
		|c| {
			let Some(Target::Location(at)) = c.target_arg(0)? else {
				return Err(fail("not a body location"));
			};
			let (handle, item) = (player(c)?, c.item_arg(1)?);
			let location = c.host.location_name(at);
			c.host
				.world_mut()?
				.wear_item(handle, &location, item)
				.map_err(fail)?;
			nothing()
		},
	)
}

/// The objects a character hands out, and its skills.
fn skills_and_views(b: ClassBuilder) -> ClassBuilder {
	b.method("getStats", &[], "Stats", |c| view(c, Target::Stats))
		.method("getMoodles", &[], "Moodles", |c| view(c, Target::Moodles))
		.method("getXp", &[], "XP", |c| view(c, Target::Experience))
		.method("getCharacterTraits", &[], "CharacterTraits", |c| {
			view(c, Target::Traits)
		})
		.method("getDescriptor", &[], "SurvivorDesc", |c| {
			view(c, Target::Descriptor)
		})
		.method("getBodyDamage", &[], "BodyDamage", |c| {
			view(c, Target::BodyDamage)
		})
		.method("getPerkLevel", &[class("Perk")], "int", |c| {
			let world = c.host.world()?;
			let level = world.perk_level(player(c)?, c.perk_arg(0)?).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.method("setPerkLevelDebug", &[class("Perk"), INT], "void", |c| {
			let (handle, perk) = (player(c)?, c.perk_arg(0)?);
			let level = c.int(1).clamp(0, i64::from(u8::MAX)) as u8;
			c.host
				.world_mut()?
				.set_perk_level_debug(handle, perk, level)
				.map_err(fail)?;
			nothing()
		})
}

fn view(c: &Ctx<'_, '_>, make: fn(pz_entities::Handle) -> Target) -> Result<Return, Exception> {
	let target = make(player(c)?);
	let world = c.host.world()?;
	Ok(c.host.object(&world, target))
}

/// Walking and running: the speed variables and the gear that sets them (spec movement-combat V1 to V12).
fn movement(b: ClassBuilder) -> ClassBuilder {
	b.method("calculateBaseSpeed", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(
			world.calculate_base_speed(player(c)?).map_err(fail)?,
		))
	})
	.method(
		"getVariableFloat",
		&[ParamType::Text, FLOAT],
		"float",
		|c| {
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
		},
	)
	.method("getRunSpeedModifier", &[], "float", |c| {
		let world = c.host.world()?;
		Ok(Return::Float(
			world.movement(player(c)?).map_err(fail)?.gear.shoe,
		))
	})
	.method("updateSpeedModifiers", &[], "void", |c| {
		let handle = player(c)?;
		c.host
			.world_mut()?
			.update_speed_modifiers(handle)
			.map_err(fail)?;
		nothing()
	})
}

fn player_class(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoPlayer", "zombie.characters.IsoPlayer")
		.parent("IsoGameCharacter")
		.constructor(
			&[class("IsoCell"), class("SurvivorDesc"), INT, INT, INT],
			create_player,
		)
		.method("update", &[], "void", |c| {
			let handle = player(c)?;
			c.host.world_mut()?.update_character(handle).map_err(fail)?;
			nothing()
		})
		.method("getWeaponLevel", &[], "int", |c| {
			let world = c.host.world()?;
			let level = world.weapon_level(player(c)?).map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.method(
			"calculateCritChance",
			&[class("IsoGameCharacter")],
			"int",
			|c| {
				let attacker = player(c)?;
				let distance = distance_between(c.host, c.this()?, c.character_arg(0)?);
				let world = c.host.world()?;
				let target = AttackTarget {
					distance_tiles: distance as f32,
				};
				let chance = world.critical_chance(attacker, target).map_err(fail)?;
				Ok(Return::Int(i64::from(chance)))
			},
		)
		.build()
}

/// `IsoPlayer.new(cell, descriptor, x, y, z)`: a new character standing on that square, in a room when the square is.
fn create_player(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let (x, y, z) = (c.int32(2), c.int32(3), c.int32(4));
	let spec = CharacterSpec {
		in_room: c.host.cell().is_in_room(x, y),
		..CharacterSpec::default()
	};
	let mut world = c.host.world_mut()?;
	let handle = world.spawn_character(spec);
	let target = Target::Player(handle);
	c.host
		.set_position(target, [f64::from(x), f64::from(y), f64::from(z)]);
	Ok(c.host.object(&world, target))
}

fn distance_between(host: &Host, from: Target, to: Target) -> f64 {
	let (a, b) = (host.position(from), host.position(to));
	(a[0] - b[0]).hypot(a[1] - b[1])
}

fn zombie_class(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "IsoZombie", "zombie.characters.IsoZombie")
		.parent("IsoGameCharacter")
		.constructor(&[class("IsoCell")], |c| {
			let target = Target::Zombie(c.host.next_zombie());
			let world = c.host.world()?;
			Ok(c.host.object(&world, target))
		})
		.build()
}

fn stats(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Stats", "zombie.characters.Stats")
		.method("get", &[class("CharacterStat")], "float", |c| {
			let world = c.host.world()?;
			let value = world
				.stat(c.this_character()?, c.stat_arg(0)?)
				.map_err(fail)?;
			Ok(Return::Float(value))
		})
		.method("set", &[class("CharacterStat"), FLOAT], "boolean", |c| {
			let (handle, stat) = (c.this_character()?, c.stat_arg(0)?);
			c.host
				.world_mut()?
				.set_stat(handle, stat, c.float(1))
				.map_err(fail)?;
			Ok(Return::Bool(true))
		})
		.build()
}

fn moodles(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "Moodles", "zombie.characters.Moodles.Moodles")
		.method("getMoodleLevel", &[class("MoodleType")], "int", |c| {
			let world = c.host.world()?;
			let level = world
				.moodle_level(c.this_character()?, c.moodle_arg(0)?)
				.map_err(fail)?;
			Ok(Return::Int(i64::from(level)))
		})
		.build()
}

fn experience(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "XP", "zombie.characters.IsoGameCharacter$XP")
		.method("getXP", &[class("Perk")], "float", |c| {
			let world = c.host.world()?;
			let points = world
				.experience_points(c.this_character()?, c.perk_arg(0)?)
				.map_err(fail)?;
			Ok(Return::Float(points))
		})
		.method(
			"AddXP",
			&[class("Perk"), FLOAT, BOOLEAN, BOOLEAN, BOOLEAN],
			"void",
			|c| {
				let (handle, perk) = (c.this_character()?, c.perk_arg(0)?);
				// The fourth argument decides whether the profession, traits and sandbox multipliers apply (spec X1, X2).
				c.host
					.world_mut()?
					.add_experience(handle, perk, c.float32(1), c.bool(3))
					.map_err(fail)?;
				nothing()
			},
		)
		.build()
}

fn trait_list(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"CharacterTraits",
		"zombie.characters.traits.CharacterTraits",
	)
	.method("add", &[class("CharacterTrait")], "void", |c| {
		let handle = c.this_character()?;
		let which = c
			.enum_value_arg(0)?
			.character_trait()
			.ok_or_else(|| fail("not a CharacterTrait"))?;
		c.host.world_mut()?.add_trait(handle, which).map_err(fail)?;
		nothing()
	})
	.method("get", &[class("CharacterTrait")], "boolean", |c| {
		let which = c
			.enum_value_arg(0)?
			.character_trait()
			.ok_or_else(|| fail("not a CharacterTrait"))?;
		let world = c.host.world()?;
		let traits = world
			.entities()
			.get_by_handle::<TraitSet>(c.this_character()?)
			.map_err(fail)?;
		Ok(Return::Bool(traits.has(which)))
	})
	.build()
}

fn descriptor(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "SurvivorDesc", "zombie.characters.SurvivorDesc")
		.method(
			"setProfessionSkills",
			&[class("CharacterProfessionDefinition")],
			"void",
			|c| {
				let handle = c.this_character()?;
				let Some(Target::Profession(at)) = c.target_arg(0)? else {
					return Err(fail("not a profession definition"));
				};
				let boosts = c.host.professions()[at as usize].boosts.clone();
				c.host
					.world_mut()?
					.choose_profession(handle, boosts)
					.map_err(fail)?;
				nothing()
			},
		)
		.build()
}

fn body_damage(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"BodyDamage",
		"zombie.characters.BodyDamage.BodyDamage",
	)
	.method("getBodyPart", &[class("BodyPartType")], "BodyPart", |c| {
		let part = c
			.enum_value_arg(0)?
			.body_part()
			.ok_or_else(|| fail("not a BodyPartType"))?;
		let target = Target::BodyPart(c.this_character()?, part);
		let world = c.host.world()?;
		Ok(c.host.object(&world, target))
	})
	.build()
}

/// The setters of one body part's injuries.
fn body_part(host: &Rc<Host>) -> ClassDef {
	let mut b = ClassBuilder::new(host, "BodyPart", "zombie.characters.BodyDamage.BodyPart");
	for (name, field) in NUMBER_SETTERS {
		b = b.method(name, &[FLOAT], "void", move |c| {
			let (handle, part) = body_part_of(c)?;
			let mut world = c.host.world_mut()?;
			field(
				world.injuries_mut(handle).map_err(fail)?.part_mut(part),
				c.float32(0),
			);
			nothing()
		});
	}
	for (name, field) in FLAG_SETTERS {
		b = b.method(name, &[BOOLEAN], "void", move |c| {
			let (handle, part) = body_part_of(c)?;
			let mut world = c.host.world_mut()?;
			field(
				world.injuries_mut(handle).map_err(fail)?.part_mut(part),
				c.bool(0),
			);
			nothing()
		});
	}
	// Bandaging and a bullet take more arguments (how long the bandage lasts and of what kind, how deep the bullet
	// sits); the movement rules read only whether the part is bandaged or holds a bullet (spec movement-combat V6).
	b.method(
		"setBandaged",
		&[BOOLEAN, FLOAT, BOOLEAN, ParamType::Text],
		"void",
		|c| {
			let (handle, part) = body_part_of(c)?;
			let mut world = c.host.world_mut()?;
			world
				.injuries_mut(handle)
				.map_err(fail)?
				.part_mut(part)
				.bandaged = c.bool(0);
			nothing()
		},
	)
	.method("setHaveBullet", &[BOOLEAN, INT], "void", |c| {
		let (handle, part) = body_part_of(c)?;
		let mut world = c.host.world_mut()?;
		world
			.injuries_mut(handle)
			.map_err(fail)?
			.part_mut(part)
			.has_bullet = c.bool(0);
		nothing()
	})
	.method("setSplint", &[BOOLEAN, FLOAT], "void", |c| {
		let (handle, part) = body_part_of(c)?;
		let mut world = c.host.world_mut()?;
		let injury = world.injuries_mut(handle).map_err(fail)?.part_mut(part);
		injury.splinted = c.bool(0);
		injury.splint_factor = c.float32(1);
		nothing()
	})
	.build()
}

fn body_part_of(
	c: &Ctx<'_, '_>,
) -> Result<(pz_entities::Handle, pz_actors::body_parts::BodyPart), Exception> {
	match c.this()? {
		Target::BodyPart(handle, part) => Ok((handle, part)),
		_ => Err(fail("not a body part")),
	}
}

type NumberField = fn(&mut pz_actors::body_parts::PartInjury, f32);
type FlagField = fn(&mut pz_actors::body_parts::PartInjury, bool);

const NUMBER_SETTERS: [(&str, NumberField); 8] = [
	("setScratchTime", |i, v| i.scratch_time = v),
	("setCutTime", |i, v| i.cut_time = v),
	("setBurnTime", |i, v| i.burn_time = v),
	("setDeepWoundTime", |i, v| i.deep_wound_time = v),
	("setBiteTime", |i, v| i.bite_time = v),
	("setFractureTime", |i, v| i.fracture_time = v),
	("setStitchTime", |i, v| i.stitch_time = v),
	("setAdditionalPain", |i, v| i.additional_pain = v),
];

const FLAG_SETTERS: [(&str, FlagField); 2] = [
	("setDeepWounded", |i, v| i.deep_wounded = v),
	("setHaveGlass", |i, v| i.has_glass = v),
];
