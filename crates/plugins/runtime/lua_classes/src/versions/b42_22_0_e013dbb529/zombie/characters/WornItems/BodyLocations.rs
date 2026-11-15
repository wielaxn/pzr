//! The Lua class `zombie.characters.WornItems.BodyLocations`.
//!
//! `BodyLocations.getGroup(name)`: the group of body locations of that name, made empty the first time it is asked for. The shipped Lua
//! fills the group `Human` when it loads (spec render.models.assembly.001 MA3).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, MethodDef, Overload, ParamType};

use crate::support::host::Host;
use crate::support::location_book::{GROUP_CLASS, SharedLocationBook};

pub const LONG_NAME: &str = "zombie.characters.WornItems.BodyLocations";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.location_book())
}

/// The class over the book of one VM.
pub fn build_over(book: &SharedLocationBook) -> ClassDef {
	let book = book.clone();
	let mut class = ClassDef::new("BodyLocations", LONG_NAME);
	class.statics.push(MethodDef::single(
		"getGroup",
		Overload::new(&[ParamType::Text], GROUP_CLASS, move |call| {
			let name = call
				.text(0)
				.ok_or_else(|| Exception("a group name is missing".to_owned()))?
				.to_owned();
			Ok(book.borrow_mut().group_object(&name))
		}),
	));
	class
}
