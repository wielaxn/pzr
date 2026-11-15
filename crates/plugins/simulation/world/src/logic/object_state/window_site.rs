//! Windows as the squares hold them: where a window stands, what its sprite says about its other pictures, and which window a character at a
//! side of a square finds (spec `spec/sim/world-interaction.md` WI11, WI12, `spec/sim/doors-windows.md` W1).
//!
//! Reads only; the state is changed by the world's edits.

use super::ObjectState;
use super::window::WindowState;
use crate::objects::ObjectKind;
use crate::view::{ObjectRef, SpriteId, SquarePos, WorldView};

const WINDOW_NORTH_NAME: &str = "WindowN";
const WINDOW_WEST_NAME: &str = "WindowW";
/// The property that holds the tile number step from a shut window's picture to its open one; a window with none has no picture to open.
const OPEN_OFFSET_PROPERTY: &str = "OpenTileOffset";

/// Where a window is: the square that holds its edge, its place in that square's list, and which of the square's two edges it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSite {
	pub square: SquarePos,
	pub index: usize,
	pub north: bool,
}

/// What the picture a window shows says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSprite {
	pub id: SpriteId,
	/// The step in tile numbers from the shut picture to the open one, when the sprite has one.
	pub open_offset: Option<i32>,
}

/// A window found in a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowFound {
	pub site: WindowSite,
	pub sprite: WindowSprite,
	pub state: WindowState,
}

/// The window at this place of a square's list; `None` when the object there is not a window.
pub fn window_at(
	world: &dyn WorldView,
	square: SquarePos,
	index: usize,
) -> Option<WindowFound> {
	let object = world.square(square)?.object(index)?;
	window_of(world, square, index, object)
}

fn window_of(
	world: &dyn WorldView,
	square: SquarePos,
	index: usize,
	object: ObjectRef<'_>,
) -> Option<WindowFound> {
	if object.kind() != ObjectKind::Window {
		return None;
	}
	let ObjectState::Window(state) = object.state(world.tiles()) else {
		return None;
	};
	let sprite = window_sprite(world, object.sprite());
	Some(WindowFound {
		site: WindowSite {
			square,
			index,
			north: faces_north(world, sprite.id),
		},
		sprite,
		state,
	})
}

/// Whether the window is on the north edge of its square. Every picture of a window carries the window name of its side (the open and broken
/// pictures take the shut one's flags when the window is made).
fn faces_north(
	world: &dyn WorldView,
	sprite: SpriteId,
) -> bool {
	let has_name = |name: &str| {
		world.tiles().sprite(sprite).is_some_and(|definition| {
			definition.has_flag(name) || definition.property(name).is_some()
		})
	};
	let (north, west) = (has_name(WINDOW_NORTH_NAME), has_name(WINDOW_WEST_NAME));
	if north && west {
		!sprite_faces_west(world, sprite)
	} else {
		north
	}
}

/// A picture that carries both names (not made by the tile files) is taken for its facing property.
fn sprite_faces_west(
	world: &dyn WorldView,
	sprite: SpriteId,
) -> bool {
	world.tiles().sprite(sprite).and_then(|definition| definition.property("Facing")) == Some("W")
}

/// What the sprite says about a window's pictures.
pub fn window_sprite(
	world: &dyn WorldView,
	id: SpriteId,
) -> WindowSprite {
	let open_offset = world
		.tiles()
		.sprite(id)
		.and_then(|definition| definition.property(OPEN_OFFSET_PROPERTY))
		.and_then(|text| text.trim().parse::<i32>().ok())
		.filter(|offset| *offset != 0);
	WindowSprite {
		id,
		open_offset,
	}
}

/// The first window on the edge `north` (else west) of a square.
pub fn window_on_edge(
	world: &dyn WorldView,
	square: SquarePos,
	north: bool,
) -> Option<WindowFound> {
	let found = world.square(square)?;
	found
		.objects()
		.enumerate()
		.filter_map(|(index, object)| window_of(world, square, index, object))
		.find(|window| window.site.north == north)
}

/// The picture a window shows after it opens or shuts: the shown picture moved by the sprite's open step, forward to open and back to shut. `None`
/// when the sprite has no open picture or the table has no tile there (the window keeps its picture).
pub fn picture_after_flip(
	world: &dyn WorldView,
	window: &WindowFound,
	opens: bool,
) -> Option<SpriteId> {
	let offset = window.sprite.open_offset?;
	let tiles = world.tiles();
	let name = tiles.name(window.sprite.id);
	let (set, number) = name.rsplit_once('_')?;
	let number: i32 = number.parse().ok()?;
	let step = if opens {
		offset
	} else {
		-offset
	};
	tiles.id(&format!("{set}_{}", number + step))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::{FlatObject, FlatWorld, flat_catalog_with_values};

	fn world() -> FlatWorld {
		let catalog = flat_catalog_with_values(&[
			("floor_0", &["solidfloor"], &[]),
			("win_w_0", &["WindowW"], &[("OpenTileOffset", "2")]),
			("win_n_1", &["WindowN"], &[("OpenTileOffset", "2")]),
			("win_w_2", &["WindowW"], &[("OpenTileOffset", "2")]),
			("win_n_3", &["WindowN"], &[("OpenTileOffset", "2")]),
			("plain_w_10", &["WindowW"], &[]),
		]);
		let window = |name| FlatObject::of_kind(name, ObjectKind::Window);
		FlatWorld::new(catalog)
			.with_square((4, 4, 0), &[FlatObject::plain("floor_0"), window("win_w_0")])
			.with_square((6, 4, 0), &[FlatObject::plain("floor_0"), window("win_n_1")])
			.with_square((8, 4, 0), &[FlatObject::plain("floor_0"), window("plain_w_10")])
	}

	// spec: W1: a window sits on the north or the west edge of the square that holds it, by its sprite.
	#[test]
	fn a_window_is_found_on_the_edge_its_sprite_names() {
		let world = world();
		let west = window_on_edge(&world, SquarePos::new(4, 4, 0), false).expect("a west window");
		assert!(!west.site.north && west.site.index == 1);
		assert!(window_on_edge(&world, SquarePos::new(4, 4, 0), true).is_none());
		let north = window_on_edge(&world, SquarePos::new(6, 4, 0), true).expect("a north window");
		assert!(north.site.north);
	}

	// spec: WI11: the window opens by showing its other picture, a step of the sprite's open offset on; it shuts by the same step back; a sprite with no
	// open picture keeps its own.
	#[test]
	fn the_open_picture_is_the_open_step_on_and_the_shut_one_the_same_step_back() {
		let world = world();
		let shut = window_on_edge(&world, SquarePos::new(4, 4, 0), false).unwrap();
		let opened = picture_after_flip(&world, &shut, true).expect("an open picture");
		assert_eq!(world.tiles().name(opened), "win_w_2");
		let mut open = shut;
		open.sprite = window_sprite(&world, opened);
		let closed = picture_after_flip(&world, &open, false).expect("the shut picture");
		assert_eq!(world.tiles().name(closed), "win_w_0");
		let bare = window_on_edge(&world, SquarePos::new(8, 4, 0), false).unwrap();
		assert_eq!(picture_after_flip(&world, &bare, true), None);
	}
}
