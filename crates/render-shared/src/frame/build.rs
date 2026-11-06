//! Making a [`Frame`] from a shot: the squares the window shows, their sprites in drawing order, and the atlas.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::atlas::{Atlas, AtlasDelta, AtlasEntry, AtlasError, AtlasPacker, AtlasRect, upload_of};
use super::cutaway_plan::{CutawayPlan, plan_cutaway};
use super::furniture_order::{LateCandidate, paints_late};
use super::gather::{SquareList, draw_order, gather_squares};
use super::placement::{DepthReferences, MappedFrame, PictureMap, Placement, WorldRect};
use super::sampling::snap_to_pixels;
use super::tree_depth::TreeSprites;
use super::{Frame, KEY_RANGE, SpriteQuad, TileDraw};
use crate::projection::Camera;
use crate::rules::RenderRules;
use crate::scene::Shot;
use crate::sprites::{SpriteImage, SpriteLibrary, close_depth_holes};
use crate::stopwatch::{Lap, Stopwatch};
use crate::world::vision::Viewpoint;
use pz_world::SquarePos;

use crate::world::{DrawPass, DrawnSprite, RenderWorld, SightSource};

/// The highest level drawn (the tallest stock buildings have fewer levels).
pub(super) const HIGHEST_DRAWN_LEVEL: i32 = 16;
/// Squares dark enough to be black are drawn with this light, and lit squares with the other.
const LIGHT_SEEN: f32 = 1.0;
const LIGHT_UNSEEN: f32 = 0.0;
/// Tile ids for the same-tile rule: 255 distinct values (1 to 255) along rows of tiles, repeated across the map. Tiles within 14
/// squares of each other in x and y never share an id, so the tall sprites of the jumbo trees do not meet their own id.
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

/// edges-and-shadows.md E3: the stock draws the objects of the late pass this far below their whole-pixel place (a fit on the oracle's
/// frames: 0.44 over the hedge blocks of `r_ero_c`, 0.40 to 0.45 on the pallet and the flowering bush of `r_tree_far`).
const LATE_PASS_SHIFT_PIXELS: f32 = 0.44;

/// One height unit is 1/96 of a level, and a level is 192 pixels (projection.md W1): 2 pixels.
const PIXELS_PER_HEIGHT_UNIT: i32 = 2;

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
	/// The cut-away walls of the picture.
	pub cutaway: CutawayPlan,
	/// How long each step of building the frame took.
	pub phases: Vec<Lap>,
}

/// Where the sprites of a frame get their place in the atlas.
pub enum AtlasSource<'a> {
	/// A new atlas holding exactly the frame's sprites (the harness path: one frame, one atlas).
	PerFrame,
	/// An atlas that lasts: the frame carries only the sprites the atlas does not hold yet.
	Persistent(&'a mut AtlasPacker),
}

/// The sprites of a picture placed and in drawing order, before they get a place in the atlas.
struct PlacedPicture {
	/// The world picture's camera (zoom 1, the picture's size).
	camera: Camera,
	window: (u32, u32),
	sprites: Vec<PlacedSprite>,
	stats: FrameStats,
	watch: Stopwatch,
}

/// Builds the frame of a shot. `rules` say which stock quirks the picture reproduces (`RenderRules::FAITHFUL` for parity).
pub fn build_frame(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	sight: &dyn SightSource,
	rules: &RenderRules,
) -> Result<(Frame, FrameStats), AtlasError> {
	let placed = place_picture(shot, camera, world, library, sight, rules);
	let (frame, stats, _map) = finish_frame(placed, rules, AtlasSource::PerFrame, None)?;
	Ok((frame, stats))
}

/// What a frame that is to be reused needs besides the picture itself.
pub struct CanvasSettings<'a> {
	/// The atlas the frame's sprites go in, which lasts from frame to frame.
	pub atlas: &'a mut AtlasPacker,
	/// Depth references to use instead of the frame's own (see [`DepthReferences`]).
	pub references: Option<DepthReferences>,
}

