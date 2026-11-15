//! One entry of a version profile: a thing the profile's build did differently from the base.
//!
//! The entries are data. Class names are the long names of the classes as the base knows them (`zombie.characters.IsoPlayer`);
//! method names are the names in the base. An entry names one class: a subclass that lists the same method needs an entry of its own.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef};

use crate::support::host::Host;

/// Makes the method a profile puts in place of the base's, over the host the classes run against.
pub type MethodMaker = fn(&Rc<Host>) -> MethodDef;

/// Makes the class a profile puts in place of the base's.
pub type ClassMaker = fn(&Rc<Host>) -> ClassDef;

/// One difference between the profile's build and the base.
#[derive(Clone)]
pub enum Change {
	/// The method (instance or static) of `class` is called `profile` in the profile's build. The base name is hidden and the profile name
	/// answers with the base method.
	RenameMethod {
		class: &'static str,
		base: &'static str,
		profile: &'static str,
	},
	/// The profile's build has no method `name` on `class`.
	HideMethod {
		class: &'static str,
		name: &'static str,
	},
	/// The profile's build has no global function `name`.
	HideGlobal {
		name: &'static str,
	},
	/// The global function `base` is called `profile` in the profile's build.
	RenameGlobal {
		base: &'static str,
		profile: &'static str,
	},
	/// The profile's build has no class `class`: no class table, no global name, no members. A hand-written subclass takes the parent
	/// of the hidden class.
	HideClass {
		class: &'static str,
	},
	/// The class sits in another package in the profile's build (`profile_package` is the dotted package, `zombie.core`); its simple
	/// name and global names stay.
	MoveClass {
		class: &'static str,
		profile_package: &'static str,
	},
	/// The method `name` of `class` is the one `with` makes (added when the class has none of that name).
	ReplaceMethod {
		class: &'static str,
		name: &'static str,
		with: MethodMaker,
	},
	/// The class `class` is the one `with` makes (added when the base has none).
	ShimClass {
		class: &'static str,
		with: ClassMaker,
	},
}
