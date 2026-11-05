//! Making a [`Frame`] from a shot: the squares the window shows, their sprites in drawing order, and the atlas.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::atlas::{Atlas, AtlasEntry, AtlasError, AtlasRect};
use super::region::tiles_in_window;
use super::sampling::snap_to_pixels;
use super::{Frame, KEY_RANGE, SpriteQuad, TileDraw};
use crate::projection::Camera;
use crate::scene::{SceneObjectKind, Shot};
use crate::sprites::{SpriteImage, SpriteLibrary};
use crate::world::vision::Viewpoint;
use crate::world::{WorldSource, plan_levels};

/// The highest level drawn (the tallest stock buildings have fewer levels).
const HIGHEST_DRAWN_LEVEL: i32 = 16;
/// Squares dark enough to be black are drawn with this light, and lit squares with the other.
const LIGHT_SEEN: f32 = 1.0;
const LIGHT_UNSEEN: f32 = 0.0;
/// Tile ids for the same-tile rule: 255 distinct values (1 to 255) along rows of tiles, repeated across the map. A tile's id is
/// the id of the tile west of it plus one (except once in 255 tiles), which the neighbour rule of the world pass relies on.
const TILE_ID_COUNT: i32 = 255;
/// One tile further south moves the id this far: two tiles of a window are never 255 ids apart.
const TILE_ID_ROW_STEP: i32 = 15;
/// Mixing a level into the id so tiles one level apart (whose frames overlap) differ.
const TILE_ID_LEVEL_MIX: i32 = 7;
/// Tie-breaking (draw-order.md O4b), in depth levels. A level above is this much nearer, so an exact tie between a sprite of
/// an upper level and one below goes to the upper one.
const TIE_BONUS_LEVELS_PER_FLOOR: f32 = 0.5;
/// The sprites of the roof-edge sheets (gutters and eaves) win exact ties against the walls of the neighbouring tiles; far below
/// one level, so no pair that differs by a whole level changes.
const TIE_BONUS_LEVELS_ROOF_EDGE: f32 = 0.25;
const ROOF_EDGE_SHEET_PREFIX: &str = "roofs_accents_";
/// On the ground level each tile step south is this much farther, so of two tiles one step apart in y with exactly equal depth
/// the northern one wins (upper levels: the later drawn one). Times the 16 rows of the tallest overlap it stays below
/// TIE_BONUS_LEVELS_ROOF_EDGE.
const TIE_BIAS_LEVELS_PER_ROW: f32 = 0.01;

/// What building the frame found, for the run's manifest.
#[derive(Debug, Clone, Default)]
pub struct FrameStats {
	/// Squares that had objects to draw.
	pub squares: usize,
	pub sprites_drawn: usize,
	/// Sprite names that have no image in the packs.
	pub missing_sprites: BTreeSet<String>,
	/// Scene objects that are in the draw list (extra tiles with an image).
	pub objects_drawn: usize,
	pub atlas_size: (u32, u32),
}

/// One square's sprite names, in drawing order.
struct SquareList {
	position: (i32, i32, i32),
	names: Vec<String>,
	/// How many of the names are scene objects (they count for the `objects_*` checks).
	scene_objects: Vec<String>,
	/// The second sprites of the square's lit lamps (lighting.md Li7).
	lamp_overlays: Vec<String>,
}

type DrawOrder = (i32, i32, i32);

/// Builds the frame of a shot.
pub fn build_frame(
	shot: &Shot,
	camera: &Camera,
	world: &mut WorldSource,
	library: &mut SpriteLibrary,
) -> Result<(Frame, FrameStats), AtlasError> {
	let window = (camera.width, camera.height);
	let camera = &camera.world_picture();
	let squares = gather_squares(shot, camera, world);
	library.load(
		squares
			.values()
			.flat_map(|s| s.names.iter().chain(&s.lamp_overlays).map(String::as_str)),
	);
	let mut stats = FrameStats {
		squares: squares.len(),
		..FrameStats::default()
	};
	let view = viewpoint_of(shot);
	let placed = place_sprites(
		&squares,
		camera,
		library,
		&view,
		shot.lighting_is_off(),
		&mut stats,
	);
	stats.objects_drawn = count_drawn_objects(&squares, library);
	let (frame, atlas_size) = assemble(camera, window, placed)?;
	stats.atlas_size = atlas_size;
	stats.sprites_drawn = frame.draws.len();
	Ok((frame, stats))
}