/// Builds a frame whose atlas lasts, with the map of its sprites (for telling later whether it can stand in for another camera's picture).
pub fn build_mapped_frame(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	sight: &dyn SightSource,
	rules: &RenderRules,
	settings: CanvasSettings<'_>,
) -> Result<MappedFrame, AtlasError> {
	let placed = place_picture(shot, camera, world, library, sight, rules);
	let (frame, stats, map) = finish_frame(
		placed,
		rules,
		AtlasSource::Persistent(settings.atlas),
		settings.references,
	)?;
	Ok(MappedFrame { frame, stats, map })
}

/// What it takes to make a canvas drawn earlier show the picture of a new camera.
pub enum CanvasChange {
	/// The canvas already holds this picture.
	Unchanged(PictureMap),
	/// Draw `frame` over `region` of the canvas.
	Redraw(Box<CanvasRedraw>),
	/// The picture cannot be had by redrawing a part (a depth key outside the canvas's range): draw it whole.
	DrawWhole,
}

/// The part of a canvas to draw again.
pub struct CanvasRedraw {
	/// The sprites of the new picture that meet the region, in drawing order, made with the depth references of the canvas.
	pub frame: Frame,
	/// The rectangle of the world that changed.
	pub region: WorldRect,
	/// The whole new picture.
	pub map: PictureMap,
	pub stats: FrameStats,
}

/// Works out how a canvas whose sprites are `previous` becomes the picture of `camera` (a rectangle as large as the canvas, at the same
/// place): which part changed and the sprites that meet it. The depth references of the canvas stay, so what is not redrawn stays right.
#[allow(clippy::too_many_arguments)]
pub fn change_mapped_frame(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	sight: &dyn SightSource,
	rules: &RenderRules,
	atlas: &mut AtlasPacker,
	previous: &PictureMap,
) -> Result<CanvasChange, AtlasError> {
	let mut placed = place_picture(shot, camera, world, library, sight, rules);
	let mut map = picture_map(&placed);
	map.references = previous.references;
	let Some(region) = previous.changed_region(&map) else {
		return Ok(CanvasChange::Unchanged(map));
	};
	if !depth_keys_fit(&placed.sprites, map.references) {
		return Ok(CanvasChange::DrawWhole);
	}
	let in_canvas = WorldRect {
		left: region.left - map.area.left,
		top: region.top - map.area.top,
		width: region.width,
		height: region.height,
	};
	placed
		.sprites
		.retain(|sprite| sprite_meets(&sprite.rect, &in_canvas));
	let depth_rules = DepthRules {
		rules: *rules,
		trees: TreeSprites::stock(),
	};
	let (frame, atlas_size) = assemble(
		&placed.camera,
		placed.window,
		placed.sprites,
		&depth_rules,
		AtlasSource::Persistent(atlas),
		map.references,
	)?;
	placed.watch.lap("atlas and draws");
	let mut stats = placed.stats;
	stats.phases = placed.watch.into_laps();
	stats.atlas_size = atlas_size;
	stats.sprites_drawn = frame.draws.len();
	Ok(CanvasChange::Redraw(Box::new(CanvasRedraw {
		frame,
		region,
		map,
		stats,
	})))
}

/// Whether every sprite's depth key, counted from the references, lies in the frame's key range.
fn depth_keys_fit(sprites: &[PlacedSprite], references: DepthReferences) -> bool {
	sprites.iter().all(|sprite| {
		let key = tile_key(sprite.tile) - references.smallest_key;
		(0..KEY_RANGE as i32).contains(&key)
	})
}

/// Whether the sprite's rectangle (in the canvas's pixels) shares a pixel with the region (in the same pixels).
fn sprite_meets(rect: &crate::projection::PixelRect, region: &WorldRect) -> bool {
	rect.left < region.right() as f64
		&& rect.left + rect.width > region.left as f64
		&& rect.top < region.bottom() as f64
		&& rect.top + rect.height > region.top as f64
}

/// The map of the sprites of a picture, without the atlas and the draws: what a picture of this camera would hold.
pub fn map_picture(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	sight: &dyn SightSource,
	rules: &RenderRules,
) -> PictureMap {
	let mut placed = place_picture(shot, camera, world, library, sight, rules);
	placed.watch.lap("order");
	let mut map = picture_map(&placed);
	map.phases = placed.watch.into_laps();
	map
}

