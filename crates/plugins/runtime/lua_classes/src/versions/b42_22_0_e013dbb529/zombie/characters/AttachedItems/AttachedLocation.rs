//! The Lua class `zombie.characters.AttachedItems.AttachedLocation`.
//!
//! One location of a group of attached-item locations: its name and the attachment point a hung item is drawn at
//! (spec sim/inventory-engine.md CE4).

use std::rc::Rc;

use pz_lua::{Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return};

use crate::support::attached_book::{LOCATION_CLASS, SharedAttachedBook};
use crate::support::host::Host;
use crate::support::location_book::this_bits;

pub const LONG_NAME: &str = "zombie.characters.AttachedItems.AttachedLocation";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.attached_book())
}

type LocationCall = fn(&SharedAttachedBook, &Call<'_>) -> Result<Return, Exception>;

/// The class over the book of one VM.
pub fn build_over(book: &SharedAttachedBook) -> ClassDef {
	let mut class = ClassDef::new(LOCATION_CLASS, LONG_NAME);
	let mut method = |name: &str, params: &[ParamType], returns: &str, run: LocationCall| {
		let book = book.clone();
		class.methods.push(MethodDef::single(
			name,
			Overload::new(params, returns, move |call| run(&book, call)),
		));
	};
	method("getId", &[], "String", |book, call| {
		let book = book.borrow();
		Ok(book
			.location_id(this_bits(call)?)
			.map_or(Return::Null, |id| Return::Text(id.to_owned())))
	});
	method("setAttachmentName", &[ParamType::Text], "void", |book, call| {
		let name = call
			.text(0)
			.ok_or_else(|| Exception("an attachment name is missing".to_owned()))?
			.to_owned();
		book.borrow_mut().set_attachment_name(this_bits(call)?, &name);
		Ok(Return::Void)
	});
	method("getAttachmentName", &[], "String", |book, call| {
		let book = book.borrow();
		let name = book.attachment_name(this_bits(call)?);
		Ok(name.map_or(Return::Null, |name| Return::Text(name.to_owned())))
	});
	class
}
