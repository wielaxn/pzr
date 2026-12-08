//! The global functions of `Globals`.
//!
//! The global functions of the sim API: item making, the random functions, and the accessors of the clock, options,
//! combat configuration and cell.
//!
//! The random functions are ordinary Lua globals: a script that assigns its own function to the name is obeyed by every
//! Lua caller that looks the name up at call time (spec oracle-capabilities O1).

use std::rc::Rc;

use pz_items::environment::EmptySuffix;
use pz_lua::{MethodDef, ParamType, Return, Value};

use crate::support::builder::ClassBuilder;
use crate::support::client::state_class::object as object_of_class;
use crate::support::dead_body_members::dead_body_functions;
use crate::support::experience_events::add_experience_and_fire;
use crate::support::host::Host;
use crate::support::item_creation::make_item_from_text;
use crate::support::host::fail;
use crate::support::params::{FLOAT, INT, class, nothing};
use crate::support::screen_to_iso_members::screen_to_iso_functions;
use crate::support::table_sort_functions::table_sort_functions;
use crate::support::target::Target;

/// The global functions, as the methods of one throwaway class.
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let b = ClassBuilder::new(host, "Globals", "Globals");
	let b = accessors(b);
	let b = screen_to_iso_functions(dead_body_functions(random(items(b))));
	let b = experience(b);
	table_sort_functions(b).build().statics
}

fn items(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("instanceItem", &[ParamType::Text], "InventoryItem", |c| {
		let Some(item) = make_item_from_text(c, c.text(0)?, EmptySuffix::Allowed)? else {
			return Ok(Return::Null);
		};
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::Item(item)))
	})
	// pzr:dev D620 the list of all evolved recipes is empty: no evolved recipe object is built, so no menu offers an "add to" entry
	.static_fn("getEvolvedRecipes", &[], "ArrayList", |c| {
		Ok(c.host.client().lists.make("ArrayList", Vec::new()))
	})
	.static_fn("moduleDotType", &[ParamType::Text, ParamType::Text], "String", |c| {
		Ok(module_dot_type(c.call().text(0), c.call().text(1)))
	})
}

/// `moduleDotType(module, type)`: the type with the module in front, unless the type has a module already (measured: tests/oracle/items/s1_item_look.lua).
/// No type answers nothing, and no module reads as the word `null`.
fn module_dot_type(
	module: Option<&str>,
	item_type: Option<&str>,
) -> Return {
	let Some(item_type) = item_type else {
		return Return::Null;
	};
	if item_type.contains('.') {
		return Return::Text(item_type.to_owned());
	}
	Return::Text(format!("{}.{item_type}", module.unwrap_or("null")))
}

/// `ZombRand(n)` is a whole number from 0 up to n, `ZombRand(a, b)` and `ZombRandBetween(a, b)` from a up to b
/// (neither end beyond), `ZombRandFloat(a, b)` a decimal from a up to b.
fn random(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("ZombRand", &[INT], "int", |c| Ok(Return::Int(whole_below(c.host, 0, c.int(0)))))
		.static_fn("ZombRand", &[INT, INT], "int", |c| {
			Ok(Return::Int(whole_below(c.host, c.int(0), c.int(1))))
		})
		.static_fn("ZombRandBetween", &[INT, INT], "int", |c| {
			Ok(Return::Int(whole_below(c.host, c.int(0), c.int(1))))
		})
		.static_fn("ZombRandFloat", &[FLOAT, FLOAT], "float", |c| {
			let (low, high) = (c.float(0), c.float(1));
			Ok(Return::Float((low + (high - low) * c.host.next_fraction()) as f32))
		})
}

fn whole_below(
	host: &Host,
	low: i64,
	high: i64,
) -> i64 {
	if high <= low {
		return low;
	}
	low + (host.next_fraction() * (high - low) as f64) as i64
}

/// `addXp(character, perk, amount)`: the experience the shipped Lua awards (weapon-melee WM16), scaled by the profession, the traits and the sandbox
/// multipliers like the character's own `AddXP` (body-skills X2).
fn experience(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("addXp", &[class("IsoGameCharacter"), class("Perk"), FLOAT], "void", |c| {
		let Target::Player(character) = c.character_arg(0)? else {
			return Err(fail("the character is not in the world"));
		};
		let (perk, amount) = (c.perk_arg(1)?, c.float32(2));
		add_experience_and_fire(c, character, perk, amount, true)?;
		nothing()
	})
}