fn place_picture(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	sight: &dyn SightSource,
	rules: &RenderRules,
) -> PlacedPicture {
	let mut watch = Stopwatch::start();
	let window = (camera.width, camera.height);
	let world = &world.with_translucent_objects_ordinary(rules.translucent_objects_are_ordinary);
	let cutaway = plan_cutaway(shot, camera, world, sight);
	watch.lap("cutaway plan");
	let camera = camera.world_picture();
	let squares = gather_squares(shot, &camera, world, library, &cutaway, rules, &mut watch);
	let mut stats = FrameStats {
		squares: squares.len(),
		cutaway,
		..FrameStats::default()
	};
	let view = viewpoint_of(shot);
	let placed = place_sprites(
		&squares,
		&camera,
		&view,
		shot.lighting_is_off(),
		rules,
		&mut stats,
	);
	watch.lap("place sprites");
	stats.objects_drawn = count_drawn_objects(&squares, library);
	PlacedPicture {
		camera,
		window,
		sprites: in_pass_order(placed),
		stats,
		watch,
	}
}

fn picture_map(placed: &PlacedPicture) -> PictureMap {
	let whole = |value: f64| value.round() as i64;
	let placements = placed
		.sprites
		.iter()
		.map(|p| Placement {
			image: p.image.clone(),
			tile: p.tile,
			left: whole(p.rect.left),
			top: whole(p.rect.top),
			width: whole(p.rect.width),
			height: whole(p.rect.height),
			pass: p.pass,
			alpha: p.alpha,
			light: p.light,
			lamp_glow: p.lamp_glow,
			late_shifted: p.late_shifted,
			first_in_tile: p.first_in_tile,
		})
		.collect();
	PictureMap {
		references: DepthReferences {
			smallest_key: placed
				.sprites
				.iter()
				.map(|p| tile_key(p.tile))
				.min()
				.unwrap_or(0),
			northmost_row: placed.sprites.iter().map(|p| p.tile.1).min().unwrap_or(0),
		},
		area: WorldRect {
			left: placed.camera.offset_x,
			top: placed.camera.offset_y,
			width: i64::from(placed.camera.width),
			height: i64::from(placed.camera.height),
		},
		placements,
		phases: Vec::new(),
	}
}

