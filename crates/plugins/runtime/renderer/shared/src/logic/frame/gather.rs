//! The sprites of every square a picture draws, in drawing order: the first half of making a frame, before the sprites are placed.
//!
//! A square draws its plain list unless a cut-away rule touches it (a cut flag on or beside it, a collapsed building's roof edges).
//! The plain list depends on the world alone and is kept per chunk revision ([`NeutralLists`]); only the squares the rules touch are
//! made again for each picture. A world that keeps nothing makes every square, which is the same lists by definition: the kept ones are
//! checked against it (`partition_probe`).

use std::collections::BTreeSet;
use std::sync::Arc;

use pz_world::{ChunkPos, Level, ObjectHighlight, ObjectSwing, SquarePos};

use super::build::HIGHEST_DRAWN_LEVEL;
use super::cutaway_look::{FLAG_READERS, is_roof_edge_sprite, look_of, roof_pieces_fade_at};
use super::cutaway_plan::{CutawayPlan, player_of};
use super::region::tiles_in_window;
use crate::fast_hash::FastMap;
use crate::floor_items::{FLOOR_ITEM_PREFIX, FloorItem, floor_item_name, scene_items};
use crate::lighting::{LitAs, ObjectTint};
use crate::projection::Camera;
use crate::rules::RenderRules;
use crate::scene::{SceneObjectKind, Shot};
use crate::sprites::SpriteLibrary;
use crate::stopwatch::Stopwatch;
use crate::world::cutaway::{Place, Player};
use crate::world::{
	DoorSkins, DrawPass, DrawnOverlay, DrawnSprite, GateModels, ListRules, NeutralChunk, NeutralLists,
	NeutralSlot, ObjectLook, ObjectSprites, RenderWorld, SquareContents, SquareSprites,
	keep_list_order_after_late_sprites, plan_levels,
};

/// The chunk edge in squares.
const CHUNK_SQUARES: i32 = 8;

/// The order squares are drawn in: level, then back to front (smaller x + y first), then left to right.
pub type DrawOrder = (i32, i32, i32);

pub fn draw_order(
	x: i32,
	y: i32,
	z: i32,
) -> DrawOrder {
	(z, x + y, x)
}

/// One square to draw, with its sprites in drawing order.
pub struct SquareList {
	pub position: (i32, i32, i32),
	pub sprites: Arc<SquareSprites>,
	/// How many of the names are scene objects (they count for the `objects_*` checks).
	pub scene_objects: Vec<String>,
}

/// The sprites of a square before their images are found: names only.
pub struct RawSquare {
	pub(super) sprites: Vec<DrawnSprite>,
	overlays: Vec<DrawnOverlay>,
	has_roof_overhang: bool,
	has_open_door: bool,
}

impl RawSquare {
	/// A square with nothing on it yet (a square only the scene adds sprites to).
	fn empty() -> RawSquare {
		RawSquare {
			sprites: Vec::new(),
			overlays: Vec::new(),
			has_roof_overhang: false,
			has_open_door: false,
		}
	}

	/// The square's plain list: no object faded or cut.
	fn plain(contents: &SquareContents) -> RawSquare {
		let plain = |_: &ObjectSprites| ObjectLook::plain();
		RawSquare::of(contents, contents.drawn_sprites(&plain, &|_| None), contents.lamp_overlays(&plain))
	}

	/// The square's list under the cut-away plan and the player.
	fn under(
		contents: &SquareContents,
		place: Place,
		plan: &CutawayPlan,
		player: &Player,
		highlights: &Highlights,
	) -> RawSquare {
		let look = |object: &ObjectSprites| look_of(object, &contents.objects, place, plan, player);
		let tint = |object: &ObjectSprites| highlights.tint_of(place, object);
		RawSquare::of(contents, contents.drawn_sprites(&look, &tint), contents.lamp_overlays(&look))
	}

	fn of(
		contents: &SquareContents,
		sprites: Vec<DrawnSprite>,
		overlays: Vec<DrawnOverlay>,
	) -> RawSquare {
		RawSquare {
			sprites,
			overlays,
			has_roof_overhang: contents
				.objects
				.iter()
				.any(|o| o.roof_overhang || is_roof_edge_sprite(&o.shown)),
			has_open_door: contents.objects.iter().any(|o| o.door_open),
		}
	}
}

