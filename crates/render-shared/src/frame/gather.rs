//! The sprites of every square a picture draws, in drawing order: the first half of making a frame, before the sprites are placed.
//!
//! A square draws its plain list unless a cut-away rule touches it (a cut flag on or beside it, a collapsed building's roof edges).
//! The plain list depends on the world alone and is kept per chunk revision ([`NeutralLists`]); only the squares the rules touch are
//! made again for each picture. A world that keeps nothing makes every square, which is the same lists by definition: the kept ones are
//! checked against it (`partition_probe`).

use std::collections::BTreeSet;
use std::sync::Arc;

use pz_world::{ChunkPos, Level, SquarePos};

use super::build::HIGHEST_DRAWN_LEVEL;
use super::cutaway_look::{FLAG_READERS, in_roof_edge_reach, is_roof_edge_sprite, look_of};
use super::cutaway_plan::{CutawayPlan, player_of};
use super::region::tiles_in_window;
use crate::fast_hash::FastMap;
use crate::projection::Camera;
use crate::rules::RenderRules;
use crate::scene::{SceneObjectKind, Shot};
use crate::sprites::SpriteLibrary;
use crate::stopwatch::Stopwatch;
use crate::world::cutaway::{BuildingRect, Place, Player};
use crate::world::{
	DoorSkins, DrawnOverlay, DrawnSprite, ListRules, NeutralChunk, NeutralLists, NeutralSlot,
	ObjectLook, ObjectSprites, RenderWorld, SquareContents, SquareSprites,
	keep_list_order_after_late_sprites, plan_levels,
};

/// The chunk edge in squares.
const CHUNK_SQUARES: i32 = 8;

/// The order squares are drawn in: level, then back to front (smaller x + y first), then left to right.
pub(super) type DrawOrder = (i32, i32, i32);

pub(super) fn draw_order(x: i32, y: i32, z: i32) -> DrawOrder {
	(z, x + y, x)
}

/// One square to draw, with its sprites in drawing order.
pub(super) struct SquareList {
	pub position: (i32, i32, i32),
	pub sprites: Arc<SquareSprites>,
	/// How many of the names are scene objects (they count for the `objects_*` checks).
	pub scene_objects: Vec<String>,
}

/// The sprites of a square before their images are found: names only.
struct RawSquare {
	sprites: Vec<DrawnSprite>,
	overlays: Vec<DrawnOverlay>,
	has_roof_edge: bool,
	has_open_door: bool,
}

impl RawSquare {
	/// A square with nothing on it yet (a square only the scene adds sprites to).
	fn empty() -> RawSquare {
		RawSquare {
			sprites: Vec::new(),
			overlays: Vec::new(),
			has_roof_edge: false,
			has_open_door: false,
		}
	}

	/// The square's plain list: no object faded or cut.
	fn plain(contents: &SquareContents) -> RawSquare {
		let plain = |_: &ObjectSprites| ObjectLook::plain();
		RawSquare::of(
			contents,
			contents.drawn_sprites(&plain),
			contents.lamp_overlays(&plain),
		)
	}

	/// The square's list under the cut-away plan and the player.
	fn under(
		contents: &SquareContents,
		place: Place,
		plan: &CutawayPlan,
		player: &Player,
	) -> RawSquare {
		let look = |object: &ObjectSprites| look_of(object, &contents.objects, place, plan, player);
		RawSquare::of(
			contents,
			contents.drawn_sprites(&look),
			contents.lamp_overlays(&look),
		)
	}

	fn of(
		contents: &SquareContents,
		sprites: Vec<DrawnSprite>,
		overlays: Vec<DrawnOverlay>,
	) -> RawSquare {
		RawSquare {
			sprites,
			overlays,
			has_roof_edge: contents
				.objects
				.iter()
				.any(|o| is_roof_edge_sprite(&o.shown)),
			has_open_door: contents.objects.iter().any(|o| o.door_open),
		}
	}
}

/// The squares a cut-away plan touches: where a square's list is not its plain one.
struct TouchedSquares<'a> {
	/// The squares with a cut flag and the squares whose look reads one.
	by_flags: FastMap<Place, ()>,
	collapsed: &'a [BuildingRect],
}

