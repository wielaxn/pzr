//! The renderer's reading of the world: the squares `pz-world` holds, read through [`WorldView`], with the rules that only the
//! picture needs applied on top (stack offsets, passes, roles, tile overlays, open doors, lit lamps).
//!
//! The world itself is built, loaded and owned elsewhere (`pz-world`, the harness or the client). A [`RenderWorld`] is a cheap
//! bundle of borrows made for one picture: the world, the client-file tables of [`RenderTables`] and the doors to draw open.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use pz_data_tiles::Sprite;
use pz_world::{ObjectFlags, ObjectKind, ObjectRef, ObjectState, SquarePos, WorldView};

use super::contents::{ObjectSprites, SquareContents};
use crate::floor_items::ItemLooks;
use super::door_skins::DoorSkins;
use super::door_states::open_picture_of;
use super::gate_models::GateModels;
use super::swing_models::SwingModels;
use super::lamps::lit_lamp_overlay;
use super::light_lamps::has_a_building_square_near;
use super::neutral_lists::NeutralLists;
use super::overlays::OverlayTables;
use super::passes::{DrawPass, pass_of};
use super::roles::{ObjectRole, is_roof_overhang_sprite, role_of};
use super::snow_ground::SnowGround;
use super::square_cache::SquareFactsCache;
use super::stacking::height_offsets;
use super::tile_facts::{StackFacts, TileGeometry};
use super::trees::is_tree_sprite;

/// The doors that are open in the picture being made, by square (objects.md D4): the map holds every door closed.
pub type OpenDoors = HashSet<(i32, i32, i32)>;

/// The tile flags that make an object block the view (cutaway.md C14).
const VIEW_BLOCKING_FLAGS: [&str; 5] =
	["solid", "solidtrans", "container", "attachedE", "attachedS"];
/// The flag of a door picture that is the open one (objects.md D4).
const OPEN_DOOR_FLAG: &str = "open";
/// The tile property that makes a sprite take the sky's ambient as its light (`lighting-draw.md` LD6).
const FORCE_AMBIENT: &str = "ForceAmbient";

/// What the client files of an install say about tiles beyond their definitions: the geometry file, the door skins and the
/// overlay tables. They are presentation, not world state, so they live here and not in the world.
pub struct RenderTables {
	install: PathBuf,
	/// The model each item type shows on a floor, read from the scripts on first use (a picture with no floor item never reads them).
	item_looks: OnceLock<ItemLooks>,
	geometry: TileGeometry,
	door_skins: DoorSkins,
	gate_models: GateModels,
	swing_models: SwingModels,
	overlays: OverlayTables,
}

impl RenderTables {
	/// Reads the tables of an install; a missing file gives an empty table.
	pub fn open(install: &Path) -> RenderTables {
		RenderTables {
			install: install.to_path_buf(),
			item_looks: OnceLock::new(),
			geometry: TileGeometry::open(install),
			door_skins: DoorSkins::open(install),
			gate_models: GateModels::open(install),
			swing_models: SwingModels::open(install),
			overlays: OverlayTables::open(install),
		}
	}
}

impl RenderTables {
	/// The install the tables were read from.
	pub fn install(&self) -> &Path {
		&self.install
	}

	/// The look of every item type that lies on floors: read from the install's scripts the first time it is asked for, unless a host gave
	/// the scripts it has read already ([`RenderTables::use_item_looks`]).
	pub fn item_looks(&self) -> &ItemLooks {
		self.item_looks.get_or_init(|| ItemLooks::open(&self.install))
	}

	/// Gives the table of the scripts a host has read (mods included); ignored once the table exists.
	pub fn use_item_looks(
		&self,
		looks: ItemLooks,
	) {
		let _ = self.item_looks.set(looks);
	}
}

/// One world, the client-file tables and the open doors, borrowed for the making of one picture.
#[derive(Clone, Copy)]
pub struct RenderWorld<'a> {
	view: &'a dyn WorldView,
	tables: &'a RenderTables,
	open_doors: Option<&'a OpenDoors>,
	facts: Option<&'a SquareFactsCache>,
	translucent_objects_are_ordinary: bool,
	snow: Option<SnowGround<'a>>,
}

