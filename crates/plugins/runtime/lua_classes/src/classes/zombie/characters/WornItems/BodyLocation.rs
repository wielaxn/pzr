//! The Lua class `zombie.characters.WornItems.BodyLocation`.
//!
//! One slot of a body-location group, as the shipped Lua chains calls on it: `getOrCreateLocation(x):setExclusive(y):setHideModel(z)`
//! (spec render.models.assembly.001 MA3).

use std::rc::Rc;

use pz_actors::looks::dressing::locations::BodyLocations;
use pz_lua::{Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return};

use crate::support::host::Host;
use crate::support::location_book::{
	LOCATION_CLASS, LOCATION_ID_CLASS, SharedLocationBook, location_id, this_bits,
};

pub const LONG_NAME: &str = "zombie.characters.WornItems.BodyLocation";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.location_book())
}

/// The class over the book of one VM.
pub fn build_over(book: &SharedLocationBook) -> ClassDef {
	let mut class = ClassDef::new("BodyLocation", LONG_NAME);
	let other = || ParamType::Class(LOCATION_ID_CLASS.to_owned());
	let mut method = |name: &str, params: &[ParamType], returns: &str, run: LocationCall| {
		let book = book.clone();
		class.methods.push(MethodDef::single(
			name,
			Overload::new(params, returns, move |call| run(&book, call)),
		));
	};
	method("getId", &[], LOCATION_ID_CLASS, |book, call| {
		let given = book.borrow().given_as(this_bits(call)?);
		Ok(given.map_or(Return::Null, Return::Value))
	});
	method("isId", &[other()], "boolean", |book, call| {
		let (asked, _) = location_id(call, 0)?;
		let book = book.borrow();
		let own = book.location_of(this_bits(call)?).map(|(_, id)| id == asked);
		Ok(Return::Bool(own.unwrap_or(false)))
	});
	method("isMultiItem", &[], "boolean", |book, call| {
		let book = book.borrow();
		let (locations, own) = own_slot(&book, call)?;
		Ok(Return::Bool(locations.holds_several_items(own)))
	});
	method("setMultiItem", &[ParamType::Boolean], "BodyLocation", |book, call| {
		let several = call.bool(0);
		let (group, id) = own_name(book, call)?;
		if let Some(locations) = book.borrow_mut().groups.at_mut(group) {
			locations.set_multi_item(&id, several);
		}
		this(call)
	});
	method("isExclusive", &[other()], "boolean", |book, call| {
		relation_answer(book, call, |locations, a, b| locations.exclude_each_other(a, b))
	});
	method("isHideModel", &[other()], "boolean", |book, call| {
		relation_answer(book, call, |locations, a, b| locations.hides_model(a, b))
	});
	method("isAltModel", &[other()], "boolean", |book, call| {
		relation_answer(book, call, |locations, a, b| locations.makes_alt_model(a, b))
	});
	method("setExclusive", &[other()], LOCATION_CLASS, |book, call| {
		relation_change(book, call, |locations, a, b| locations.set_exclusive(a, b))
	});
	method("setHideModel", &[other()], LOCATION_CLASS, |book, call| {
		relation_change(book, call, |locations, a, b| locations.set_hide_model(a, b))
	});
	method("setAltModel", &[other()], LOCATION_CLASS, |book, call| {
		relation_change(book, call, |locations, a, b| locations.set_alt_model(a, b))
	});
	class
}

/// What one method of the location does with the book and the call.
type LocationCall = fn(&SharedLocationBook, &mut Call<'_>) -> Result<Return, Exception>;

/// The object the call was made on, handed back so calls chain.
fn this(call: &Call<'_>) -> Result<Return, Exception> {
	Ok(Return::Object {
		bits: this_bits(call)?,
		class: LOCATION_CLASS.to_owned(),
	})
}

/// The group and id the object names.
fn own_name(
	book: &SharedLocationBook,
	call: &Call<'_>,
) -> Result<(usize, String), Exception> {
	let book = book.borrow();
	let (group, id) = book
		.location_of(this_bits(call)?)
		.ok_or_else(|| Exception("no such body location".to_owned()))?;
	Ok((group, id.to_owned()))
}

/// The locations of the group and the position of this one.
fn own_slot<'a>(
	book: &'a crate::support::location_book::LocationBook,
	call: &Call<'_>,
) -> Result<(&'a BodyLocations, usize), Exception> {
	let (group, id) = book
		.location_of(this_bits(call)?)
		.ok_or_else(|| Exception("no such body location".to_owned()))?;
	let locations = book.groups.at(group).ok_or_else(|| Exception("no such group".to_owned()))?;
	let at = locations
		.index_of(id)
		.ok_or_else(|| Exception("the location left its group".to_owned()))?;
	Ok((locations, at))
}

/// A yes or no about this location and another of the group.
fn relation_answer(
	book: &SharedLocationBook,
	call: &mut Call<'_>,
	ask: fn(&BodyLocations, usize, usize) -> bool,
) -> Result<Return, Exception> {
	let (asked, _) = location_id(call, 0)?;
	let book = book.borrow();
	let (locations, own) = own_slot(&book, call)?;
	Ok(Return::Bool(locations.index_of(&asked).is_some_and(|other| ask(locations, own, other))))
}

/// A change to the relation of this location to another; the location comes back so calls chain.
fn relation_change(
	book: &SharedLocationBook,
	call: &mut Call<'_>,
	change: fn(&mut BodyLocations, &str, &str),
) -> Result<Return, Exception> {
	let (other, _) = location_id(call, 0)?;
	let (group, own) = own_name(book, call)?;
	if let Some(locations) = book.borrow_mut().groups.at_mut(group) {
		change(locations, &own, &other);
	}
	this(call)
}