fn finish_frame(
	mut placed: PlacedPicture,
	rules: &RenderRules,
	atlas: AtlasSource<'_>,
	references: Option<DepthReferences>,
) -> Result<(Frame, FrameStats, PictureMap), AtlasError> {
	let mut map = picture_map(&placed);
	if let Some(references) = references {
		// Only the northmost row is taken over: the canvas holds sprites north of the exact picture's smallest key, which would count
		// below zero and lose their depth order.
		map.references.northmost_row = references.northmost_row;
	}
	let depth_rules = DepthRules {
		rules: *rules,
		trees: TreeSprites::stock(),
	};
	let (frame, atlas_size) = assemble(
		&placed.camera,
		placed.window,
		placed.sprites,
		&depth_rules,
		atlas,
		map.references,
	)?;
	placed.watch.lap("atlas and draws");
	let mut stats = placed.stats;
	stats.phases = placed.watch.into_laps();
	stats.atlas_size = atlas_size;
	stats.sprites_drawn = frame.draws.len();
	Ok((frame, stats, map))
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

/// How many of the scene's tile objects have an image.
fn count_drawn_objects(squares: &[SquareList], library: &SpriteLibrary) -> usize {
	squares
		.iter()
		.flat_map(|s| &s.scene_objects)
		.filter(|name| library.get(name).is_some())
		.count()
}

/// A sprite placed in the window, before it gets an atlas position.
struct PlacedSprite {
	image: Arc<SpriteImage>,
	tile: (i32, i32, i32),
	first_in_tile: bool,
	/// The pass of its level that paints it (objects.md T1).
	pass: DrawPass,
	alpha: f32,
	/// A lit lamp's second sprite: ordered like any sprite of its tile, at the depth of the tile's far edge.
	lamp_glow: bool,
	/// Drawn each frame in the stock, 0.44 pixel low (edges-and-shadows.md E3a).
	late_shifted: bool,
	rect: crate::projection::PixelRect,
	light: f32,
}

fn place_sprites(
	squares: &[SquareList],
	camera: &Camera,
	view: &Viewpoint,
	lighting_off: bool,
	rules: &RenderRules,
	stats: &mut FrameStats,
) -> Vec<PlacedSprite> {
	let mut placed = Vec::new();
	let covering_pieces = pieces_covering_the_player(squares, camera, view);
	let furniture_stays_late = furniture_in_the_late_pass(squares, camera, rules);
	for square in squares {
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
		let mut first_ordinary = true;
		let mut after_late_furniture = false;
		let mut late_in_square = false;
		let list = &square.sprites;
		for (index, sprite) in list.sprites.iter().enumerate() {
			let Some(image) = list.images[index].clone() else {
				stats.missing_sprites.insert(sprite.name.clone());
				continue;
			};
			let rect = shifted(
				placed_rect(camera, corner, &image, sprite.lift_units),
				sprite.shift_pixels,
			);
			let near = sprite.near_fade
				&& (covers_the_player(square.position, &rect, camera, view)
					|| piece_key(sprite, square.position)
						.is_some_and(|key| covering_pieces.contains(&key)));
			let furniture_is_late = sprite.pass == DrawPass::FurnitureInSquareOrder
				&& furniture_stays_late.contains(&(square.position, index));
			let (pass, alpha) = if near {
				(DrawPass::Late, sprite.alpha.min(NEAR_PLAYER_ALPHA))
			} else if furniture_is_late || after_late_furniture {
				(DrawPass::Late, sprite.alpha)
			} else {
				(sprite.pass.settled(), sprite.alpha)
			};
			after_late_furniture |= furniture_is_late;
			late_in_square |= pass.is_late();
			let first_in_tile = first_ordinary && !pass.is_late();
			first_ordinary &= pass.is_late();
			// A sprite outside the window still decides for the later sprites of its square (Q115), so the picture of a crop
			// is the same in a window of any size and a held canvas agrees with the exact picture at the window's edge.
			if !meets_window(&rect, camera) {
				continue;
			}
			let late_shifted = sprite.late_shifted || near || furniture_is_late;
			placed.push(PlacedSprite {
				image,
				tile: square.position,
				first_in_tile,
				pass,
				alpha,
				lamp_glow: false,
				late_shifted,
				rect,
				light,
			});
		}
		if view.sees_square_on(x, y, z) {
			place_lamp_overlays(square, corner, camera, late_in_square, &mut placed);
		}
	}
	placed
}

/// The furniture of the square order (`DrawPass::FurnitureInSquareOrder`) that goes back to the late pass because it meets another late
/// sprite of another square, by square and place in the square's list (Q115). Only the look-only rule `translucent_objects_are_ordinary`
/// makes furniture of the square order; without it no sprite can go back.
fn furniture_in_the_late_pass(
	squares: &[SquareList],
	camera: &Camera,
	rules: &RenderRules,
) -> BTreeSet<((i32, i32, i32), usize)> {
	if !rules.translucent_objects_are_ordinary {
		return BTreeSet::new();
	}
	let mut places = Vec::new();
	let mut candidates = Vec::new();
	for square in squares {
		let corner = camera.exact_position(
			f64::from(square.position.0),
			f64::from(square.position.1),
			f64::from(square.position.2),
		);
		let list = &square.sprites;
		for (index, sprite) in list.sprites.iter().enumerate() {
			let is_furniture = sprite.pass == DrawPass::FurnitureInSquareOrder;
			let Some(image) = list.images[index]
				.clone()
				.filter(|_| is_furniture || sprite.pass.is_late())
			else {
				continue;
			};
			let rect = shifted(
				placed_rect(camera, corner, &image, sprite.lift_units),
				sprite.shift_pixels,
			);
			places.push((square.position, index));
			candidates.push(LateCandidate {
				tile: square.position,
				rect,
				image,
				is_furniture,
			});
		}
	}
	let late = paints_late(&candidates);
	places
		.into_iter()
		.zip(late)
		.filter_map(|(place, late)| late.then_some(place))
		.collect()
}

/// Where a sprite lands in the window: its square's corner, the sprite's own place in its frame, lifted by its stack offset.
fn placed_rect(
	camera: &Camera,
	corner: (f64, f64),
	image: &SpriteImage,
	lift_units: i32,
) -> crate::projection::PixelRect {
	lifted(
		snap_to_pixels(camera.sprite_rect(corner, sprite_offset(image), sprite_size(image))),
		lift_units,
	)
}

fn shifted(
	mut rect: crate::projection::PixelRect,
	(right, down): (i32, i32),
) -> crate::projection::PixelRect {
	rect.left += f64::from(right);
	rect.top += f64::from(down);
	rect
}

/// A piece of furniture of several squares: its sheet and the corner of its sprite grid.
type PieceKey = (String, i32, i32, i32);

fn piece_key(sprite: &DrawnSprite, (x, y, z): (i32, i32, i32)) -> Option<PieceKey> {
	let (grid_x, grid_y) = sprite.grid_offset?;
	let sheet = sprite
		.name
		.rsplit_once('_')
		.map_or(sprite.name.as_str(), |(sheet, _)| sheet);
	Some((sheet.to_owned(), x - grid_x, y - grid_y, z))
}

/// C14: the pieces of several squares (a bed) that have a part covering the player's picture; the whole piece fades with it. Only the
/// squares of [`near_player_places`] can have a part that covers it.
fn pieces_covering_the_player(
	squares: &[SquareList],
	camera: &Camera,
	view: &Viewpoint,
) -> BTreeSet<PieceKey> {
	let mut covering = BTreeSet::new();
	for square in near_player_squares(squares, view) {
		let (x, y, z) = square.position;
		let corner = camera.exact_position(f64::from(x), f64::from(y), f64::from(z));
		let list = &square.sprites;
		for (index, sprite) in list.sprites.iter().enumerate().filter(|(_, s)| s.near_fade) {
			let (Some(key), Some(image)) = (
				piece_key(sprite, square.position),
				list.images[index].as_ref(),
			) else {
				continue;
			};
			let rect = placed_rect(camera, corner, image, sprite.lift_units);
			if covers_the_player(square.position, &rect, camera, view) {
				covering.insert(key);
			}
		}
	}
	covering
}

/// The squares of the list that are near the player in the sense of [`near_player_places`].
fn near_player_squares<'a>(
	squares: &'a [SquareList],
	view: &Viewpoint,
) -> impl Iterator<Item = &'a SquareList> {
	near_player_places(view)
		.into_iter()
		.filter_map(move |(x, y, z)| {
			let at = squares
				.binary_search_by_key(&draw_order(x, y, z), |s| {
					draw_order(s.position.0, s.position.1, s.position.2)
				})
				.ok()?;
			Some(&squares[at])
		})
}

