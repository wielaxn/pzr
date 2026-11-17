//! The Lua class `zombie.characters.SurvivorDesc`.
//!
//! Characters and the objects they hand out: `IsoPlayer`, `IsoZombie` (a stand-in that only has a position), the
//! statistics, moodles, experience, trait list, descriptor and body damage of a character.
//!
//! The behaviour is the world's (`pz-sim`): these methods turn Lua arguments into world calls and back. The names are
//! the Lua API's; what each rule does is in the sim specs (`spec/sim/body-skills.md`, `spec/sim/movement-combat.md`).

use std::rc::Rc;

use std::cell::RefCell;

use pz_actors::Skills;
use pz_actors::experience::ProfessionBoosts;
use pz_lua::{ClassDef, Exception, Return, Value};

use crate::classes::java::lang::integer::integer_value;
use crate::classes::zombie::core::skinnedmodel::visual::human_visual::CLASS_NAME as HUMAN_VISUAL_CLASS;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::ClientState;
use crate::support::client::colour_objects::{IMMUTABLE_COLOR_CLASS, colour_value};
use crate::support::client::state_class::object;
use crate::support::client::survivor_members::with_survivor_members;
use crate::support::host::{Host, fail};
use crate::support::params::{class, nothing};
use crate::support::perk_facts::member_object;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.SurvivorDesc";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let builder = ClassBuilder::new(host, "SurvivorDesc", LONG_NAME);
	with_survivor_members(builder)
		.method("setProfessionSkills", &[class("CharacterProfessionDefinition")], "void", |c| {
			let Some(Target::Profession(at)) = c.target_arg(0)? else {
				return Err(fail("not a profession definition"));
			};
			let boosts = {
				let client = c.host.client();
				let book = client.definitions.borrow();
				let entry = book
					.professions
					.get(at as usize)
					.ok_or_else(|| fail("the profession definition is not in this client"))?;
				ProfessionBoosts::from_definition(&entry.definition)
			};
			match c.this()? {
				Target::Descriptor(handle) => {
					c.host.world_mut()?.choose_profession(handle, boosts).map_err(fail)?;
				}
				_ => c.host.client().survivor.borrow_mut().boosts = boosts,
			}
			nothing()
		})
		.method("getXPBoostMap", &[], "HashMap", |c| {
			let boosts = boosts_of(c)?;
			let pairs = boosts
				.iter()
				.filter_map(|(perk, level)| {
					let key = member_object(c.lua(), perk.id())?;
					Some((key, integer_value(c.lua(), level).ok()?))
				})
				.collect();
			Ok(c.host.client().maps.make("HashMap", pairs))
		})
		// The colours the shipped Lua registers while it loads: the hair colours a new character may start with, and the trouser colours.
		.static_fn("addHairColor", &[class("ColorInfo")], "void", |c| {
			remember_colour(c, |client| &client.hair_colors)
		})
		.static_fn("addTrouserColor", &[class("ColorInfo")], "void", |c| {
			remember_colour(c, |client| &client.trouser_colors)
		})
		// pzr:dev D123 every description shares one look and one worn list (the stock keeps its own for each)
		.method("getHumanVisual", &[], "HumanVisual", |_| Ok(object(HUMAN_VISUAL_CLASS, 0)))
		.method("getExtras", &[], "ArrayList", |c| {
			Ok(c.host.client().lists.make("ArrayList", Vec::new()))
		})
		.method("getCommonHairColor", &[], "ArrayList", |c| {
			let client = c.host.client();
			let colours = client.hair_colors.borrow().clone();
			let objects = colours
				.into_iter()
				.map(|rgb| {
					let rgba = [rgb[0], rgb[1], rgb[2], 1.0];
					colour_value(client, c.lua(), IMMUTABLE_COLOR_CLASS, rgba).unwrap_or(Value::Nil)
				})
				.collect();
			Ok(client.lists.make("ArrayList", objects))
		})
		.build()
}

/// The skill boosts of the description the call was made on: a character's, or the description the creation screens are making.
fn boosts_of(c: &Ctx<'_, '_>) -> Result<ProfessionBoosts, Exception> {
	match c.this()? {
		Target::Descriptor(handle) => {
			let skills: Skills = c.host.world()?.part(handle).map_err(fail)?;
			Ok(skills.profession().clone())
		}
		_ => Ok(c.host.client().survivor.borrow().boosts.clone()),
	}
}

/// Adds the colour of the `ColorInfo` argument to one of the client's colour lists (spec/data/hair-voice.md C6).
fn remember_colour(
	c: &Ctx<'_, '_>,
	list: fn(&ClientState) -> &RefCell<Vec<[f32; 3]>>,
) -> Result<Return, Exception> {
	let client = c.host.client();
	let raw = c.host_object_raw(0).ok_or_else(|| fail("the argument is not a colour"))?;
	let rgba = client.colors.borrow().get(raw as usize).copied();
	let Some([red, green, blue, _]) = rgba else {
		return Err(fail("the colour is not part of this client"));
	};
	list(client).borrow_mut().push([red, green, blue]);
	nothing()
}