fn accessors(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("getGameTime", &[], "GameTime", |c| object(c.host, Target::GameTime))
		.static_fn("getSandboxOptions", &[], "SandboxOptions", |c| {
			object(c.host, Target::SandboxOptions)
		})
		.static_fn("getServerOptions", &[], "ServerOptions", |c| {
			object(c.host, Target::ServerOptions)
		})
		.static_fn("getCombatConfig", &[], "CombatConfig", |c| object(c.host, Target::CombatConfig))
		.static_fn("getHairStylesInstance", &[], "HairStyles", |_| {
			Ok(object_of_class(HAIR_STYLES_CLASS, 0))
		})
		// the names of the styles the creation screen's combo boxes list: measured on the stock (tests/oracle/ui/probes/W_create_screen.lua: 49 female and 42 male hair styles, 10 beard styles)
		.static_fn("getAllHairStyles", &[ParamType::Boolean], "ArrayList", |c| {
			let book = hair_styles_loaded(c.host);
			let names = book.hair_style_names(c.bool(0));
			Ok(c.host.client().lists.make("ArrayList", names.iter().map(|name| Value::text(name)).collect()))
		})
		.static_fn("getAllBeardStyles", &[], "ArrayList", |c| {
			let book = hair_styles_loaded(c.host);
			let names = book.beard_style_names();
			Ok(c.host.client().lists.make("ArrayList", names.iter().map(|name| Value::text(name)).collect()))
		})
		// the voice style objects the creation screen's voice box lists: the named styles, sorted by name (spec/data/hair-voice.md H8)
		.static_fn("getAllVoiceStyles", &[], "ArrayList", |c| {
			let places = hair_styles_loaded(c.host).named_voice_places();
			let client = c.host.client();
			let mut objects = Vec::with_capacity(places.len());
			for place in places {
				let Return::Object { bits, .. } = client.voice_style_objects.make(VOICE_STYLE_CLASS, place) else {
					continue;
				};
				objects.push(c.lua().make_object(bits, VOICE_STYLE_CLASS).map_err(|why| pz_lua::Exception(why.to_string()))?);
			}
			Ok(client.lists.make("ArrayList", objects))
		})
		.static_fn("getBeardStylesInstance", &[], "BeardStyles", |_| {
			Ok(object_of_class(BEARD_STYLES_CLASS, 0))
		})
		// pzr:dev D485 the list of cheats in use is empty: no cheat can be switched on yet, so the watermark that warns of cheating has nothing to show
		.static_fn("getCheatTypes", &[], "ArrayList", |c| {
			Ok(c.host.client().lists.make("ArrayList", Vec::new()))
		})
		.static_fn("getCell", &[], "IsoCell", |c| object(c.host, Target::Cell))
		.static_fn("getWorld", &[], "IsoWorld", |c| object(c.host, Target::World))
		.static_fn("getSpecificPlayer", &[INT], "IsoPlayer", |c| local_player(c.host, c.int(0)))
		.static_fn("getPlayer", &[], "IsoPlayer", |c| local_player(c.host, FIRST_LOCAL_PLAYER))
}

/// The hair book of the client with the install's styles read.
fn hair_styles_loaded(host: &Host) -> std::cell::Ref<'_, crate::support::client::hair_book::HairBook> {
	let install = host.client().install.borrow().clone();
	host.client().hair_styles.borrow_mut().load_once(install.as_deref());
	host.client().hair_styles.borrow()
}

/// The class of the one object that holds the hair style lists.
const HAIR_STYLES_CLASS: &str = "HairStyles";
/// The class of a voice style object.
const VOICE_STYLE_CLASS: &str = "VoiceStyle";
/// The class of the one object that holds the beard style list.
const BEARD_STYLES_CLASS: &str = "BeardStyles";

/// The number of the first local player, the only one a single-player game has.
const FIRST_LOCAL_PLAYER: i64 = 0;

/// The character of local player `number`, or nil when that player does not exist (no game is running, or the number is not a local player's).
fn local_player(
	host: &Host,
	number: i64,
) -> Result<Return, pz_lua::Exception> {
	let Some(player) = host.client().local_player.get().filter(|_| number == FIRST_LOCAL_PLAYER)
	else {
		return Ok(Return::Null);
	};
	let world = host.world()?;
	Ok(host.object(&world, Target::Player(player)))
}

fn object(
	host: &Host,
	target: Target,
) -> Result<Return, pz_lua::Exception> {
	let world = host.world()?;
	Ok(host.object(&world, target))
}
