//! The Lua class `zombie.characters.AttachedItems.AttachedLocationGroup`.
//!
//! One group of attached-item locations (`Human`): the places an item can hang on a character, in the order the Lua made them
//! (spec sim/inventory-engine.md CE4).

use std::rc::Rc;

use pz_lua::{Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return};

use crate::support::attached_book::{GROUP_CLASS, LOCATION_CLASS, SharedAttachedBook};
use crate::support::host::Host;
use crate::support::location_book::this_bits;

pub const LONG_NAME: &str = "zombie.characters.AttachedItems.AttachedLocationGroup";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.attached_book())
}

type GroupCall = fn(&SharedAttachedBook, &Call<'_>) -> Result<Return, Exception>;

/// The class over the book of one VM.
pub fn build_over(book: &SharedAttachedBook) -> ClassDef {
	let mut class = ClassDef::new(GROUP_CLASS, LONG_NAME);
	let mut method = |name: &str, params: &[ParamType], returns: &str, run: GroupCall| {
		let book = book.clone();
		class.methods.push(MethodDef::single(
			name,
			Overload::new(params, returns, move |call| run(&book, call)),
		));
	};
	method("getId", &[], "String", |book, call| {
		let book = book.borrow();
		Ok(book
			.group_name(this_bits(call)?)
			.map_or(Return::Null, |name| Return::Text(name.to_owned())))
	});
	method("size", &[], "int", |book, call| {
		let size = book.borrow().size(this_bits(call)?);
		Ok(Return::Int(size.map_or(0, |size| size as i64)))
	});
	method("getOrCreateLocation", &[ParamType::Text], LOCATION_CLASS, |book, call| {
		let id = text_argument(call)?;
		let made = book.borrow_mut().location_object(this_bits(call)?, &id);
		Ok(made.unwrap_or(Return::Null))
	});
	method("getLocation", &[ParamType::Text], LOCATION_CLASS, |book, call| {
		let id = text_argument(call)?;
		Ok(book.borrow().find_location(this_bits(call)?, &id).unwrap_or(Return::Null))
	});
	method("getLocationByIndex", &[ParamType::Int], LOCATION_CLASS, |book, call| {
		let position = usize::try_from(call.int(0)).unwrap_or(usize::MAX);
		Ok(book.borrow().location_at(this_bits(call)?, position).unwrap_or(Return::Null))
	});
	method("indexOf", &[ParamType::Text], "int", |book, call| {
		let id = text_argument(call)?;
		let at = book.borrow().index_of(this_bits(call)?, &id);
		Ok(Return::Int(at.map_or(-1, |at| at as i64)))
	});
	class
}

fn text_argument(call: &Call<'_>) -> Result<String, Exception> {
	call.text(0)
		.map(str::to_owned)
		.ok_or_else(|| Exception("a location name is missing".to_owned()))
}