/// Li7: the lit lamps of a square draw their second sprite after the square's own sprites, at full strength, and a
/// nearer sprite (a roof) covers it like it covers the lamp.
fn place_lamp_overlays(
	square: &SquareList,
	corner: (f64, f64),
	camera: &Camera,
	square_has_late_sprite: bool,
	placed: &mut Vec<PlacedSprite>,
) {
	let list = &square.sprites;
	for (image, lift_units, pass) in list.overlays.iter().enumerate().filter_map(|(index, o)| {
		let pass = match o.pass {
			DrawPass::FurnitureInSquareOrder if square_has_late_sprite => DrawPass::Late,
			pass => pass.settled(),
		};
		Some((list.overlay_images[index].clone()?, o.lift_units, pass))
	}) {
		let placement = camera.sprite_rect(corner, sprite_offset(&image), sprite_size(&image));
		let rect = lifted(snap_to_pixels(placement), lift_units);
		if meets_window(&rect, camera) {
			placed.push(PlacedSprite {
				image,
				tile: square.position,
				first_in_tile: false,
				pass,
				alpha: 1.0,
				lamp_glow: true,
				late_shifted: false,
				rect,
				light: LIGHT_SEEN,
			});
		}
	}
}

fn sprite_offset(image: &SpriteImage) -> (f64, f64) {
	(f64::from(image.offset.0), f64::from(image.offset.1))
}

fn sprite_size(image: &SpriteImage) -> (f64, f64) {
	(f64::from(image.width), f64::from(image.height))
}

/// C14: an object that covers the picture of the player is drawn with this alpha.
const NEAR_PLAYER_ALPHA: f32 = 0.66;
/// C14: the box above the player's feet, in pixels: 128 wide, 256 high.
const PLAYER_BOX_HALF_WIDTH: f64 = 64.0;
const PLAYER_BOX_HEIGHT: f64 = 256.0;
/// C14: the squares tested besides the player's own, as offsets from the diagonal square (x + i, y + i) for i = 1 to 3.
const NEAR_DIAGONAL_OFFSETS: [(i32, i32); 5] = [(0, 0), (-1, 0), (0, -1), (-1, 1), (1, -1)];
const NEAR_DIAGONAL_STEPS: std::ops::RangeInclusive<i32> = 1..=3;