fn viewpoint_of(shot: &Shot) -> Viewpoint {
	let (x, y) = shot.settings.player_position();
	Viewpoint {
		x,
		y,
		level: shot.settings.z,
		facing: shot.settings.facing,
	}
}

/// The squares to draw by painter's order (level, then back to front), with the scene's extra tiles appended to
/// the square objects they sit on.
fn gather_squares(
	shot: &Shot,
	camera: &Camera,
	world: &mut WorldSource,
) -> BTreeMap<DrawOrder, SquareList> {
	let s = &shot.settings;
	let plan = plan_levels(world, s.x, s.y, s.z);
	let mut squares = BTreeMap::new();
	for level in s.z.min(0)..=HIGHEST_DRAWN_LEVEL {
		let candidates = tiles_in_window(camera, level);
		for &(x, y, _) in &candidates {
			world.ensure_chunk_of(x, y);
		}
		for (x, y, z) in candidates {
			if !plan.draws(world, x, y, z) {
				continue;
			}
			if let Some(contents) = world.square_at(x, y, z) {
				let list = SquareList {
					position: (x, y, z),
					names: contents.sprite_names(),
					scene_objects: Vec::new(),
					lamp_overlays: contents.lamp_overlays(),
				};
				squares.insert(draw_order(x, y, z), list);
			}
		}
	}
	for (x, y, z, sprite) in extra_tiles(shot) {
		let list = squares
			.entry(draw_order(x, y, z))
			.or_insert_with(|| SquareList {
				position: (x, y, z),
				names: Vec::new(),
				scene_objects: Vec::new(),
				lamp_overlays: Vec::new(),
			});
		list.names.push(sprite.clone());
	}
	for object in &shot.objects {
		let SceneObjectKind::Tile { sprite } = &object.kind else {
			continue;
		};
		if let Some(list) = squares.get_mut(&draw_order(object.x, object.y, object.z)) {
			list.scene_objects.push(sprite.clone());
		}
	}
	squares
}

/// Level first, then back to front (smaller x + y first), then left to right.
fn draw_order(x: i32, y: i32, z: i32) -> DrawOrder {
	(z, x + y, x)
}

/// The scene's `tile` objects and the phase's tiles, as (x, y, z, sprite).
fn extra_tiles(shot: &Shot) -> Vec<(i32, i32, i32, String)> {
	let objects = shot.objects.iter().filter_map(|o| match &o.kind {
		SceneObjectKind::Tile { sprite } => Some((o.x, o.y, o.z, sprite.clone())),
		_ => None,
	});
	let phase_tiles = shot
		.extra_tiles
		.iter()
		.map(|t| (t.x, t.y, t.z, t.sprite.clone()));
	objects.chain(phase_tiles).collect()
}

/// How many of the scene's tile objects have an image.
fn count_drawn_objects(
	squares: &BTreeMap<DrawOrder, SquareList>,
	library: &SpriteLibrary,
) -> usize {
	squares
		.values()
		.flat_map(|s| &s.scene_objects)
		.filter(|name| library.get(name).is_some())
		.count()
}

/// A sprite placed in the window, before it gets an atlas position.
struct PlacedSprite {
	image: Rc<SpriteImage>,
	tile: (i32, i32, i32),
	first_in_tile: bool,
	/// A lit lamp's second sprite: ordered like any sprite of its tile, at the depth of the tile's far edge.
	lamp_glow: bool,
	rect: crate::projection::PixelRect,
	light: f32,
}