impl<'a> RenderWorld<'a> {
	/// The world as the renderer reads it, with every door closed as the map holds them.
	pub fn new(
		view: &'a dyn WorldView,
		tables: &'a RenderTables,
	) -> RenderWorld<'a> {
		RenderWorld {
			view,
			tables,
			open_doors: None,
			facts: None,
			translucent_objects_are_ordinary: false,
			snow: None,
		}
	}

	/// Lays snow tiles on the ground squares that carry snow at this ground's target (WD10). The kept squares of a cache know nothing of the
	/// snow, so a world with snow keeps none.
	pub fn with_snow(
		self,
		snow: SnowGround<'a>,
	) -> RenderWorld<'a> {
		RenderWorld {
			snow: Some(snow),
			..self
		}
	}

	/// Paints furniture and other translucent tiles in square order with the ordinary objects (`RenderRules`), instead of in the
	/// late pass.
	pub fn with_translucent_objects_ordinary(
		self,
		ordinary: bool,
	) -> RenderWorld<'a> {
		RenderWorld {
			translucent_objects_are_ordinary: ordinary,
			..self
		}
	}

	/// Draws the doors listed as open (objects.md D4 to D8); the doors not listed stay closed.
	pub fn with_open_doors(
		self,
		open_doors: &'a OpenDoors,
	) -> RenderWorld<'a> {
		RenderWorld {
			open_doors: Some(open_doors),
			..self
		}
	}

	/// Keeps the cut-away facts of squares in `cache` from picture to picture. Only a world with no open doors uses it: the facts of a
	/// square depend on the doors drawn open.
	pub fn with_facts_cache(
		self,
		cache: &'a SquareFactsCache,
	) -> RenderWorld<'a> {
		RenderWorld {
			facts: Some(cache),
			..self
		}
	}

	/// The cache that serves `world_square`, when this world may use one.
	pub(super) fn facts_cache(&self) -> Option<&'a SquareFactsCache> {
		self.facts.filter(|_| self.open_doors.is_none() && self.snow.is_none())
	}

	/// Whether furniture and other translucent tiles are ordinary objects in this picture (`RenderRules`).
	pub fn translucent_objects_are_ordinary(&self) -> bool {
		self.translucent_objects_are_ordinary
	}

	/// The lamps' light kept from picture to picture, when this world keeps its squares.
	pub fn lamp_fields(&self) -> Option<&'a super::lamp_field_cache::LampFieldCache> {
		self.facts_cache().map(|cache| &cache.lamp_fields)
	}

	/// The plain lists of sprites kept from picture to picture, when this world keeps its squares.
	pub fn neutral_lists(&self) -> Option<&'a NeutralLists> {
		self.facts_cache().map(|cache| &cache.lists)
	}

	/// The squares listed as having an open door, on every level.
	pub fn open_door_places(&self) -> impl Iterator<Item = SquarePos> + '_ {
		self.open_doors.into_iter().flatten().map(|&place| SquarePos::from(place))
	}

	/// Whether the picture shows an open door on the square: it is listed open and its door has an open picture.
	pub fn shows_an_open_door(
		&self,
		pos: SquarePos,
	) -> bool {
		self.square_at(pos.x, pos.y, pos.z)
			.is_some_and(|square| square.objects.iter().any(|object| object.door_open))
	}

	/// The world being read.
	pub fn view(&self) -> &'a dyn WorldView {
		self.view
	}

	/// The closed west-edge door sprites and the pictures the stock's door models show (objects.md D2a).
	pub fn door_skins(&self) -> &'a DoorSkins {
		&self.tables.door_skins
	}

	/// The gate and fence-door tiles the stock draws from a model, and the picture of each (objects.md D2a, models-scene.md MS22).
	pub fn gate_models(&self) -> &'a GateModels {
		&self.tables.gate_models
	}

	/// The doors and gates whose objects swing when toggled, and the model of each at a time of its clip (object-animations.md OA3, OA4).
	pub fn swing_models(&self) -> &'a SwingModels {
		&self.tables.swing_models
	}

	/// The definition of the sprite with this name.
	pub fn sprite_named(
		&self,
		name: &str,
	) -> Option<&'a Sprite> {
		let tiles = self.view.tiles();
		tiles.sprite(tiles.id(name)?)
	}

	/// The pass that paints a sprite a scene adds as an object of its own (a plain object, so only its tile's geometry counts).
	pub fn pass_of_plain_sprite(
		&self,
		sprite_name: &str,
	) -> DrawPass {
		self.pass_of_tile(None, sprite_name)
	}

	/// The square at (x, y, z), `None` when its chunk is not loaded or the square does not exist.
	pub fn square_at(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<Arc<SquareContents>> {
		let pos = SquarePos::new(x, y, z);
		match self.facts_cache() {
			Some(cache) => {
				cache.contents_of(self.view, pos, self.translucent_objects_are_ordinary, || {
					self.read_square(x, y, z)
				})
			}
			None => self.read_square(x, y, z).map(Arc::new),
		}
	}

	fn read_square(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<SquareContents> {
		let pos = SquarePos::new(x, y, z);
		let square = self.view.square(pos)?;
		let objects = square
			.objects()
			.enumerate()
			.map(|(index, object)| self.object_sprites(object, pos, index))
			.collect();
		let objects = self.with_open_doors_shown(objects, (x, y, z));
		let objects = self.with_tile_overlays(objects, (x, y, z));
		let objects = self.with_snow_tiles(objects, (x, y, z));
		Some(SquareContents {
			objects: self.stacked_and_layered(objects),
		})
	}

	fn object_sprites(
		&self,
		object: ObjectRef<'_>,
		pos: SquarePos,
		index: usize,
	) -> ObjectSprites {
		let tiles = self.view.tiles();
		let from_map = !object.flags().has(ObjectFlags::FROM_EROSION);
		let kind = from_map.then(|| object.kind());
		let shown = tiles.name(object.sprite()).to_owned();
		let state = self.view.object_state(object);
		let has_power = has_a_building_square_near(self.view, pos);
		let lamp_overlay =
			kind.and_then(|kind| lit_lamp_overlay(tiles, kind, object.sprite(), state, has_power));
		let mut sprites = ObjectSprites {
			role: self.role_of_sprite(kind, &shown),
			shown,
			attached: object.attached().iter().map(|&id| tiles.name(id).to_owned()).collect(),
			lamp_overlay,
			lift_units: 0,
			kind,
			pass: DrawPass::Ordinary,
			is_tree: false,
			near_fade: false,
			grid_offset: None,
			door_open: false,
			roof_overhang: false,
			ambient_lit: false,
			source_index: Some(index),
		};
		sprites.is_tree = self.sprite_named(&sprites.shown).is_some_and(is_tree_sprite);
		sprites.roof_overhang =
			self.sprite_named(&sprites.shown).is_some_and(is_roof_overhang_sprite);
		sprites.ambient_lit =
			self.sprite_named(&sprites.shown).is_some_and(|sprite| sprite.has_flag(FORCE_AMBIENT));
		if kind == Some(ObjectKind::Door) && matches!(state, ObjectState::Door(door) if door.open) {
			self.show_open_picture(&mut sprites);
		}
		sprites
	}

	/// objects.md D4: a door that is open shows the open picture of its sheet (when the sheet has one: the picture carries the flag `open`).
	fn with_open_doors_shown(
		&self,
		mut objects: Vec<ObjectSprites>,
		place: (i32, i32, i32),
	) -> Vec<ObjectSprites> {
		if !self.open_doors.is_some_and(|doors| doors.contains(&place)) {
			return objects;
		}
		for object in &mut objects {
			if matches!(object.kind, Some(ObjectKind::Door)) {
				self.show_open_picture(object);
			}
		}
		objects
	}

	/// Makes a door object show the open picture of its sheet, when it has one and is not showing it already.
	fn show_open_picture(
		&self,
		object: &mut ObjectSprites,
	) {
		if self.is_open_picture(&object.shown) {
			return;
		}
		let open_picture = open_picture_of(&object.shown).filter(|name| self.is_open_picture(name));
		if let Some(name) = open_picture {
			object.role = self.role_of_sprite(object.kind, &name);
			object.shown = name;
			object.door_open = true;
		}
	}

	/// Whether the sprite with this name is the picture of an open door.
	fn is_open_picture(
		&self,
		name: &str,
	) -> bool {
		self.sprite_named(name).is_some_and(|sprite| sprite.has_flag(OPEN_DOOR_FLAG))
	}

	/// overlays.md V3 to V6: the overlay sprite the tables choose for an object goes to the front of its attached sprites; one that
	/// belongs to a table top is dropped when a later object of the square is a table or a table top.
	fn with_tile_overlays(
		&self,
		mut objects: Vec<ObjectSprites>,
		place: (i32, i32, i32),
	) -> Vec<ObjectSprites> {
		let stands_on: Vec<bool> = objects
			.iter()
			.map(|object| {
				let facts = self.stack_facts(&object.shown);
				facts.is_table || facts.is_table_top
			})
			.collect();
		for (index, object) in objects.iter_mut().enumerate() {
			let covered = stands_on[index + 1..].iter().any(|&on| on);
			let overlay = self.tables.overlays.overlay_for(&object.shown, place, covered);
			if let Some(overlay) = overlay {
				object.attached.insert(0, overlay.to_owned());
			}
		}
		objects
	}

	/// WD10: the snow tiles of a ground square lie on its floor, before the objects that stand on it.
	fn with_snow_tiles(
		&self,
		mut objects: Vec<ObjectSprites>,
		(x, y, z): (i32, i32, i32),
	) -> Vec<ObjectSprites> {
		let Some(snow) = self.snow.as_ref().filter(|_| z == 0) else {
			return objects;
		};
		let floors = objects.iter().take_while(|object| object.role == ObjectRole::Floor).count();
		for (offset, name) in snow.tiles_of(self.view, x, y).into_iter().enumerate() {
			let tile = ObjectSprites::plain_floor(name);
			objects.insert(floors.max(1).min(objects.len()) + offset, tile);
		}
		objects
	}

	/// Gives the objects of a square their stack offsets (objects.md P2) and their pass (T1).
	fn stacked_and_layered(
		&self,
		mut objects: Vec<ObjectSprites>,
	) -> Vec<ObjectSprites> {
		let facts: Vec<StackFacts> =
			objects.iter().map(|object| self.stack_facts(&object.shown)).collect();
		let offsets = height_offsets(&facts);
		for (object, offset) in objects.iter_mut().zip(offsets) {
			object.lift_units = offset;
			object.pass = self.pass_of_tile(object.kind, &object.shown);
			object.near_fade =
				object.role == ObjectRole::Other && self.blocks_the_view(&object.shown);
			object.grid_offset = self.grid_offset_of(&object.shown);
		}
		objects
	}

	fn pass_of_tile(
		&self,
		kind: Option<ObjectKind>,
		sprite_name: &str,
	) -> DrawPass {
		pass_of(
			kind,
			self.tables.geometry.is_translucent(sprite_name),
			self.translucent_objects_are_ordinary,
		)
	}

	/// The place of a sprite in its sprite grid when the grid has more than one square.
	fn grid_offset_of(
		&self,
		sprite_name: &str,
	) -> Option<(i32, i32)> {
		let grid = self.sprite_named(sprite_name)?.grid.as_ref()?;
		(grid.width > 1 || grid.height > 1).then_some((grid.x, grid.y))
	}

	/// C14: a solid object, a container, or a piece attached to a south or east wall.
	fn blocks_the_view(
		&self,
		sprite_name: &str,
	) -> bool {
		self.sprite_named(sprite_name)
			.is_some_and(|sprite| VIEW_BLOCKING_FLAGS.iter().any(|flag| sprite.has_flag(flag)))
	}

	fn role_of_sprite(
		&self,
		kind: Option<ObjectKind>,
		name: &str,
	) -> ObjectRole {
		self.sprite_named(name).map_or(ObjectRole::Other, |sprite| role_of(kind, name, sprite))
	}

	fn stack_facts(
		&self,
		sprite_name: &str,
	) -> StackFacts {
		match self.sprite_named(sprite_name) {
			Some(sprite) => StackFacts::of_sprite(sprite_name, sprite, &self.tables.geometry),
			None => StackFacts::default(),
		}
	}
}
