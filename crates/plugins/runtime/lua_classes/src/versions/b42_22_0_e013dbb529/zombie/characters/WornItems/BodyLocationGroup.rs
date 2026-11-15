//! The Lua class `zombie.characters.WornItems.BodyLocationGroup`.
//!
//! One group of body locations (`Human`): the slots in the order they are worn, which hold several items, which exclude each other, which
//! hide the model of another and which make another use its alternate model (spec render.models.assembly.001 MA3).

use std::rc::Rc;

use pz_lua::{Call, ClassDef, Exception, MethodDef, Overload, ParamType, Return};

use crate::support::host::Host;
use crate::support::location_book::{
	LOCATION_CLASS, LOCATION_ID_CLASS, SharedLocationBook, location_id, this_bits,
};

pub const LONG_NAME: &str = "zombie.characters.WornItems.BodyLocationGroup";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.location_book())
}

/// The class over the book of one VM.
pub fn build_over(book: &SharedLocationBook) -> ClassDef {
	let mut class = ClassDef::new("BodyLocationGroup", LONG_NAME);
	let place = || ParamType::Class(LOCATION_ID_CLASS.to_owned());
	let mut method = |name: &str, params: &[ParamType], returns: &str, run: GroupCall| {
		let book = book.clone();
		class.methods.push(MethodDef::single(
			name,
			Overload::new(params, returns, move |call| run(&book, call)),
		));
	};
	method("getId", &[], "String", |book, call| {
		let book = book.borrow();
		let name = book.groups.name_at(this_bits(call)?.raw as usize);
		Ok(name.map_or(Return::Null, |name| Return::Text(name.to_owned())))
	});
	method("size", &[], "int", |book, call| {
		let book = book.borrow();
		Ok(Return::Int(book.group_of(this_bits(call)?)?.len() as i64))
	});
	method("getOrCreateLocation", &[place()], LOCATION_CLASS, |book, call| {
		let group = this_bits(call)?.raw as usize;
		let (id, given_as) = location_id(call, 0)?;
		let mut book = book.borrow_mut();
		book.group_of_mut(this_bits(call)?)?.add_location(&id, false);
		Ok(book.location_object(group, &id, &given_as))
	});
	method("getLocation", &[place()], LOCATION_CLASS, |book, call| {
		let group = this_bits(call)?.raw as usize;
		let (id, given_as) = location_id(call, 0)?;
		let mut book = book.borrow_mut();
		if book.group_of(this_bits(call)?)?.index_of(&id).is_none() {
			return Ok(Return::Null);
		}
		Ok(book.location_object(group, &id, &given_as))
	});
	method("getLocationByIndex", &[ParamType::Int], LOCATION_CLASS, |book, call| {
		let group = this_bits(call)?.raw as usize;
		let position = usize::try_from(call.int(0)).unwrap_or(usize::MAX);
		Ok(book.borrow_mut().location_object_at(group, position))
	});
	method("indexOf", &[place()], "int", |book, call| {
		let (id, _) = location_id(call, 0)?;
		let book = book.borrow();
		let at = book.group_of(this_bits(call)?)?.index_of(&id);
		Ok(Return::Int(at.map_or(-1, |at| at as i64)))
	});
	method("isMultiItem", &[place()], "boolean", |book, call| {
		let (id, _) = location_id(call, 0)?;
		let book = book.borrow();
		let locations = book.group_of(this_bits(call)?)?;
		Ok(Return::Bool(
			locations.index_of(&id).is_some_and(|at| locations.holds_several_items(at)),
		))
	});
	method("setMultiItem", &[place(), ParamType::Boolean], "void", |book, call| {
		let (id, _) = location_id(call, 0)?;
		let several = call.bool(1);
		book.borrow_mut().group_of_mut(this_bits(call)?)?.set_multi_item(&id, several);
		Ok(Return::Void)
	});
	method("moveLocationToIndex", &[place(), ParamType::Int], "void", |book, call| {
		let (id, _) = location_id(call, 0)?;
		let position = usize::try_from(call.int(1)).unwrap_or(0);
		book.borrow_mut().group_of_mut(this_bits(call)?)?.move_to_index(&id, position);
		Ok(Return::Void)
	});
	method("isExclusive", &[place(), place()], "boolean", |book, call| {
		pair_answer(book, call, |locations, a, b| locations.exclude_each_other(a, b))
	});
	method("isHideModel", &[place(), place()], "boolean", |book, call| {
		pair_answer(book, call, |locations, a, b| locations.hides_model(a, b))
	});
	method("isAltModel", &[place(), place()], "boolean", |book, call| {
		pair_answer(book, call, |locations, a, b| locations.makes_alt_model(a, b))
	});
	method("setExclusive", &[place(), place()], "void", |book, call| {
		pair_change(book, call, |locations, a, b| locations.set_exclusive(a, b))
	});
	method("setHideModel", &[place(), place()], "void", |book, call| {
		pair_change(book, call, |locations, a, b| locations.set_hide_model(a, b))
	});
	method("setAltModel", &[place(), place()], "void", |book, call| {
		pair_change(book, call, |locations, a, b| locations.set_alt_model(a, b))
	});
	class
}

/// What one method of the group does with the book and the call.
type GroupCall = fn(&SharedLocationBook, &mut Call<'_>) -> Result<Return, Exception>;

/// A yes or no about two locations of the group, by their positions; no when either is not in the group.
fn pair_answer(
	book: &SharedLocationBook,
	call: &mut Call<'_>,
	ask: fn(&pz_actors::looks::dressing::locations::BodyLocations, usize, usize) -> bool,
) -> Result<Return, Exception> {
	let (first, _) = location_id(call, 0)?;
	let (second, _) = location_id(call, 1)?;
	let book = book.borrow();
	let locations = book.group_of(this_bits(call)?)?;
	let answer = match (locations.index_of(&first), locations.index_of(&second)) {
		(Some(a), Some(b)) => ask(locations, a, b),
		_ => false,
	};
	Ok(Return::Bool(answer))
}

/// A change to the relation between two locations of the group, by their ids.
fn pair_change(
	book: &SharedLocationBook,
	call: &mut Call<'_>,
	change: fn(&mut pz_actors::looks::dressing::locations::BodyLocations, &str, &str),
) -> Result<Return, Exception> {
	let (first, _) = location_id(call, 0)?;
	let (second, _) = location_id(call, 1)?;
	change(book.borrow_mut().group_of_mut(this_bits(call)?)?, &first, &second);
	Ok(Return::Void)
}