fn place_sprites(
	squares: &BTreeMap<DrawOrder, SquareList>,
	camera: &Camera,
	library: &SpriteLibrary,
	view: &Viewpoint,
	lighting_off: bool,
	stats: &mut FrameStats,
) -> Vec<PlacedSprite> {
	let mut placed = Vec::new();
	for square in squares.values() {
		let (x, y, z) = square.position;
		let corner = camera.exact_position(f64::from(x), f64::from(y), f64::from(z));
		// With lighting switched off the stock client still blacks out squares the player never saw, and which
		// squares those are depends on where the session looked before. We light every square then (open
		// question R-fullbright, `spec/render/lighting.md` Li5).
		let light = if lighting_off || view.sees_square(x, y) {
			LIGHT_SEEN
		} else {
			LIGHT_UNSEEN
		};
		let mut first = true;
		for name in &square.names {
			let Some(image) = library.get(name) else {
				stats.missing_sprites.insert(name.clone());
				continue;
			};
			let offset = (f64::from(image.offset.0), f64::from(image.offset.1));
			let size = (f64::from(image.width), f64::from(image.height));
			let rect = snap_to_pixels(camera.sprite_rect(corner, offset, size));
			if !meets_window(&rect, camera) {
				continue;
			}
			placed.push(PlacedSprite {
				image,
				tile: square.position,
				first_in_tile: first,
				lamp_glow: false,
				rect,
				light,
			});
			first = false;
		}
		if view.sees_square_on(x, y, z) {
			place_lamp_overlays(square, corner, camera, library, &mut placed);
		}
	}
	placed
}

/// Li7: the lit lamps of a square draw their second sprite after the square's own sprites, at full strength, and a
/// nearer sprite (a roof) covers it like it covers the lamp.
fn place_lamp_overlays(
	square: &SquareList,
	corner: (f64, f64),
	camera: &Camera,
	library: &SpriteLibrary,
	placed: &mut Vec<PlacedSprite>,
) {
	for image in square.lamp_overlays.iter().filter_map(|n| library.get(n)) {
		let offset = (f64::from(image.offset.0), f64::from(image.offset.1));
		let size = (f64::from(image.width), f64::from(image.height));
		let rect = snap_to_pixels(camera.sprite_rect(corner, offset, size));
		if meets_window(&rect, camera) {
			placed.push(PlacedSprite {
				image,
				tile: square.position,
				first_in_tile: false,
				lamp_glow: true,
				rect,
				light: LIGHT_SEEN,
			});
		}
	}
}

fn meets_window(rect: &crate::projection::PixelRect, camera: &Camera) -> bool {
	rect.left < f64::from(camera.width)
		&& rect.left + rect.width > 0.0
		&& rect.top < f64::from(camera.height)
		&& rect.top + rect.height > 0.0
}

/// Packs the atlas and makes the draws.
fn assemble(
	camera: &Camera,
	window: (u32, u32),
	placed: Vec<PlacedSprite>,
) -> Result<(Frame, (u32, u32)), AtlasError> {
	let mut unique: Vec<&Rc<SpriteImage>> = Vec::new();
	let mut slot_of: BTreeMap<&str, usize> = BTreeMap::new();
	for sprite in &placed {
		slot_of
			.entry(sprite.image.name.as_str())
			.or_insert_with(|| {
				unique.push(&sprite.image);
				unique.len() - 1
			});
	}
	let entries: Vec<AtlasEntry<'_>> = unique
		.iter()
		.map(|i| AtlasEntry {
			width: i.width,
			height: i.height,
			rgba: &i.rgba,
			depth: i.depth.as_deref(),
		})
		.collect();
	let (atlas, rects) = Atlas::pack(&entries)?;
	let smallest_key = placed.iter().map(|p| tile_key(p.tile)).min().unwrap_or(0);
	let northmost_row = placed.iter().map(|p| p.tile.1).min().unwrap_or(0);
	let draws = placed
		.iter()
		.map(|p| {
			let rect = rects[slot_of[p.image.name.as_str()]];
			TileDraw {
				tile_id: tile_id(p.tile),
				west_tile_id: west_tile_id(p.tile),
				first_in_tile: p.first_in_tile,
				level: p.tile.2,
				lamp_glow: p.lamp_glow,
				quad: quad_of(p, rect, smallest_key, northmost_row),
			}
		})
		.collect();
	let size = (atlas.width, atlas.height);
	Ok((
		Frame {
			width: camera.width,
			height: camera.height,
			atlas,
			window,
			draws,
		},
		size,
	))
}

fn quad_of(
	sprite: &PlacedSprite,
	atlas: AtlasRect,
	smallest_key: i32,
	northmost_row: i32,
) -> SpriteQuad {
	let top_row = sprite.image.offset.1 as f32;
	let key = (tile_key(sprite.tile) - smallest_key) as f32;
	debug_assert!(
		key < KEY_RANGE,
		"depth keys of one frame must fit the key range"
	);
	SpriteQuad {
		rect: sprite.rect,
		atlas,
		frame_rows: (top_row, top_row + sprite.image.height as f32),
		tile_key: key,
		tie_bias_levels: tie_bias_levels(&sprite.image.name, sprite.tile, northmost_row),
		flat: sprite.image.depth.is_none() || sprite.lamp_glow,
		light: sprite.light,
	}
}

