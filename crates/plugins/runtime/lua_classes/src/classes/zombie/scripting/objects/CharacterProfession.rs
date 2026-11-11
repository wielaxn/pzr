//! The Lua class `zombie.scripting.objects.CharacterProfession`: the identifier of a profession. A host with the surface list has the
//! class table's constants for them; one without prints the identifier of the definition.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::client::class_constants::text_of_object;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.scripting.objects.CharacterProfession";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterProfession", LONG_NAME)
		.method("getName", &[], "String", |c| {
			let bits = c.this_bits().ok_or_else(|| fail("a method called without an object"))?;
			Ok(text_of_object(c.lua(), bits, "CharacterProfession")
				.map_or(Return::Null, Return::Text))
		})
		.describe(|host, target| match target {
			Target::ProfessionType(at) => host
				.client()
				.definitions
				.borrow()
				.professions
				.get(at as usize)
				.map(|entry| entry.type_id().to_owned())
				.unwrap_or_default(),
			_ => String::new(),
		})
		.build()
}
