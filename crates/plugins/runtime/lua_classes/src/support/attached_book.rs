//! The groups of attached-item locations the game's Lua builds (`AttachedLocations.getGroup("Human")`, `group:getOrCreateLocation("Belt Left")`)
//! and the Lua objects that stand for a group and for one location of it. A character's attached list is made for one group; a location the group
//! lacks takes no item (spec: sim/inventory-engine.md CE4).
//!
//! A group object names its group by position; a location object names the group and the position inside it.

use std::cell::RefCell;
use std::rc::Rc;

use pz_lua::{HOST_OBJECT_KIND, HandleBits, Return};

/// The class name of the object of a group.
pub const GROUP_CLASS: &str = "AttachedLocationGroup";
/// The class name of the object of one location.
pub const LOCATION_CLASS: &str = "AttachedLocation";
/// A location's position is in the low half of the raw name and its group's in the high half.
const GROUP_SHIFT: u32 = 32;

/// One location of a group: its name and the name of the attachment point it hangs the item on.
struct Location {
	id: String,
	attachment_name: Option<String>,
}

struct Group {
	name: String,
	locations: Vec<Location>,
}

/// The groups the Lua made, in the order it asked for them.
#[derive(Default)]
pub struct AttachedBook {
	groups: Vec<Group>,
}

/// The book the classes of one VM share.
pub type SharedAttachedBook = Rc<RefCell<AttachedBook>>;

impl AttachedBook {
	pub fn shared() -> SharedAttachedBook {
		Rc::new(RefCell::new(AttachedBook::default()))
	}

	/// The object of the group of that name, made empty when it is new.
	pub fn group_object(
		&mut self,
		name: &str,
	) -> Return {
		let at = match self.groups.iter().position(|group| group.name == name) {
			Some(at) => at,
			None => {
				self.groups.push(Group {
					name: name.to_owned(),
					locations: Vec::new(),
				});
				self.groups.len() - 1
			}
		};
		object(GROUP_CLASS, at as u64)
	}

	/// The object of a location of the group; the same name gives the same object.
	pub fn location_object(
		&mut self,
		group: HandleBits,
		id: &str,
	) -> Option<Return> {
		let locations = &mut self.groups.get_mut(group.raw as usize)?.locations;
		let at = match locations.iter().position(|location| location.id == id) {
			Some(at) => at,
			None => {
				locations.push(Location {
					id: id.to_owned(),
					attachment_name: None,
				});
				locations.len() - 1
			}
		};
		Some(object(LOCATION_CLASS, location_raw(group.raw, at)))
	}

	/// The object of the location with that name, when the group has it.
	pub fn find_location(
		&self,
		group: HandleBits,
		id: &str,
	) -> Option<Return> {
		let at = self.groups.get(group.raw as usize)?.locations.iter().position(|l| l.id == id)?;
		Some(object(LOCATION_CLASS, location_raw(group.raw, at)))
	}

	/// The object of the location at a position of the group.
	pub fn location_at(
		&self,
		group: HandleBits,
		position: usize,
	) -> Option<Return> {
		(position < self.groups.get(group.raw as usize)?.locations.len())
			.then(|| object(LOCATION_CLASS, location_raw(group.raw, position)))
	}

	/// How many locations the group has.
	pub fn size(
		&self,
		group: HandleBits,
	) -> Option<usize> {
		self.groups.get(group.raw as usize).map(|group| group.locations.len())
	}

	/// The position of the location in the group.
	pub fn index_of(
		&self,
		group: HandleBits,
		id: &str,
	) -> Option<usize> {
		self.groups.get(group.raw as usize)?.locations.iter().position(|l| l.id == id)
	}

	/// Whether the group of that name has a location of that name.
	pub fn has_location(
		&self,
		group: &str,
		id: &str,
	) -> bool {
		self.groups
			.iter()
			.find(|known| known.name == group)
			.is_some_and(|known| known.locations.iter().any(|location| location.id == id))
	}

	/// The name of the location a location object names.
	pub fn location_id(
		&self,
		location: HandleBits,
	) -> Option<&str> {
		self.location(location).map(|location| location.id.as_str())
	}

	/// The attachment name the location of that name has in the group of that name (the Lua gave it); none when the group or location is unknown or has none.
	pub fn attachment_name_in(
		&self,
		group: &str,
		id: &str,
	) -> Option<&str> {
		let group = self.groups.iter().find(|known| known.name == group)?;
		group.locations.iter().find(|location| location.id == id)?.attachment_name.as_deref()
	}

	/// The attachment name a location object was given.
	pub fn attachment_name(
		&self,
		location: HandleBits,
	) -> Option<&str> {
		self.location(location)?.attachment_name.as_deref()
	}

	pub fn set_attachment_name(
		&mut self,
		location: HandleBits,
		name: &str,
	) {
		if let Some(found) = self.location_mut(location) {
			found.attachment_name = Some(name.to_owned());
		}
	}

	fn location(
		&self,
		location: HandleBits,
	) -> Option<&Location> {
		let (group, at) = split_raw(location.raw);
		self.groups.get(group)?.locations.get(at)
	}

	fn location_mut(
		&mut self,
		location: HandleBits,
	) -> Option<&mut Location> {
		let (group, at) = split_raw(location.raw);
		self.groups.get_mut(group)?.locations.get_mut(at)
	}
}

fn location_raw(
	group: u64,
	position: usize,
) -> u64 {
	(group << GROUP_SHIFT) | position as u64
}

fn split_raw(raw: u64) -> (usize, usize) {
	((raw >> GROUP_SHIFT) as usize, (raw & u64::from(u32::MAX)) as usize)
}

fn object(
	class: &str,
	raw: u64,
) -> Return {
	Return::Object {
		bits: HandleBits {
			raw,
			kind: HOST_OBJECT_KIND,
		},
		class: class.to_owned(),
	}
}