/// C14: the squares whose sprites can cover the player's picture: his own and the south-east diagonals from it.
fn near_player_places(view: &Viewpoint) -> Vec<(i32, i32, i32)> {
	let (px, py) = (view.x.floor() as i32, view.y.floor() as i32);
	let diagonal = NEAR_DIAGONAL_STEPS.flat_map(|i| {
		NEAR_DIAGONAL_OFFSETS
			.iter()
			.map(move |(dx, dy)| (px + i + dx, py + i + dy, view.level))
	});
	std::iter::once((px, py, view.level))
		.chain(diagonal)
		.collect()
}

/// C14: whether a sprite on `tile` covers the player's picture: its square is the player's or on the south-east diagonals, and its
/// pixels meet the box above his feet.
fn covers_the_player(
	tile: (i32, i32, i32),
	rect: &crate::projection::PixelRect,
	camera: &Camera,
	view: &Viewpoint,
) -> bool {
	if !near_player_places(view).contains(&tile) {
		return false;
	}
	let (feet_x, feet_y) = camera.exact_position(view.x, view.y, f64::from(view.level));
	rect.left < feet_x + PLAYER_BOX_HALF_WIDTH
		&& rect.left + rect.width > feet_x - PLAYER_BOX_HALF_WIDTH
		&& rect.top < feet_y
		&& rect.top + rect.height > feet_y - PLAYER_BOX_HEIGHT
}

/// objects.md P2: an object standing on a table is drawn `2 h` pixels higher, `h` its height offset in 96ths of a level.
fn lifted(
	mut rect: crate::projection::PixelRect,
	height_offset: i32,
) -> crate::projection::PixelRect {
	rect.top -= f64::from(PIXELS_PER_HEIGHT_UNIT * height_offset);
	rect
}

fn meets_window(rect: &crate::projection::PixelRect, camera: &Camera) -> bool {
	rect.left < f64::from(camera.width)
		&& rect.left + rect.width > 0.0
		&& rect.top < f64::from(camera.height)
		&& rect.top + rect.height > 0.0
}

/// objects.md T1, T2: per level the ordinary sprites first, in square order, then the late furniture pass: chunk by chunk,
/// inside a chunk the squares by y then x, a square's sprites in list order.
fn in_pass_order(placed: Vec<PlacedSprite>) -> Vec<PlacedSprite> {
	let mut ordered = Vec::with_capacity(placed.len());
	let mut levels: BTreeMap<i32, Vec<PlacedSprite>> = BTreeMap::new();
	for sprite in placed {
		levels.entry(sprite.tile.2).or_default().push(sprite);
	}
	for (_, mut sprites) in levels {
		// The sort is stable: ordinary sprites keep their square order, and a square's sprites their list order.
		sprites.sort_by_key(|s| (s.pass, late_pass_place(s.tile, s.pass)));
		ordered.extend(sprites);
	}
	ordered
}

/// The place of a square in the late pass: its chunk's row and column, then its own row and column (T2).
fn late_pass_place((x, y, _): (i32, i32, i32), pass: DrawPass) -> (i32, i32, i32, i32) {
	if pass == DrawPass::Ordinary {
		return (0, 0, 0, 0);
	}
	let (chunk_x, chunk_y) = SquarePos::new(x, y, 0).chunk();
	(chunk_y, chunk_x, y, x)
}

/// What the depth of a sprite depends on besides its tile and picture: the rule switches and the tree pictures.
struct DepthRules {
	rules: RenderRules,
	trees: TreeSprites,
}

