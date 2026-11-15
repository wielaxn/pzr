//! The members of `IsoObject` the inventory pane and the world menus ask for: the name, the two questions about fire, and the highlight the pane puts
//! on the object whose container is under the pointer.

use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};

/// The colour object of the highlight setters.
const COLOUR_CLASS: &str = "ColorInfo";

// pzr:dev D545 an object has no name and no sprite object of its own, is no fire object and no propane barbecue, and the highlight set on it is not kept or drawn: the world draws no outline yet
/// Adds the members to `IsoObject`.
pub fn object_highlight_members(b: ClassBuilder) -> ClassBuilder {
	let b = b
		.method("getName", &[], "String", |_| Ok(Return::Null))
		.method("getSprite", &[], "IsoSprite", |_| Ok(Return::Null))
		.method("isFireInteractionObject", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isPropaneBBQ", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("setHighlighted", &[BOOLEAN], "void", |_| nothing())
		.method("setHighlighted", &[BOOLEAN, BOOLEAN], "void", |_| nothing())
		.method("setHighlighted", &[INT, BOOLEAN], "void", |_| nothing())
		.method("setHighlighted", &[INT, BOOLEAN, BOOLEAN], "void", |_| nothing())
		.method("setOutlineHighlight", &[BOOLEAN], "void", |_| nothing())
		.method("setOutlineHighlight", &[INT, BOOLEAN], "void", |_| nothing())
		.method("setOutlineHlAttached", &[BOOLEAN], "void", |_| nothing())
		.method("setOutlineHlAttached", &[INT, BOOLEAN], "void", |_| nothing());
	["setOutlineHighlightCol", "setHighlightColor"].into_iter().fold(b, |b, name| {
		b.method(name, &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |_| nothing())
			.method(name, &[INT, FLOAT, FLOAT, FLOAT, FLOAT], "void", |_| nothing())
			.method(name, &[INT, class(COLOUR_CLASS)], "void", |_| nothing())
			.method(name, &[class(COLOUR_CLASS)], "void", |_| nothing())
	})
}
