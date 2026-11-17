//! The light grids of one picture, one per level it draws, and the colour of a sprite on a square (`spec/render/lighting-grid.md`,
//! `lighting-draw.md`).

use std::collections::BTreeMap;

use pz_light::{FLOW_REACH_SQUARES, Light, LightArea, LightGrid, WallSides, wall_light};
use pz_world::Level;

use super::SeenSquares;
use super::lamp_sources::{LampRules, SwitchStates};
use super::level_facts::LevelFacts;
use super::sky::SkyColours;
use super::sprite_light::{LightRole, LitAs, SpriteLight};
use crate::projection::TILE_WIDTH_UNITS;
use crate::world::RenderWorld;

/// Half the width of a tile's diamond, in pixels of the world picture.
const HALF_TILE_WIDTH_PIXELS: f64 = TILE_WIDTH_UNITS / 2.0;

/// The states of the switches a picture's lamps and room lights read.
#[derive(Debug, Clone, Copy)]
pub struct SwitchRules<'a> {
	/// The states the picture's scene lists for its switches; a switch not listed has the state the world gives it.
	pub listed: &'a SwitchStates,
	/// A room switch the scene does not list counts as off (see [`LampRules`]).
	pub unlisted_rooms_are_dark: bool,
}

/// The colours the squares of a picture are lit with.
#[derive(Debug)]
pub struct SquareLights {
	/// `None`: nothing is darkened, every sprite is drawn at full strength.
	grids: Option<BTreeMap<Level, LightGrid>>,
	/// Whether a wall's corners are nudged (Q295).
	nudges_walls: bool,
	/// What a sprite whose tile forces the ambient is multiplied by (LD6).
	ambient: Light,
	/// The squares the player has seen as of this picture.
	seen: SeenSquares,
	/// The level whose floors the vision polygon darkens (the player's), when the polygon is drawn.
	vision_shadow_level: Option<Level>,
}

/// One square's place, its four floor vertex colours and its four colours at the top of the wall.
pub type SquareVertices = ((i32, i32), [Light; 4], [Light; 4]);

impl SquareLights {
	/// Every sprite at full strength: the lighting is switched off.
	pub fn everything_lit(seen: SeenSquares) -> SquareLights {
		SquareLights {
			grids: None,
			nudges_walls: false,
			ambient: Light::FULL,
			seen,
			vision_shadow_level: None,
		}
	}

	/// The same lights, with the floors of `level` darkened by the vision polygon (VD7) where it lies in the shadow.
	pub fn with_vision_shadow_on(
		self,
		level: Option<Level>,
	) -> SquareLights {
		SquareLights {
			vision_shadow_level: level,
			..self
		}
	}

	/// The light of the squares the picture draws: `drawn` lists each level with the rectangle of squares drawn on it, `sky` is the sky light,
	/// and `seen` says which squares the player has seen.
	pub fn of_picture(
		world: &RenderWorld<'_>,
		drawn: &[(Level, LightArea)],
		sky: SkyColours,
		seen: SeenSquares,
		nudges_walls: bool,
		switches: SwitchRules<'_>,
		stock_vertices: &BTreeMap<(i32, i32, i32), [u32; 8]>,
	) -> SquareLights {
		let lamp_rules = LampRules {
			listed: switches.listed,
			unlisted_rooms_are_dark: switches.unlisted_rooms_are_dark,
			seed_text: world.view().seed().text(),
			street_lights_are_on: sky.street_lights_are_on,
		};
		let grids = grids_of_levels(world, drawn, sky.ground, &seen, &lamp_rules, stock_vertices);
		SquareLights {
			grids: Some(grids),
			nudges_walls,
			ambient: sky.ambient,
			seen,
			vision_shadow_level: None,
		}
	}

	/// Whether the player has seen the square.
	pub fn is_seen(
		&self,
		(x, y, level): (i32, i32, Level),
	) -> bool {
		self.seen.is_seen(x, y, level)
	}

	/// The colours a sprite of the square at (`x`, `y`, `level`) is multiplied by. A square the grids do not hold (a tile a scene adds where the
	/// world has no square) is drawn at full strength.
	///
	/// `north_corner` is where the square's diamond starts at the top, in the world picture's pixels: a floor is shaded over the diamond.
	pub fn sprite_light(
		&self,
		place: (i32, i32, Level),
		lit_as: LitAs,
		north_corner: (f64, f64),
	) -> SpriteLight {
		let light = self.lit(place, lit_as, north_corner);
		if lit_as == LitAs::Floor && self.vision_shadow_level == Some(place.2) {
			light.darkened_by_vision()
		} else {
			light
		}
	}

	fn lit(
		&self,
		place: (i32, i32, Level),
		lit_as: LitAs,
		north_corner: (f64, f64),
	) -> SpriteLight {
		let role = match lit_as {
			LitAs::Floor => LightRole::Floor,
			LitAs::Wall(_) => LightRole::Wall,
			LitAs::Object | LitAs::Ambient | LitAs::Unlit => LightRole::Object,
		};
		self.lit_by_the_grids(place, lit_as, north_corner).of_role(role)
	}

