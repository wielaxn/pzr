//! The objects a script made by name (`IsoObject.getNew`): the sprite each stands for, the square it was given and the containers it has, so the same
//! object keeps its containers between calls (spec: containers-moveables.md C1 to C3, world-containers.md WC1, WC2).

use std::cell::RefCell;
use std::collections::HashMap;

use pz_items::inventory::ContainerId;
use pz_world::ObjectKind;

use crate::support::target::Square;

/// Where an object's picture is on the screen: the height of the picture and the screen distance from the top of the world to its top edge. The object
/// picker (world-interaction WI30 to WI34) is what knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureBox {
	/// The screen height of the object's top edge.
	pub top: f32,
	/// The picture's height in screen pixels.
	pub height: f32,
}

/// One object a script made.
#[derive(Clone, Debug)]
struct MadeObject {
	/// The sprite's number in the host's sprite book.
	sprite: usize,
	square: Option<Square>,
	containers: Vec<ContainerId>,
	picture: Option<PictureBox>,
	/// What the map's object is and its place in the square's list, for an object that stands on the map.
	on_map: Option<MapPlace>,
}

/// An object of the map: its kind and its place in its square's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapPlace {
	pub square: Square,
	pub index: usize,
	pub kind: ObjectKind,
}

/// The objects scripts made in one host, by the order they were made.
#[derive(Default)]
pub struct ObjectBook {
	objects: RefCell<Vec<MadeObject>>,
	/// The objects the map's squares hold, by their square and their place in the square's list.
	map_objects: RefCell<HashMap<(Square, usize), u32>>,
}

impl ObjectBook {
	/// Makes an object of the sprite, with no containers yet; its number is its place in the order.
	pub fn make(
		&self,
		sprite: usize,
		square: Option<Square>,
	) -> u32 {
		let mut objects = self.objects.borrow_mut();
		objects.push(MadeObject {
			sprite,
			square,
			containers: Vec::new(),
			picture: None,
			on_map: None,
		});
		(objects.len() - 1) as u32
	}

	/// The Lua object of the map's object at this place of the square's list, and whether it was made by this call. The same place gives the same object until
	/// another sprite stands there (the object was replaced), which is a new object; a door or a window keeps its object when it shows its other picture (it opened or shut).
	pub fn map_object(
		&self,
		square: Square,
		index: usize,
		sprite: usize,
		kind: ObjectKind,
	) -> (u32, bool) {
		let known = self.map_objects.borrow().get(&(square, index)).copied();
		if let Some(object) = known.filter(|&object| self.is_still(object, sprite, kind)) {
			self.show_sprite(object, sprite);
			return (object, false);
		}
		let object = self.make(sprite, Some(square));
		self.set_map_place(
			object,
			MapPlace {
				square,
				index,
				kind,
			},
		);
		self.map_objects.borrow_mut().insert((square, index), object);
		(object, true)
	}

	/// Whether the object made for a place is the one that stands there now.
	fn is_still(
		&self,
		object: u32,
		sprite: usize,
		kind: ObjectKind,
	) -> bool {
		let known_kind = self.map_place_of(object).map(|place| place.kind);
		let changed_picture = matches!(kind, ObjectKind::Door | ObjectKind::Window) && known_kind == Some(kind);
		changed_picture || self.sprite_of(object) == Some(sprite)
	}

	fn show_sprite(
		&self,
		object: u32,
		sprite: usize,
	) {
		if let Some(made) = self.objects.borrow_mut().get_mut(object as usize) {
			made.sprite = sprite;
		}
	}

	fn set_map_place(
		&self,
		object: u32,
		place: MapPlace,
	) {
		if let Some(made) = self.objects.borrow_mut().get_mut(object as usize) {
			made.on_map = Some(place);
		}
	}

	/// Where the map's object is and what it is; `None` for an object a script made.
	pub fn map_place_of(
		&self,
		object: u32,
	) -> Option<MapPlace> {
		self.objects.borrow().get(object as usize)?.on_map
	}

	/// The sprite number of the object.
	pub fn sprite_of(
		&self,
		object: u32,
	) -> Option<usize> {
		Some(self.objects.borrow().get(object as usize)?.sprite)
	}

	/// The square the object was made on.
	pub fn square_of(
		&self,
		object: u32,
	) -> Option<Square> {
		self.objects.borrow().get(object as usize)?.square
	}

	/// The object's containers in index order.
	pub fn containers_of(
		&self,
		object: u32,
	) -> Vec<ContainerId> {
		self.objects
			.borrow()
			.get(object as usize)
			.map(|made| made.containers.clone())
			.unwrap_or_default()
	}

	/// Gives the object these containers in place of the ones it had.
	pub fn set_containers(
		&self,
		object: u32,
		containers: Vec<ContainerId>,
	) {
		if let Some(made) = self.objects.borrow_mut().get_mut(object as usize) {
			made.containers = containers;
		}
	}

	/// Tells the book where the object's picture is on the screen.
	pub fn set_picture_box(
		&self,
		object: u32,
		picture: Option<PictureBox>,
	) {
		if let Some(made) = self.objects.borrow_mut().get_mut(object as usize) {
			made.picture = picture;
		}
	}

	/// Where the object's picture is on the screen, when the picker has told.
	pub fn picture_box_of(
		&self,
		object: u32,
	) -> Option<PictureBox> {
		self.objects.borrow().get(object as usize)?.picture
	}
}
