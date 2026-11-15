//! The Lua class `zombie.characters.SurvivorFactory`.
//!
//! The survivor factory: a survivor description for the scenarios, and the lists of forenames and surnames the shipped Lua registers.
//!
//! The cell is a stub: every square is loaded, free ground, and a rectangle of them (the host's [`CellLayout`]) is
//! a room. That is all the scenario runner asks of a square (where to put the scenario player).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::client::random_look::randomise_look;
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, TEXT, class, nothing};
use crate::support::target::Target;

/// The voice a new description has until a screen chooses one: the first female voice, for either sex (measured on the stock: `VoiceFemale`, type 0, pitch 0 on
/// every description `CreateSurvivor` made).
const DEFAULT_VOICE_PREFIX: &str = "VoiceFemale";
const DEFAULT_VOICE_TYPE: &str = "0";

pub const LONG_NAME: &str = "zombie.characters.SurvivorFactory";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "SurvivorFactory", LONG_NAME)
		.static_fn("CreateSurvivor", &[], "SurvivorDesc", |c| {
			randomise_description(c.host);
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::SurvivorDescription))
		})
		// the random name button: a forename of the description's sex and a surname, each uniform over the lists the shipped Lua registered
		.static_fn("randomName", &[class("SurvivorDesc")], "void", |c| {
			draw_name(c.host);
			nothing()
		})
		.static_fn("getRandomForename", &[BOOLEAN], "String", |c| {
			let drawn = c.host.survivor_names().forename_at_fraction(c.bool(0), c.host.next_fraction());
			Ok(Return::Text(drawn.unwrap_or_default()))
		})
		.static_fn("getRandomSurname", &[], "String", |c| {
			let drawn = c.host.survivor_names().surname_at_fraction(c.host.next_fraction());
			Ok(Return::Text(drawn.unwrap_or_default()))
		})
		.static_fn("addMaleForename", &[TEXT], "void", |c| {
			c.host.survivor_names().add_male_forename(c.text(0)?);
			nothing()
		})
		.static_fn("addFemaleForename", &[TEXT], "void", |c| {
			c.host.survivor_names().add_female_forename(c.text(0)?);
			nothing()
		})
		.static_fn("addSurname", &[TEXT], "void", |c| {
			c.host.survivor_names().add_surname(c.text(0)?);
			nothing()
		})
		.build()
}

/// Gives the description a forename of its sex and a surname, each uniform over the lists the shipped Lua registered (measured on the stock: 1,320 female
/// and 993 male forenames, 3,799 surnames).
fn draw_name(host: &Host) {
	let female = host.client().survivor.borrow().female;
	let names = host.survivor_names();
	let forename = names.forename_at_fraction(female, host.next_fraction());
	let surname = names.surname_at_fraction(host.next_fraction());
	let mut fields = host.client().survivor.borrow_mut();
	fields.forename = forename.unwrap_or_default();
	fields.surname = surname.unwrap_or_default();
}

/// What `CreateSurvivor` makes of the description: a woman or a man with equal chance, a name of that sex, a random look and the first female voice
/// (measured on the stock: 34 women in 60 draws, a random style and colour each time, no clothes).
fn randomise_description(host: &Host) {
	let client = host.client();
	if client.install.borrow().is_none() {
		return;
	}
	client.survivor.borrow_mut().female = host.next_fraction() < 0.5;
	draw_name(host);
	randomise_look(host);
	let mut fields = client.survivor.borrow_mut();
	fields.voice_prefix = DEFAULT_VOICE_PREFIX.to_owned();
	fields.voice_type = DEFAULT_VOICE_TYPE.to_owned();
}