/// spec draw-order.md O2: the tile's part of the depth key, `x + y + 2 z`.
fn tile_key((x, y, z): (i32, i32, i32)) -> i32 {
	x + y + 2 * z
}

/// spec draw-order.md O4b: the small depth adjustment of a sprite that decides exact ties (see the constants).
fn tie_bias_levels(sprite_name: &str, tile: (i32, i32, i32), northmost_row: i32) -> f32 {
	let roof_edge = sprite_name.starts_with(ROOF_EDGE_SHEET_PREFIX);
	let (_, y, z) = tile;
	let southward = if z == 0 && roof_edge {
		(y - northmost_row) as f32
	} else {
		0.0
	};
	TIE_BONUS_LEVELS_PER_FLOOR * z as f32
		+ if roof_edge {
			TIE_BONUS_LEVELS_ROOF_EDGE
		} else {
			0.0
		}
		- TIE_BIAS_LEVELS_PER_ROW * southward
}

/// A number from 1 to 255 that differs between tiles near each other on screen.
fn tile_id((x, y, z): (i32, i32, i32)) -> u8 {
	let along = x + TILE_ID_ROW_STEP * y + TILE_ID_LEVEL_MIX * z;
	(1 + along.rem_euclid(TILE_ID_COUNT)) as u8
}

/// The id of the tile one step west (x - 1) on the same level, when this tile's id is that id plus one.
fn west_tile_id((x, y, z): (i32, i32, i32)) -> Option<u8> {
	let own = tile_id((x, y, z));
	let west = tile_id((x - 1, y, z));
	(own == west.wrapping_add(1)).then_some(west)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_depth_key_adds_both_coordinates_and_two_per_level() {
		assert_eq!(tile_key((10, 20, 0)), 30);
		assert_eq!(tile_key((10, 20, 1)), 32);
	}

	#[test]
	fn tiles_near_each_other_get_different_ids_and_no_id_is_zero() {
		let mut seen = BTreeSet::new();
		for dx in -7..=7 {
			for dy in -7..=7 {
				let id = tile_id((100 + dx, 200 + dy, 0));
				assert_ne!(id, 0);
				seen.insert(id);
			}
		}
		assert_eq!(seen.len(), 15 * 15);
		assert_ne!(tile_id((100, 200, 0)), tile_id((100, 200, 1)));
	}

	#[test]
	fn the_west_neighbour_of_a_tile_has_the_id_one_below_except_where_the_ids_wrap() {
		let wrapping = (0..TILE_ID_COUNT)
			.filter(|x| west_tile_id((*x, 0, 0)).is_none())
			.count();
		assert_eq!(wrapping, 1);
		let west = west_tile_id((100, 200, 0)).expect("these ids do not wrap");
		assert_eq!(west, tile_id((99, 200, 0)));
		assert_eq!(tile_id((100, 200, 0)), west + 1);
	}

	#[test]
	fn exact_ties_go_to_the_upper_level_and_to_the_roof_edge_sheet_and_among_roof_edges_to_the_northern_tile()
	 {
		let edge = |name: &str, tile| tie_bias_levels(name, tile, 0);
		assert!(edge("roofs_02_5", (5, 9, 1)) > edge("roofs_accents_01_22", (5, 9, 0)));
		assert!(
			edge("roofs_accents_01_22", (5, 9, 0)) > edge("walls_exterior_house_02_32", (5, 9, 0))
		);
		assert!(edge("roofs_accents_01_22", (5, 8, 0)) > edge("roofs_accents_01_22", (5, 9, 0)));
		assert!(
			edge("walls_exterior_house_02_32", (5, 9, 0))
				== edge("walls_exterior_house_02_32", (5, 8, 0))
		);
	}

	#[test]
	fn back_tiles_are_drawn_before_front_tiles_and_levels_bottom_up() {
		assert!(draw_order(10, 10, 0) < draw_order(10, 11, 0));
		assert!(draw_order(10, 11, 0) < draw_order(11, 11, 0));
		assert!(draw_order(50, 50, 0) < draw_order(0, 0, 1));
	}
}
