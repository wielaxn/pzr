//! The class of an enum-like value (`CharacterStat`, `Perk`, ...): an object that prints as its member name. The members
//! themselves are put into the class table at install (`SimApi::install`).

use std::rc::Rc;

use pz_lua::ClassDef;

use super::builder::ClassBuilder;
use super::enums::EnumClass;
use super::host::Host;
use super::target::Target;

/// The package the enum-like classes are registered under.
pub const ENUM_PACKAGE: &str = "zombie.enums";

/// The class of the member objects of `class`.
pub fn enum_class(
	host: &Rc<Host>,
	class: EnumClass,
) -> ClassDef {
	enum_class_builder(host, class).build()
}

/// The class of the member objects of `class`, for a class that has static functions of its own.
pub fn enum_class_builder(
	host: &Rc<Host>,
	class: EnumClass,
) -> ClassBuilder {
	let long_name = format!("{ENUM_PACKAGE}.{}", class.class_name());
	ClassBuilder::new(host, class.class_name(), &long_name).describe(|_, target| match target {
		Target::Enum(value) => value.name(),
		_ => String::new(),
	})
}
