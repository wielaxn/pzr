//! The Lua class `zombie.scripting.objects.CharacterProfession`: the identifier of a profession. A host with the surface list has the
//! class table's constants for them; one without prints the identifier of the definition.

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::client::class_constants::text_of_object;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

/// The text between the namespace and the name of an identifier.
const NAMESPACE_SEPARATOR: char = ':';

pub const LONG_NAME: &str = "zombie.scripting.objects.CharacterProfession";

/// The profession's name: its identifier without the namespace, in lower case (`base:Unemployed` is `unemployed`).
fn name_of(identifier: &str) -> String {
	let path = identifier.split_once(NAMESPACE_SEPARATOR).map_or(identifier, |(_, path)| path);
	path.to_lowercase()
}

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CharacterProfession", LONG_NAME)
		.method("getName", &[], "String", |c| {
			let bits = c.this_bits().ok_or_else(|| fail("a method called without an object"))?;
			Ok(text_of_object(c.lua(), bits, "CharacterProfession")
				.map_or(Return::Null, |identifier| Return::Text(name_of(&identifier))))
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_name_has_no_namespace_and_is_lower_case() {
		assert_eq!(name_of("base:unemployed"), "unemployed");
		assert_eq!(name_of("base:fitnessInstructor"), "fitnessinstructor");
		assert_eq!(name_of("policeofficer"), "policeofficer");
	}
}
