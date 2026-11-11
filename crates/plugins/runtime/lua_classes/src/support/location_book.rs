//! The body-location groups the Lua builds (`BodyLocations.getGroup("Human")`, `group:getOrCreateLocation(...)`), and the Lua objects
//! that stand for a group and for one location of it. The data is the plain [`LocationGroups`] of the characters plugin; this adds the
//! object handles and the reading of a location argument. spec: render.models.assembly.001 MA3.
//!
//! A group object names its group by position. A location object names a (group, location id) pair kept in this book, so it keeps naming
//! the same location when the group's order changes.

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::looks::dressing::location_groups::LocationGroups;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_lua::{Arg, Call, Exception, HOST_OBJECT_KIND, HandleBits, Return, Value};

/// The class name of the object of a group.
pub const GROUP_CLASS: &str = "BodyLocationGroup";
/// The class name of the object of one location.
pub const LOCATION_CLASS: &str = "BodyLocation";
/// The class a location argument has (the constants `ItemBodyLocation.JACKET`).
pub const LOCATION_ID_CLASS: &str = "ItemBodyLocation";

/// A location object's target: the group, the id the Lua gave and the value it gave it as (`getId` hands that value back).
struct NamedLocation {
	group: usize,
	id: String,
	given_as: Value,
}

/// The groups and the objects of their locations.
#[derive(Default)]
pub struct LocationBook {
	pub groups: LocationGroups,
	named: Vec<NamedLocation>,
}

/// The book the classes of one VM share.
pub type SharedLocationBook = Rc<RefCell<LocationBook>>;

impl LocationBook {
	pub fn shared() -> SharedLocationBook {
		Rc::new(RefCell::new(LocationBook::default()))
	}

	/// The object of a group, made empty when it is new.
	pub fn group_object(
		&mut self,
		name: &str,
	) -> Return {
		let at = self.groups.group_index(name);
		Return::Object {
			bits: host_bits(at as u64),
			class: GROUP_CLASS.to_owned(),
		}
	}

	/// The object of a location of a group: the same id gives the same object.
	pub fn location_object(
		&mut self,
		group: usize,
		id: &str,
		given_as: &Value,
	) -> Return {
		let at = match self.named.iter().position(|n| n.group == group && n.id == id) {
			Some(at) => at,
			None => {
				self.named.push(NamedLocation {
					group,
					id: id.to_owned(),
					given_as: given_as.clone(),
				});
				self.named.len() - 1
			}
		};
		Return::Object {
			bits: host_bits(at as u64),
			class: LOCATION_CLASS.to_owned(),
		}
	}

	/// The group and the id a location object names.
	pub fn location_of(
		&self,
		bits: HandleBits,
	) -> Option<(usize, &str)> {
		let named = self.named.get(bits.raw as usize)?;
		Some((named.group, named.id.as_str()))
	}

	/// What the Lua gave as the id of a location object.
	pub fn given_as(
		&self,
		bits: HandleBits,
	) -> Option<Value> {
		self.named.get(bits.raw as usize).map(|named| named.given_as.clone())
	}

	/// The locations of the group a group object names.
	pub fn group_of(
		&self,
		bits: HandleBits,
	) -> Result<&BodyLocations, Exception> {
		self.groups
			.at(bits.raw as usize)
			.ok_or_else(|| Exception("no such body location group".to_owned()))
	}

	pub fn group_of_mut(
		&mut self,
		bits: HandleBits,
	) -> Result<&mut BodyLocations, Exception> {
		self.groups
			.at_mut(bits.raw as usize)
			.ok_or_else(|| Exception("no such body location group".to_owned()))
	}
}

fn host_bits(raw: u64) -> HandleBits {
	HandleBits {
		raw,
		kind: HOST_OBJECT_KIND,
	}
}

/// The object a call was made on.
pub fn this_bits(call: &Call<'_>) -> Result<HandleBits, Exception> {
	call.this.ok_or_else(|| Exception("the call has no object".to_owned()))
}

/// The id text of the location argument `index` (`base:jacket`): what the value prints as.
pub fn location_id(
	call: &Call<'_>,
	index: usize,
) -> Result<(String, Value), Exception> {
	let Some(Arg::Value(value)) = call.args.get(index) else {
		return Err(Exception("a body location is missing".to_owned()));
	};
	let printer =
		call.lua.globals().get_str("tostring").map_err(|error| Exception(error.to_string()))?;
	let Value::Function(printer) = printer else {
		return Err(Exception("tostring is missing".to_owned()));
	};
	let printed =
		printer.call(std::slice::from_ref(value)).map_err(|error| Exception(error.to_string()))?;
	let text = printed.first().and_then(Value::as_text);
	text.map(|text| (text, value.clone()))
		.ok_or_else(|| Exception("a body location has no id".to_owned()))
}

impl LocationBook {
	/// The object of the location at a position of a group's order, `Null` past the end.
	pub fn location_object_at(
		&mut self,
		group: usize,
		position: usize,
	) -> Return {
		let id = self
			.groups
			.at(group)
			.and_then(|locations| locations.id_at(position))
			.map(str::to_owned);
		match id {
			Some(id) => self.location_object(group, &id, &Value::Nil),
			None => Return::Null,
		}
	}
}