/// The squares a cut-away plan touches: where a square's list is not its plain one.
struct TouchedSquares<'a> {
	/// The squares with a cut flag and the squares whose look reads one.
	by_flags: FastMap<Place, ()>,
	/// The squares with a door or gate in the middle of its swing: the model of the clip is drawn in place of the door's sprite (object-animations.md OA4).
	swung: FastMap<Place, ()>,
	/// The squares with a highlighted object: its sprites are drawn tinted (`spec/render/object-highlight.md` OH3).
	highlighted: FastMap<Place, ()>,
	plan: &'a CutawayPlan,
}

impl<'a> TouchedSquares<'a> {
	fn of(
		plan: &'a CutawayPlan,
		swings: &[ObjectSwing],
		highlights: &Highlights,
	) -> TouchedSquares<'a> {
		let swung = swings.iter().map(|swing| ((swing.pos.x, swing.pos.y, swing.pos.z), ())).collect();
		let highlighted = highlights.by_place.keys().map(|place| (*place, ())).collect();
		let mut by_flags = FastMap::default();
		for ((x, y, z), _) in plan.flags.iter() {
			for (dx, dy) in FLAG_READERS {
				by_flags.insert((x + dx, y + dy, z), ());
			}
		}
		TouchedSquares {
			by_flags,
			swung,
			highlighted,
			plan,
		}
	}

	fn touches(
		&self,
		place: Place,
		list: &SquareSprites,
	) -> bool {
		self.by_flags.contains_key(&place)
			|| self.swung.contains_key(&place)
			|| self.highlighted.contains_key(&place)
			|| (list.has_roof_overhang && roof_pieces_fade_at(place, self.plan))
	}
}

/// The squares of one level the picture draws, by position, in drawing order.
pub struct LevelTiles {
	level: Level,
	tiles: Vec<(i32, i32)>,
}

impl LevelTiles {
	pub fn level(&self) -> Level {
		self.level
	}

	/// The rectangle of squares that holds every square of the level the picture draws (x and y from the first up to, not including, the second);
	/// `None` when it draws none.
	pub fn bounds(&self) -> Option<((i32, i32), (i32, i32))> {
		let first = *self.tiles.first()?;
		let (low, high) = self.tiles.iter().fold((first, first), |(low, high), &(x, y)| {
			((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y)))
		});
		Some((low, (high.0 + 1, high.1 + 1)))
	}
}