/// Packs the atlas and makes the draws.
fn assemble(
	camera: &Camera,
	window: (u32, u32),
	placed: Vec<PlacedSprite>,
	depth_rules: &DepthRules,
	atlas_source: AtlasSource<'_>,
	references: DepthReferences,
) -> Result<(Frame, (u32, u32)), AtlasError> {
	let mut unique: Vec<&Arc<SpriteImage>> = Vec::new();
	let mut slot_of: BTreeMap<&str, usize> = BTreeMap::new();
	for sprite in &placed {
		slot_of
			.entry(sprite.image.name.as_str())
			.or_insert_with(|| {
				unique.push(&sprite.image);
				unique.len() - 1
			});
	}
	let (atlas, delta, rects) = match atlas_source {
		AtlasSource::Persistent(packer) => match place_persistently(packer, &unique, depth_rules) {
			Some((delta, rects)) => {
				let (width, height) = packer.size();
				let atlas = Atlas {
					width,
					height,
					rgba: Vec::new(),
					depth: Vec::new(),
				};
				(atlas, Some(delta), rects)
			}
			None => {
				let (atlas, rects) = pack_whole_atlas(&unique, depth_rules)?;
				(atlas, None, rects)
			}
		},
		AtlasSource::PerFrame => {
			let (atlas, rects) = pack_whole_atlas(&unique, depth_rules)?;
			(atlas, None, rects)
		}
	};
	let draws = placed
		.iter()
		.map(|p| {
			let rect = rects[slot_of[p.image.name.as_str()]];
			TileDraw {
				tile_id: tile_id(p.tile),
				first_in_tile: p.first_in_tile,
				late_pass: p.pass.is_late() && !p.lamp_glow,
				level: p.tile.2,
				lamp_glow: p.lamp_glow,
				ground_cover_writes_no_depth: depth_rules.rules.ground_cover_stays_behind_objects
					&& is_ground_cover(&p.image.name),
				quad: quad_of(p, rect, references, depth_rules),
			}
		})
		.collect();
	let size = (atlas.width, atlas.height);
	Ok((
		Frame {
			width: camera.width,
			height: camera.height,
			atlas,
			atlas_delta: delta,
			rules: depth_rules.rules,
			window,
			draws,
		},
		size,
	))
}

/// A new atlas holding the sprites, each with its stray depth holes closed when the rule is on.
fn pack_whole_atlas(
	unique: &[&Arc<SpriteImage>],
	depth_rules: &DepthRules,
) -> Result<(Atlas, Vec<AtlasRect>), AtlasError> {
	let closed_depths: Vec<Option<Vec<u8>>> = unique
		.iter()
		.map(|image| depth_with_holes_closed(image, &depth_rules.rules))
		.collect();
	let entries: Vec<AtlasEntry<'_>> = unique
		.iter()
		.zip(&closed_depths)
		.map(|(i, closed)| entry_of(i, closed.as_deref()))
		.collect();
	Atlas::pack(&entries)
}

fn entry_of<'a>(image: &'a SpriteImage, closed_depth: Option<&'a [u8]>) -> AtlasEntry<'a> {
	AtlasEntry {
		width: image.width,
		height: image.height,
		rgba: &image.rgba,
		depth: closed_depth.or(image.depth.as_deref()),
	}
}

/// Places the sprites in the persistent atlas, producing the pixels of those it does not hold yet. A full atlas starts over once; if the
/// sprites of one frame still do not fit, `None` (the caller packs a whole atlas for the frame).
fn place_persistently(
	packer: &mut AtlasPacker,
	unique: &[&Arc<SpriteImage>],
	depth_rules: &DepthRules,
) -> Option<(AtlasDelta, Vec<AtlasRect>)> {
	for attempt in 0..2 {
		if attempt == 1 {
			packer.start_over();
		}
		if let Some(placed) = try_place_persistently(packer, unique, depth_rules) {
			return Some(placed);
		}
	}
	packer.start_over();
	None
}

fn try_place_persistently(
	packer: &mut AtlasPacker,
	unique: &[&Arc<SpriteImage>],
	depth_rules: &DepthRules,
) -> Option<(AtlasDelta, Vec<AtlasRect>)> {
	let mut uploads = Vec::new();
	let mut rects = Vec::with_capacity(unique.len());
	for image in unique {
		if let Some(rect) = packer.place_of(&image.name) {
			rects.push(rect);
			continue;
		}
		let rect = packer.reserve(&image.name, image.width, image.height)?;
		let closed = depth_with_holes_closed(image, &depth_rules.rules);
		uploads.push(upload_of(&entry_of(image, closed.as_deref()), rect));
		rects.push(rect);
	}
	let (width, height) = packer.size();
	let delta = AtlasDelta {
		generation: packer.generation(),
		width,
		height,
		uploads,
	};
	Some((delta, rects))
}

