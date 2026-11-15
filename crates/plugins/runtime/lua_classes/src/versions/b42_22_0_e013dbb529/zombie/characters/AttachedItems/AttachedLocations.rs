//! The Lua class `zombie.characters.AttachedItems.AttachedLocations`.
//!
//! `AttachedLocations.getGroup(name)`: the group of attached-item locations of that name, made empty the first time it is asked for. The shipped
//! Lua fills the group `Human` when it loads (spec sim/inventory-engine.md CE4).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, MethodDef, Overload, ParamType};

use crate::support::attached_book::{GROUP_CLASS, SharedAttachedBook};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.characters.AttachedItems.AttachedLocations";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.attached_book())
}

/// The class over the book of one VM.
pub fn build_over(book: &SharedAttachedBook) -> ClassDef {
	let book = book.clone();
	let mut class = ClassDef::new("AttachedLocations", LONG_NAME);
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