/// The squares the picture draws on each level: those in the window that the level plan and the collapsed buildings do not hide.
pub fn visible_tiles(
	shot: &Shot,
	camera: &Camera,
	world: &RenderWorld<'_>,
	cutaway: &CutawayPlan,
) -> Vec<LevelTiles> {
	let s = &shot.settings;
	let plan = plan_levels(world, s.x, s.y, s.z);
	(s.z.min(0)..=plan.highest_level_drawn(HIGHEST_DRAWN_LEVEL))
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
fn hidden_by_collapse(
	cutaway: &CutawayPlan,
	shot: &Shot,
	(x, y, z): (i32, i32, i32),
) -> bool {
	z > shot.settings.z
		&& cutaway.collapsed.iter().any(|&(bx, by, bw, bh)| {
			(bx - 1..bx + bw + 1).contains(&x) && (by - 1..by + bh + 1).contains(&y)
		})
}

/// The kept plain lists of the chunks one level of the picture covers.
pub struct PlainGrid {
	first: ChunkPos,
	wide: i32,
	chunks: Vec<Option<Arc<NeutralChunk>>>,
}

impl PlainGrid {
	fn slot(
		&self,
		x: i32,
		y: i32,
	) -> Option<&NeutralSlot> {
		let (chunk_x, chunk_y) = (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		let (column, row) = (chunk_x - self.first.0, chunk_y - self.first.1);
		let index = usize::try_from(row * self.wide + column).ok()?;
		let chunk = self.chunks.get(index)?.as_ref()?;
		Some(chunk.square(x.rem_euclid(CHUNK_SQUARES), y.rem_euclid(CHUNK_SQUARES)))
	}
}

/// A chunk level whose plain lists are not kept yet.
pub struct MissingChunk {
	chunk: ChunkPos,
	level: Level,
	revision: u32,
	raws: Vec<Option<RawSquare>>,
}

/// What the picture needs of the plain lists: the grid of each level, and the chunk levels to make first.
pub struct PlainWanted {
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
		wanted.grids.push(plain_grid(tiles, world, lists, rules, &mut wanted.missing));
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
	let bounds = tiles.tiles.iter().fold(None, |bounds: Option<(ChunkPos, ChunkPos)>, &(x, y)| {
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
			world.square_at(x, y, level).map(|contents| RawSquare::plain(&contents))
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
pub enum Entry {
	/// The plain list, kept.
	Plain(Arc<SquareSprites>),
	/// A list to make under the plan: the square's contents (none for a square only the scene adds sprites to) and those sprites.
	Made(Option<Arc<SquareContents>>, Vec<ExtraTile>),
}

/// A sprite the scene or a floor item adds to a square: the sprite's name and, for a highlighted floor item, the tint it is drawn with.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraTile {
	pub name: String,
	pub tint: Option<ObjectTint>,
}

impl From<String> for ExtraTile {
	fn from(name: String) -> ExtraTile {
		ExtraTile {
			name,
			tint: None,
		}
	}
}

/// The highlighted or outlined objects of the map by their square: each object's place in the square's list and how it is drawn.
#[derive(Debug, Default)]
pub struct Highlights {
	by_place: FastMap<Place, Vec<(usize, ObjectTint)>>,
}

impl Highlights {
	/// The highlights of a picture's request, for the character the camera follows at `character`.
	pub fn of(
		highlights: &[ObjectHighlight],
		character: (f64, f64),
	) -> Highlights {
		let mut by_place: FastMap<Place, Vec<(usize, ObjectTint)>> = FastMap::default();
		for highlight in highlights {
			let place = (highlight.pos.x, highlight.pos.y, highlight.pos.z);
			let behind = lies_behind_character((place.0, place.1), character);
			by_place.entry(place).or_default().push((highlight.index, ObjectTint::of_look(&highlight.look, behind)));
		}
		Highlights {
			by_place,
		}
	}

	/// The tint of an object of the square at `place`, when its highlight flag is set.
	fn tint_of(
		&self,
		place: Place,
		object: &ObjectSprites,
	) -> Option<ObjectTint> {
		let index = object.source_index?;
		let held = self.by_place.get(&place)?;
		held.iter().find(|(at, _)| *at == index).map(|(_, tint)| *tint)
	}
}

/// Whether a square lies behind the character: its column plus its row is less than the character's (spec `object-highlight.md` OH12).
fn lies_behind_character(
	square: (i32, i32),
	character: (f64, f64),
) -> bool {
	f64::from(square.0 + square.1) < (character.0.floor() + character.1.floor())
}

/// The rules the lists are made under.
fn list_rules(rules: &RenderRules) -> ListRules {
	ListRules {
		translucent_objects_are_ordinary: rules.translucent_objects_are_ordinary,
		west_doors_from_skin: rules.west_doors_from_skin,
		gates_from_model: rules.gates_from_model,
	}
}

/// The kept plain list of every square of the window and the chunk levels not kept yet, when the world keeps its squares and the scene
/// adds none of its own.
pub fn find_kept_lists(
	shot: &Shot,
	visible: &[LevelTiles],
	world: &RenderWorld<'_>,
	rules: &RenderRules,
) -> Option<PlainWanted> {
	let kept = world.neutral_lists().filter(|_| extra_tiles(shot).is_empty());
	kept.map(|lists| plain_wanted(visible, world, lists, list_rules(rules)))
}

/// What each square the picture draws is made of: its kept plain list, or its contents when the cut-away rules touch it or nothing is
/// kept. Squares come in drawing order, the scene's own tiles added.
// The inputs are the picture's own facts, read once: the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn choose_square_entries(
	shot: &Shot,
	floor_items: &[FloorItem],
	swings: &[ObjectSwing],
	highlights: &Highlights,
	visible: &[LevelTiles],
	grids: Option<&[PlainGrid]>,
	world: &RenderWorld<'_>,
	cutaway: &CutawayPlan,
	watch: &mut Stopwatch,
) -> Vec<(DrawOrder, Place, Entry)> {
	let character = shot.settings.player_position();
	let touched = TouchedSquares::of(cutaway, swings, highlights);
	let mut entries: Vec<(DrawOrder, Place, Entry)> = Vec::new();
	for (index, tiles) in visible.iter().enumerate() {
		let grid = grids.map(|grids| &grids[index]);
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
	add_floor_items(&mut entries, floor_items, character, world);
	add_extra_tiles(&mut entries, extra_tiles(shot));
	watch.lap("gather squares");
	entries
}

/// What is left of the plain lists wanted once the raw lists of the missing chunk levels are taken out to be finished: the grids and the shape of each missing chunk.
pub struct MissingShapes {
	grids: Vec<PlainGrid>,
	chunks: Vec<ChunkShape>,
}

/// Which squares of a missing chunk level exist, so the finished lists go back to their places.
struct ChunkShape {
	chunk: ChunkPos,
	level: Level,
	revision: u32,
	present: Vec<bool>,
}

/// Takes the raw lists of the chunk levels that are not kept out of what the picture wants, in order, and keeps the rest.
pub fn split_missing_lists(wanted: PlainWanted) -> (MissingShapes, Vec<RawSquare>) {
	let PlainWanted {
		grids,
		missing,
	} = wanted;
	let mut raws = Vec::new();
	let mut chunks = Vec::with_capacity(missing.len());
	for chunk in missing {
		let present: Vec<bool> = chunk.raws.iter().map(Option::is_some).collect();
		raws.extend(chunk.raws.into_iter().flatten());
		chunks.push(ChunkShape {
			chunk: chunk.chunk,
			level: chunk.level,
			revision: chunk.revision,
			present,
		});
	}
	(
		MissingShapes {
			grids,
			chunks,
		},
		raws,
	)
}

/// Keeps the finished plain lists of the chunk levels that were missing and returns the grid of every level with them in.
pub fn keep_missing_lists(
	shapes: MissingShapes,
	finished: Vec<SquareSprites>,
	visible: &[LevelTiles],
	world: &RenderWorld<'_>,
	rules: &RenderRules,
) -> Vec<PlainGrid> {
	let rules = list_rules(rules);
	let lists = world.neutral_lists().expect("lists were found to be kept");
	let MissingShapes {
		mut grids,
		chunks,
	} = shapes;
	let mut finished = finished.into_iter();
	for ChunkShape {
		chunk,
		level,
		revision,
		present,
	} in chunks
	{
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

/// The lists of the squares that are made for this picture, before their images are found: the sprites of each under the plan.
pub fn raw_square_lists(
	entries: &[(DrawOrder, Place, Entry)],
	shot: &Shot,
	world: &RenderWorld<'_>,
	cutaway: &CutawayPlan,
	highlights: &Highlights,
) -> Vec<RawSquare> {
	let player = player_of(shot);
	entries
		.iter()
		.filter_map(|(_, place, entry)| match entry {
			Entry::Made(contents, extra) => Some((place, contents, extra)),
			Entry::Plain(_) => None,
		})
		.map(|(place, contents, extra)| {
			let mut raw = match contents {
				Some(contents) => RawSquare::under(contents, *place, cutaway, &player, highlights),
				None => RawSquare::empty(),
			};
			raw.sprites.extend(extra.iter().map(|tile| extra_sprite(tile, world)));
			keep_list_order_after_late_sprites(&mut raw.sprites);
			raw
		})
		.collect()
}

/// Loads the image of every sprite and overlay the raw lists name.
pub fn load_square_sprites(
	raws: &[RawSquare],
	library: &mut SpriteLibrary,
) {
	library.load(raws.iter().flat_map(|raw| {
		let overlays = raw.overlays.iter().map(|o| o.name.as_str());
		raw.sprites.iter().map(|d| d.name.as_str()).chain(overlays)
	}));
}

/// Finds the image of every sprite and overlay of the raw lists, which end as lists.
pub fn find_square_images(
	raws: Vec<RawSquare>,
	library: &SpriteLibrary,
) -> Vec<SquareSprites> {
	raws.into_iter()
		.map(|raw| SquareSprites {
			images: raw.sprites.iter().map(|s| library.get(&s.name)).collect(),
			overlay_images: raw.overlays.iter().map(|o| library.get(&o.name)).collect(),
			sprites: raw.sprites,
			overlays: raw.overlays,
			has_roof_overhang: raw.has_roof_overhang,
			has_open_door: raw.has_open_door,
		})
		.collect()
}

/// The squares in drawing order with the lists made for them in place of the `Made` entries; the scene's tile objects counted.
pub fn assemble_square_lists(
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
	let tiles = shot.objects.iter().filter_map(|object| match &object.kind {
		SceneObjectKind::Tile {
			sprite,
		} => Some(((object.x, object.y, object.z), tree_tile_picture(sprite).unwrap_or(sprite).to_owned())),
		_ => None,
	});
	let items = scene_items(shot).into_iter().map(|item| (item.square, floor_item_name(&item)));
	for ((x, y, z), name) in tiles.chain(items) {
		let key = draw_order(x, y, z);
		if let Ok(at) = squares
			.binary_search_by_key(&key, |s| draw_order(s.position.0, s.position.1, s.position.2))
		{
			squares[at].scene_objects.push(name);
		}
	}
	squares
}

/// The scene's `tile` objects and the phase's tiles, as (x, y, z, sprite).
fn extra_tiles(shot: &Shot) -> Vec<(i32, i32, i32, String)> {
	let objects = shot.objects.iter().filter_map(|o| match &o.kind {
		SceneObjectKind::Tile {
			sprite,
		} => Some((o.x, o.y, o.z, sprite.clone())),
		_ => None,
	});
	let phase_tiles = shot.extra_tiles.iter().map(|t| (t.x, t.y, t.z, t.sprite.clone()));
	objects.chain(phase_tiles).collect()
}

/// Adds the pictures of the floor items to the squares they lie on, in the order the items are given, after what the square holds. A square
/// that is not drawn keeps its items undrawn. The squares are made for this picture, whatever their kept plain list says.
fn add_floor_items(
	entries: &mut [(DrawOrder, Place, Entry)],
	items: &[FloorItem],
	character: (f64, f64),
	world: &RenderWorld<'_>,
) {
	for item in items {
		let (x, y, z) = item.square;
		let key = draw_order(x, y, z);
		let Ok(at) = entries.binary_search_by_key(&key, |(order, _, _)| *order) else {
			continue;
		};
		let entry = &mut entries[at].2;
		if let Entry::Plain(_) = entry {
			*entry = Entry::Made(world.square_at(x, y, z), Vec::new());
		}
		if let Entry::Made(_, names) = entry {
			names.push(ExtraTile {
				name: floor_item_name(item),
				tint: item.highlight.map(|look| {
					ObjectTint::of_look(&look, lies_behind_character((x, y), character))
				}),
			});
		}
	}
}

/// The names of the floor item pictures the raw lists hold.
pub fn floor_item_names(raws: &[RawSquare]) -> BTreeSet<String> {
	raws.iter()
		.flat_map(|raw| raw.sprites.iter())
		.filter(|sprite| sprite.name.starts_with(FLOOR_ITEM_PREFIX))
		.map(|sprite| sprite.name.clone())
		.collect()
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
			Some((_, _, Entry::Made(_, names))) => names.push(sprite.into()),
			Some(_) => unreachable!("a scene with extra tiles keeps no plain lists"),
			None => entries.push((key, (x, y, z), Entry::Made(None, vec![sprite.into()]))),
		}
	}
	entries.sort_by_key(|(key, _, _)| *key);
}

/// The picture of an extra tile that stands for a real tree object (the oracle's `tree:<picture>:N:closed`, made by the client as a tree, which
/// fades and is cut like a map tree), `None` for any other tile.
fn tree_tile_picture(tile: &str) -> Option<&str> {
	tile.strip_prefix("tree:")?.split(':').next()
}

/// An extra tile as a sprite of its square: plain, in the pass its tile's geometry gives it; a floor item's picture in the late pass of its
/// square (items-on-surfaces.md I4).
fn extra_sprite(
	tile: &ExtraTile,
	world: &RenderWorld<'_>,
) -> DrawnSprite {
	let name = tile.name.as_str();
	let tree = tree_tile_picture(name);
	let name = tree.unwrap_or(name);
	// pzr:dev D573 a floor item keeps full alpha under a faded surface: the source says it takes the alpha of the surface under it, no stock picture measured it
	let pass = if name.starts_with(FLOOR_ITEM_PREFIX) {
		DrawPass::Late
	} else {
		world.pass_of_plain_sprite(name)
	};
	DrawnSprite {
		pass,
		name: name.to_owned(),
		lift_units: 0,
		alpha: 1.0,
		is_tree: tree.is_some(),
		branch_layer: false,
		leaf_layer: false,
		stump_piece: false,
		near_fade: false,
		grid_offset: None,
		shift_pixels: (0, 0),
		cut: None,
		late_shifted: false,
		lit_as: LitAs::Object,
		tint: tile.tint,
	}
}

/// objects.md D2a: the closed west-edge sprite lies this many pixels left of the mirror of the closed north-edge sprite of its group
/// (the left edge of the picture: 17 of 29 groups of `fixtures_doors_01` and `_02` exactly, 5 one pixel less, a few more). The stock's door
/// stands where its west sprite does (the `r_doorway` door fits at a shift of 0 against our flat sprite, 2 against the plain mirror).
const WEST_DOOR_LEFT_OF_MIRROR_PIXELS: i32 = 2;

/// objects.md D2a, Q076: a closed west-edge door keeps the shape of its flat sprite and takes the colours of the closed north-edge picture
/// of its group turned left to right, which is what the stock's door mesh shows, instead of the darker flat west sprite.
pub fn repaint_west_doors(
	raws: &mut [RawSquare],
	library: &mut SpriteLibrary,
	skins: &DoorSkins,
) {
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

/// objects.md D2a, models-scene.md MS22, Q272: a gate or fence door the stock draws from its 3D model takes the picture, shape and depth the
/// model camera makes of it, in place of the flat sprite the artists made. Only a gate drawn whole and fully opaque (as for the west
/// doors): a gate that fades or is cut keeps its flat sprite.
pub fn model_gates(
	raws: &mut [RawSquare],
	library: &mut SpriteLibrary,
	gates: &GateModels,
) {
	let names: BTreeSet<String> = raws
		.iter()
		.flat_map(|raw| raw.sprites.iter())
		.filter(|sprite| is_plain_closed_door(sprite) && gates.has_model(&sprite.name))
		.map(|sprite| sprite.name.clone())
		.collect();
	library.load(names.iter().map(String::as_str));
	for sprite in raws.iter_mut().flat_map(|raw| raw.sprites.iter_mut()) {
		if is_plain_closed_door(sprite) && gates.has_model(&sprite.name) {
			let own_name = sprite.name.clone();
			let modelled = library.drawn_from_model(&own_name, || gates.picture_of(&own_name));
			// The stock draws the model with its float camera, 0.44 pixel lower than the whole-pixel place like the late-pass group
			// (edges-and-shadows.md E3): measured on the `r_roof_z1` gate, 6.3 of 255 against 8.7 without. Only the shift extra applies it.
			sprite.late_shifted |= modelled != own_name;
			sprite.name = modelled;
		}
	}
}

/// A door that is drawn whole and fully opaque: doors that fade or are seen through a cut-away wall are not measured (objects.md D2).
fn is_plain_closed_door(sprite: &DrawnSprite) -> bool {
	sprite.alpha >= 1.0 && sprite.cut.is_none() && !sprite.near_fade
}

/// Replaces the sprites of cut walls by their cut-down versions (cutaway.md C9).
pub fn cut_walls_down(
	raws: &mut [RawSquare],
	library: &mut SpriteLibrary,
) {
	for sprite in raws.iter_mut().flat_map(|raw| raw.sprites.iter_mut()) {
		if let Some(parts) = sprite.cut.take() {
			sprite.name = library.cut_version(&sprite.name, &parts);
		}
	}
}

#[cfg(test)]
#[path = "gather_tests.rs"]
mod tests;