	fn lit_by_the_grids(
		&self,
		(x, y, level): (i32, i32, Level),
		lit_as: LitAs,
		north_corner: (f64, f64),
	) -> SpriteLight {
		let Some(grids) = &self.grids else {
			return SpriteLight::FULL;
		};
		if lit_as == LitAs::Ambient {
			return SpriteLight::uniform(self.ambient);
		}
		if lit_as == LitAs::Unlit {
			return SpriteLight::FULL;
		}
		let Some(grid) = grids.get(&level) else {
			return SpriteLight::FULL;
		};
		let (Some(colour), Some(vertices), Some(upper)) =
			(grid.square_light(x, y), grid.floor_vertices(x, y), grid.upper_vertices(x, y))
		else {
			return SpriteLight::FULL;
		};
		match lit_as {
			LitAs::Object | LitAs::Ambient | LitAs::Unlit => SpriteLight::uniform(colour),
			LitAs::Floor => SpriteLight::floor(
				vertices,
				((north_corner.0 - HALF_TILE_WIDTH_PIXELS) as f32, north_corner.1 as f32),
			),
			LitAs::Wall(sides) => SpriteLight::of_wall(self.wall_light(vertices, upper, sides)),
		}
	}

	/// The colour of the square itself, the one objects are lit with.
	pub fn square_colour(
		&self,
		x: i32,
		y: i32,
		level: Level,
	) -> Light {
		self.grids
			.as_ref()
			.and_then(|grids| grids.get(&level))
			.and_then(|grid| grid.square_light(x, y))
			.unwrap_or(Light::FULL)
	}

	/// The colour of every square the grid of `level` holds, with its place.
	pub fn colours_of_level(
		&self,
		level: Level,
	) -> Vec<((i32, i32), Light)> {
		let Some(grid) = self.grids.as_ref().and_then(|grids| grids.get(&level)) else {
			return Vec::new();
		};
		grid.area()
			.squares()
			.filter_map(|(x, y)| Some(((x, y), grid.square_light(x, y)?)))
			.collect()
	}

	/// The floor vertex colours and the colours at the top of the wall of every square the grid of `level` shows, with its place.
	pub fn vertices_of_level(
		&self,
		level: Level,
	) -> Vec<SquareVertices> {
		let Some(grid) = self.grids.as_ref().and_then(|grids| grids.get(&level)) else {
			return Vec::new();
		};
		grid.area()
			.squares()
			.filter_map(|(x, y)| Some(((x, y), grid.floor_vertices(x, y)?, grid.upper_vertices(x, y)?)))
			.collect()
	}

	fn wall_light(
		&self,
		floor: [Light; 4],
		upper: [Light; 4],
		sides: WallSides,
	) -> pz_light::WallLight {
		wall_light(floor, upper, sides, self.nudges_walls)
	}
}

/// A square's colours as the stock lists them: the game's packed colour has alpha in the top byte, then blue, green and red.
fn light_of_packed(packed: u32) -> Light {
	let [red, green, blue, _] = packed.to_le_bytes();
	Light::new(red, green, blue)
}

/// The vertex colours a golden run recorded replace the computed ones of the squares it lists.
fn set_stock_vertices(
	grid: &mut LightGrid,
	level: Level,
	stock: &BTreeMap<(i32, i32, i32), [u32; 8]>,
) {
	for (&(x, y, z), packed) in stock {
		if z != level {
			continue;
		}
		let colours = packed.map(light_of_packed);
		grid.set_vertices(
			x,
			y,
			[colours[0], colours[1], colours[2], colours[3]],
			[colours[4], colours[5], colours[6], colours[7]],
		);
	}
}

/// The grids of the levels a picture draws.
fn grids_of_levels(
	world: &RenderWorld<'_>,
	drawn: &[(Level, LightArea)],
	sky: Light,
	seen: &SeenSquares,
	lamp_rules: &LampRules<'_>,
	stock_vertices: &BTreeMap<(i32, i32, i32), [u32; 8]>,
) -> BTreeMap<Level, LightGrid> {
	drawn
		.iter()
		.filter(|(level, area)| holds_squares(world, *level, *area))
		.map(|&(level, area)| {
			let mut grid = grid_of_level(world, level, area, sky, seen, lamp_rules);
			set_stock_vertices(&mut grid, level, stock_vertices);
			(level, grid)
		})
		.collect()
}

fn grid_of_level(
	world: &RenderWorld<'_>,
	level: Level,
	area: LightArea,
	sky: Light,
	seen: &SeenSquares,
	lamp_rules: &LampRules<'_>,
) -> LightGrid {
	// the facts cover what the grid reads: the flow reaches 16 squares beyond the squares, and an edge of the outermost one a square further
	let facts = LevelFacts::of(
		world,
		area.grown(FLOW_REACH_SQUARES + 1),
		level,
		seen,
		lamp_rules,
		area.grown(1),
	);
	LightGrid::compute(area, &facts, sky)
}

/// Whether any chunk under the area holds squares on the level (an empty level has nothing to light).
fn holds_squares(
	world: &RenderWorld<'_>,
	level: Level,
	area: LightArea,
) -> bool {
	const CHUNK_SIDE: i32 = 8;
	let (low, high) = (area.low, (area.high.0 - 1, area.high.1 - 1));
	(low.1.div_euclid(CHUNK_SIDE)..=high.1.div_euclid(CHUNK_SIDE)).any(|chunk_y| {
		(low.0.div_euclid(CHUNK_SIDE)..=high.0.div_euclid(CHUNK_SIDE)).any(|chunk_x| {
			world
				.view()
				.chunk((chunk_x, chunk_y))
				.is_some_and(|chunk| chunk.levels().contains(&level))
		})
	})
}