impl<'a> TouchedSquares<'a> {
	fn of(plan: &'a CutawayPlan) -> TouchedSquares<'a> {
		let mut by_flags = FastMap::default();
		for ((x, y, z), _) in plan.flags.iter() {
			for (dx, dy) in FLAG_READERS {
				by_flags.insert((x + dx, y + dy, z), ());
			}
		}
		TouchedSquares {
			by_flags,
			collapsed: &plan.collapsed,
		}
	}

	fn touches(&self, place: Place, list: &SquareSprites) -> bool {
		self.by_flags.contains_key(&place)
			|| (list.has_roof_edge && in_roof_edge_reach(place, self.collapsed))
	}
}

/// The squares of one level the picture draws, by position, in drawing order.
struct LevelTiles {
	level: Level,
	tiles: Vec<(i32, i32)>,
}

/// The squares the picture draws on each level: those in the window that the level plan and the collapsed buildings do not hide.
fn visible_tiles(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	cutaway: &CutawayPlan,
) -> Vec<LevelTiles> {
	let s = &shot.settings;
	let plan = plan_levels(world, s.x, s.y, s.z);
	(s.z.min(0)..=HIGHEST_DRAWN_LEVEL)
		.map(|level| LevelTiles {
			level,
			tiles: tiles_in_window(camera, level)
				.into_iter()
				.filter(|&(x, y, z)| {
					plan.draws(world, x, y, z) && !hidden_by_collapse(cutaway, shot, (x, y, z))
				})
				.map(|(x, y, _)| (x, y))
				.collect(),
		})
		.collect()
}

/// C15: the squares above the player's level inside a collapsed building (its rectangle grown by one square) are not drawn.
fn hidden_by_collapse(cutaway: &CutawayPlan, shot: &Shot, (x, y, z): (i32, i32, i32)) -> bool {
	z > shot.settings.z
		&& cutaway.collapsed.iter().any(|&(bx, by, bw, bh)| {
			(bx - 1..bx + bw + 1).contains(&x) && (by - 1..by + bh + 1).contains(&y)
		})
}

/// The kept plain lists of the chunks one level of the picture covers.
struct PlainGrid {
	first: ChunkPos,
	wide: i32,
	chunks: Vec<Option<Arc<NeutralChunk>>>,
}

impl PlainGrid {
	fn slot(&self, x: i32, y: i32) -> Option<&NeutralSlot> {
		let (chunk_x, chunk_y) = (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		let (column, row) = (chunk_x - self.first.0, chunk_y - self.first.1);
		let index = usize::try_from(row * self.wide + column).ok()?;
		let chunk = self.chunks.get(index)?.as_ref()?;
		Some(chunk.square(x.rem_euclid(CHUNK_SQUARES), y.rem_euclid(CHUNK_SQUARES)))
	}
}

/// A chunk level whose plain lists are not kept yet.
struct MissingChunk {
	chunk: ChunkPos,
	level: Level,
	revision: u32,
	raws: Vec<Option<RawSquare>>,
}

/// What the picture needs of the plain lists: the grid of each level, and the chunk levels to make first.
struct PlainWanted {
	grids: Vec<PlainGrid>,
	missing: Vec<MissingChunk>,
}

/// Finds the kept plain lists of the chunks each level covers, and makes the raw lists of those that are not kept.
fn plain_wanted(
	visible: &[LevelTiles],
	world: &RenderWorld<'_>,
	lists: &NeutralLists,
	rules: ListRules,
) -> PlainWanted {
	let mut wanted = PlainWanted {
		grids: Vec::with_capacity(visible.len()),
		missing: Vec::new(),
	};
	for tiles in visible {
		wanted
			.grids
			.push(plain_grid(tiles, world, lists, rules, &mut wanted.missing));
	}
	wanted
}

fn plain_grid(
	tiles: &LevelTiles,
	world: &RenderWorld<'_>,
	lists: &NeutralLists,
	rules: ListRules,
	missing: &mut Vec<MissingChunk>,
) -> PlainGrid {
	let bounds = tiles
		.tiles
		.iter()
		.fold(None, |bounds: Option<(ChunkPos, ChunkPos)>, &(x, y)| {
			let chunk = SquarePos::new(x, y, tiles.level).chunk();
			Some(match bounds {
				None => (chunk, chunk),
				Some((low, high)) => (
					(low.0.min(chunk.0), low.1.min(chunk.1)),
					(high.0.max(chunk.0), high.1.max(chunk.1)),
				),
			})
		});
	let Some((low, high)) = bounds else {
		return PlainGrid {
			first: (0, 0),
			wide: 0,
			chunks: Vec::new(),
		};
	};
	let wide = high.0 - low.0 + 1;
	let mut chunks = Vec::with_capacity((wide * (high.1 - low.1 + 1)) as usize);
	for chunk_y in low.1..=high.1 {
		for chunk_x in low.0..=high.0 {
			chunks.push(kept_or_missing(
				(chunk_x, chunk_y),
				tiles.level,
				world,
				lists,
				rules,
				missing,
			));
		}
	}
	PlainGrid {
		first: low,
		wide,
		chunks,
	}
}

/// The kept lists of a chunk level; none when the chunk is not loaded or has no square on the level; when they are not kept, the raw lists
/// are made and noted in `missing` and the grid gets no entry until they are finished.
fn kept_or_missing(
	chunk: ChunkPos,
	level: Level,
	world: &RenderWorld<'_>,
	lists: &NeutralLists,
	rules: ListRules,
	missing: &mut Vec<MissingChunk>,
) -> Option<Arc<NeutralChunk>> {
	let loaded = world.view().chunk(chunk)?;
	if !loaded.levels().contains(&level) {
		return None;
	}
	let revision = loaded.revision();
	if let Some(kept) = lists.kept(chunk, level, revision, rules) {
		return Some(kept);
	}
	let raws = (0..CHUNK_SQUARES * CHUNK_SQUARES)
		.map(|index| {
			let x = chunk.0 * CHUNK_SQUARES + index % CHUNK_SQUARES;
			let y = chunk.1 * CHUNK_SQUARES + index / CHUNK_SQUARES;
			world
				.square_at(x, y, level)
				.map(|contents| RawSquare::plain(&contents))
		})
		.collect();
	missing.push(MissingChunk {
		chunk,
		level,
		revision,
		raws,
	});
	None
}

/// What a square of the picture is made of.
enum Entry {
	/// The plain list, kept.
	Plain(Arc<SquareSprites>),
	/// A list to make under the plan: the square's contents (none for a square only the scene adds sprites to) and those sprites.
	Made(Option<Arc<SquareContents>>, Vec<String>),
}

/// The sprites of every square the picture draws, in drawing order, and the library loaded with their images.
pub(super) fn gather_squares(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	cutaway: &CutawayPlan,
	rules: &RenderRules,
	watch: &mut Stopwatch,
) -> Vec<SquareList> {
	let visible = visible_tiles(shot, camera, world, cutaway);
	let extras = extra_tiles(shot);
	let list_rules = ListRules {
		translucent_objects_are_ordinary: rules.translucent_objects_are_ordinary,
		west_doors_from_skin: rules.west_doors_from_skin,
	};
	let kept = world.neutral_lists().filter(|_| extras.is_empty());
	let grids =
		kept.map(|lists| keep_missing_lists(&visible, world, library, lists, list_rules, watch));
	let touched = TouchedSquares::of(cutaway);
	let mut entries: Vec<(DrawOrder, Place, Entry)> = Vec::new();
	for (index, tiles) in visible.iter().enumerate() {
		let grid = grids.as_ref().map(|grids| &grids[index]);
		for &(x, y) in &tiles.tiles {
			let place = (x, y, tiles.level);
			let entry = match grid.map(|grid| grid.slot(x, y)) {
				Some(None | Some(NeutralSlot::NoSquare)) => continue,
				Some(Some(NeutralSlot::Plain(list))) if !touched.touches(place, list) => {
					Entry::Plain(list.clone())
				}
				_ => match world.square_at(x, y, tiles.level) {
					Some(contents) => Entry::Made(Some(contents), Vec::new()),
					None => continue,
				},
			};
			entries.push((draw_order(x, y, tiles.level), place, entry));
		}
	}
	add_extra_tiles(&mut entries, extras);
	watch.lap("gather squares");
	let made = finish_made(
		&entries,
		world,
		library,
		cutaway,
		&player_of(shot),
		rules,
		watch,
	);
	assemble(entries, made, shot)
}

/// Makes and keeps the plain lists of the chunk levels not kept yet, and returns the grid of every level with them in.
fn keep_missing_lists(
	visible: &[LevelTiles],
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	lists: &NeutralLists,
	rules: ListRules,
	watch: &mut Stopwatch,
) -> Vec<PlainGrid> {
	let PlainWanted { mut grids, missing } = plain_wanted(visible, world, lists, rules);
	if missing.is_empty() {
		return grids;
	}
	let mut raws = Vec::new();
	let mut shapes = Vec::with_capacity(missing.len());
	for chunk in missing {
		let present: Vec<bool> = chunk.raws.iter().map(Option::is_some).collect();
		raws.extend(chunk.raws.into_iter().flatten());
		shapes.push((chunk.chunk, chunk.level, chunk.revision, present));
	}
	let mut finished = finish_raws(raws, world, library, rules, false, watch).into_iter();
	for (chunk, level, revision, present) in shapes {
		let slots = present
			.into_iter()
			.map(|exists| match exists.then(|| finished.next()).flatten() {
				None => NeutralSlot::NoSquare,
				Some(sprites) if sprites.has_open_door => NeutralSlot::AlwaysMade,
				Some(sprites) => NeutralSlot::Plain(Arc::new(sprites)),
			})
			.collect();
		let kept = Arc::new(NeutralChunk::new(revision, rules, slots));
		lists.keep(chunk, level, kept.clone());
		fill_grids(&mut grids, visible, chunk, level, kept);
	}
	grids
}

/// Puts a chunk level that has just been made into the grid of its level.
fn fill_grids(
	grids: &mut [PlainGrid],
	visible: &[LevelTiles],
	chunk: ChunkPos,
	level: Level,
	kept: Arc<NeutralChunk>,
) {
	let Some(index) = visible.iter().position(|tiles| tiles.level == level) else {
		return;
	};
	let grid = &mut grids[index];
	let (column, row) = (chunk.0 - grid.first.0, chunk.1 - grid.first.1);
	if let Ok(slot) = usize::try_from(row * grid.wide + column)
		&& let Some(entry) = grid.chunks.get_mut(slot)
	{
		*entry = Some(kept);
	}
}

/// The lists of the squares that are made for this picture, finished.
fn finish_made(
	entries: &[(DrawOrder, Place, Entry)],
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	cutaway: &CutawayPlan,
	player: &Player,
	rules: &RenderRules,
	watch: &mut Stopwatch,
) -> Vec<SquareSprites> {
	let raws: Vec<RawSquare> = entries
		.iter()
		.filter_map(|(_, place, entry)| match entry {
			Entry::Made(contents, extra) => Some((place, contents, extra)),
			Entry::Plain(_) => None,
		})
		.map(|(place, contents, extra)| {
			let mut raw = match contents {
				Some(contents) => RawSquare::under(contents, *place, cutaway, player),
				None => RawSquare::empty(),
			};
			raw.sprites
				.extend(extra.iter().map(|name| extra_sprite(name, world)));
			keep_list_order_after_late_sprites(&mut raw.sprites);
			raw
		})
		.collect();
	let list_rules = ListRules {
		translucent_objects_are_ordinary: rules.translucent_objects_are_ordinary,
		west_doors_from_skin: rules.west_doors_from_skin,
	};
	finish_raws(raws, world, library, list_rules, true, watch)
}

/// Loads the sprites of raw lists, repaints plain closed west doors from their skin (when the rules ask), cuts down the walls that are
/// cut (when `cuts_apply`: a plain list has none), and finds every sprite's image.
fn finish_raws(
	mut raws: Vec<RawSquare>,
	world: &RenderWorld<'_>,
	library: &mut SpriteLibrary,
	rules: ListRules,
	cuts_apply: bool,
	watch: &mut Stopwatch,
) -> Vec<SquareSprites> {
	library.load(raws.iter().flat_map(|raw| {
		let overlays = raw.overlays.iter().map(|o| o.name.as_str());
		raw.sprites.iter().map(|d| d.name.as_str()).chain(overlays)
	}));
	watch.lap("load sprites");
	if rules.west_doors_from_skin {
		repaint_west_doors(&mut raws, library, world.door_skins());
	}
	if cuts_apply {
		cut_walls_down(&mut raws, library);
	}
	let finished = raws
		.into_iter()
		.map(|raw| SquareSprites {
			images: raw.sprites.iter().map(|s| library.get(&s.name)).collect(),
			overlay_images: raw.overlays.iter().map(|o| library.get(&o.name)).collect(),
			sprites: raw.sprites,
			overlays: raw.overlays,
			has_roof_edge: raw.has_roof_edge,
			has_open_door: raw.has_open_door,
		})
		.collect();
	watch.lap("doors and cut walls");
	finished
}

/// The squares in drawing order with the lists made for them in place of the `Made` entries; the scene's tile objects counted.
fn assemble(
	entries: Vec<(DrawOrder, Place, Entry)>,
	made: Vec<SquareSprites>,
	shot: &Shot,
) -> Vec<SquareList> {
	let mut made = made.into_iter();
	let mut squares: Vec<SquareList> = entries
		.into_iter()
		.map(|(_, position, entry)| SquareList {
			position,
			sprites: match entry {
				Entry::Plain(list) => list,
				Entry::Made(..) => {
					Arc::new(made.next().expect("a list was made for every made entry"))
				}
			},
			scene_objects: Vec::new(),
		})
		.collect();
	for object in &shot.objects {
		let SceneObjectKind::Tile { sprite } = &object.kind else {
			continue;
		};
		let key = draw_order(object.x, object.y, object.z);
		if let Ok(at) = squares.binary_search_by_key(&key, |s| {
			draw_order(s.position.0, s.position.1, s.position.2)
		}) {
			squares[at].scene_objects.push(sprite.clone());
		}
	}
	squares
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

/// Adds the extra tiles of a scene to the squares they stand on; a square nothing else made is added to the list in its place.
fn add_extra_tiles(
	entries: &mut Vec<(DrawOrder, Place, Entry)>,
	extras: Vec<(i32, i32, i32, String)>,
) {
	if extras.is_empty() {
		return;
	}
	for (x, y, z, sprite) in extras {
		let key = draw_order(x, y, z);
		match entries.iter_mut().find(|(at, _, _)| *at == key) {
			Some((_, _, Entry::Made(_, names))) => names.push(sprite),
			Some(_) => unreachable!("a scene with extra tiles keeps no plain lists"),
			None => entries.push((key, (x, y, z), Entry::Made(None, vec![sprite]))),
		}
	}
	entries.sort_by_key(|(key, _, _)| *key);
}

/// An extra tile as a sprite of its square: plain, in the pass its tile's geometry gives it.
fn extra_sprite(name: &str, world: &RenderWorld<'_>) -> DrawnSprite {
	DrawnSprite {
		pass: world.pass_of_plain_sprite(name),
		name: name.to_owned(),
		lift_units: 0,
		alpha: 1.0,
		near_fade: false,
		grid_offset: None,
		shift_pixels: (0, 0),
		cut: None,
		late_shifted: false,
	}
}

/// objects.md D2a: the closed west-edge sprite lies this many pixels left of the mirror of the closed north-edge sprite of its group
/// (the left edge of the picture: 17 of 29 groups of `fixtures_doors_01` and `_02` exactly, 5 one pixel less, a few more). The stock's door
/// stands where its west sprite does (the `r_doorway` door fits at a shift of 0 against our flat sprite, 2 against the plain mirror).
const WEST_DOOR_LEFT_OF_MIRROR_PIXELS: i32 = 2;

/// objects.md D2a, Q076: a closed west-edge door keeps the shape of its flat sprite and takes the colours of the closed north-edge picture
/// of its group turned left to right, which is what the stock's door mesh shows, instead of the darker flat west sprite.
fn repaint_west_doors(raws: &mut [RawSquare], library: &mut SpriteLibrary, skins: &DoorSkins) {
	let skin_names: BTreeSet<&str> = raws
		.iter()
		.flat_map(|raw| raw.sprites.iter())
		.filter(|sprite| is_plain_closed_door(sprite))
		.filter_map(|sprite| skins.north_picture_for(&sprite.name))
		.collect();
	library.load(skin_names);
	for sprite in raws.iter_mut().flat_map(|raw| raw.sprites.iter_mut()) {
		if !is_plain_closed_door(sprite) {
			continue;
		}
		if let Some(north_picture) = skins.north_picture_for(&sprite.name) {
			sprite.name = library.repainted_with_mirror_of(
				&sprite.name,
				north_picture,
				WEST_DOOR_LEFT_OF_MIRROR_PIXELS,
			);
		}
	}
}

/// A door that is drawn whole and fully opaque: doors that fade or are seen through a cut-away wall are not measured (objects.md D2).
fn is_plain_closed_door(sprite: &DrawnSprite) -> bool {
	sprite.alpha >= 1.0 && sprite.cut.is_none() && !sprite.near_fade
}

/// Replaces the sprites of cut walls by their cut-down versions (cutaway.md C9).
fn cut_walls_down(raws: &mut [RawSquare], library: &mut SpriteLibrary) {
	for sprite in raws.iter_mut().flat_map(|raw| raw.sprites.iter_mut()) {
		if let Some(parts) = sprite.cut.take() {
			sprite.name = library.cut_version(&sprite.name, &parts);
		}
	}
}

#[cfg(test)]
#[path = "gather_tests.rs"]
mod tests;