/// Sheets of the grass tufts and small plants that erosion lays on open ground (`e_newgrass_1`, `d_plants_1`, `d_generic_1`).
const GROUND_COVER_SHEETS: [&str; 3] = ["e_newgrass_1_", "d_plants_1_", "d_generic_1_"];

fn is_ground_cover(sprite_name: &str) -> bool {
	GROUND_COVER_SHEETS
		.iter()
		.any(|sheet| sprite_name.starts_with(sheet))
}

/// Q070: the sprite's depth picture with its stray holes closed, when the rule is on and the picture has any.
fn depth_with_holes_closed(image: &SpriteImage, rules: &RenderRules) -> Option<Vec<u8>> {
	if !rules.depth_picture_holes_are_closed {
		return None;
	}
	close_depth_holes(
		&image.rgba,
		image.depth.as_deref()?,
		image.width,
		image.height,
	)
}

fn quad_of(
	sprite: &PlacedSprite,
	atlas: AtlasRect,
	DepthReferences {
		smallest_key,
		northmost_row,
	}: DepthReferences,
	depth_rules: &DepthRules,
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
		faint_tie_bias_levels: faint_tie_bias_levels(
			&sprite.image.name,
			sprite.tile,
			northmost_row,
			&depth_rules.rules,
		),
		single_depth: depth_rules.rules.trees_have_one_depth
			&& !sprite.lamp_glow
			&& depth_rules.trees.is_tree(&sprite.image.name),
		flat: sprite.image.depth.is_none() || sprite.lamp_glow,
		light: sprite.light,
		alpha: sprite.alpha,
		shift_down_pixels: if depth_rules.rules.late_pass_sits_lower && sprite.late_shifted {
			LATE_PASS_SHIFT_PIXELS
		} else {
			0.0
		},
		bilinear: depth_rules.rules.late_pass_reads_bilinear && sprite.late_shifted,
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

/// spec draw-order.md O4b (d), Q082: the tie bias of the faint pixels of a sprite. A faint pixel of a ground-level roof-edge sprite counts
/// as one tile row further south than the sprite's opaque pixels, so it loses an exact tie to the opaque pixel of the next tile south
/// (equal depth passes for the later drawn tile). Other sprites, and the rule switched off, keep the ordinary bias.
fn faint_tie_bias_levels(
	sprite_name: &str,
	tile: (i32, i32, i32),
	northmost_row: i32,
	rules: &RenderRules,
) -> f32 {
	let ordinary = tie_bias_levels(sprite_name, tile, northmost_row);
	let applies = rules.faint_roof_edge_pixels_lose_to_the_south
		&& tile.2 == 0
		&& sprite_name.starts_with(ROOF_EDGE_SHEET_PREFIX);
	if applies {
		ordinary - TIE_BIAS_LEVELS_PER_ROW
	} else {
		ordinary
	}
}

/// How the tie biases of a placed sprite (its opaque and its faint pixels) compare with the biases no row term moves: zero and one half
/// (the bias of a sprite on the next level). Two pictures whose sprites have the same classes decide every tie the same way, whatever
/// their depth references are.
pub(super) fn tie_bias_class(
	placement: &Placement,
	references: DepthReferences,
	rules: &RenderRules,
) -> [Option<std::cmp::Ordering>; 4] {
	let name = placement.image.name.as_str();
	let ordinary = tie_bias_levels(name, placement.tile, references.northmost_row);
	let faint = faint_tie_bias_levels(name, placement.tile, references.northmost_row, rules);
	[
		ordinary.partial_cmp(&0.0),
		ordinary.partial_cmp(&TIE_BONUS_LEVELS_PER_FLOOR),
		faint.partial_cmp(&0.0),
		faint.partial_cmp(&TIE_BONUS_LEVELS_PER_FLOOR),
	]
}

/// A number from 1 to 255 that differs between tiles near each other on screen.
fn tile_id((x, y, z): (i32, i32, i32)) -> u8 {
	let along = x + TILE_ID_ROW_STEP * y + TILE_ID_LEVEL_MIX * z;
	(1 + along.rem_euclid(TILE_ID_COUNT)) as u8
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
