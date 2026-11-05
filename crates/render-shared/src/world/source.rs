//! Loading the world from an install: map folders, tile definitions, and the squares of chunks created on demand.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_data::maps::grid::{CHUNK_SQUARES, ChunkPos, chunk_of};
use pz_data::maps::objects::{CreatedChunk, MapObject, TileSprites, create_chunk};
use pz_data::maps::{DEFAULT_MAP_SETTING, MetaGrid, maps_root, open_map_folders};
use pz_data::script::script_sources;
use pz_data::tiles::{load_sprite_table, object_type_index, read_entity_sprites, stock_tile_files};
use pz_erosion::chunk::ChunkSquare;
use pz_erosion::square::{SquareErosion, SquareObject};

use super::erosion::{Erosion, ErosionSetup};
use super::exterior::{columns_under_a_floor, is_exterior};
use super::lamps::lit_lamp_overlay;

/// One object of a square: the sprite it shows and the sprites attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSprites {
	pub shown: String,
	pub attached: Vec<String>,
	/// A lit lamp's second sprite, drawn over the square (lighting.md Li7).
	pub lamp_overlay: Option<String>,
}

/// What one square holds: its objects in list order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquareContents {
	pub objects: Vec<ObjectSprites>,
}

impl SquareContents {
	/// The sprites in drawing order: each object's shown sprite, then the sprites attached to it. An object whose
	/// picture is empty is in the list but draws nothing (a plant in winter, `spec/data/erosion.md` R36).
	pub fn sprite_names(&self) -> Vec<String> {
		self.objects
			.iter()
			.flat_map(|o| std::iter::once(o.shown.clone()).chain(o.attached.iter().cloned()))
			.filter(|name| !name.is_empty())
			.collect()
	}

	/// The overlay sprites of the square's lit lamps.
	pub fn lamp_overlays(&self) -> Vec<String> {
		self.objects
			.iter()
			.filter_map(|o| o.lamp_overlay.clone())
			.collect()
	}
}

/// The loaded map and sprite definitions of an install, with the chunks made so far.
pub struct WorldSource {
	grid: MetaGrid,
	sprites: TileSprites,
	chunks: HashMap<ChunkPos, CreatedChunk>,
	erosion: Erosion,
	/// The level 0 squares whose objects erosion changed, by world position (the others show the map's objects).
	eroded: HashMap<(i32, i32), Vec<ObjectSprites>>,
	/// Problems met while loading and creating chunks (the game logs and carries on).
	pub problems: Vec<String>,
}

impl WorldSource {
	/// Reads the map folders of the default `Map` setting and the stock tile definitions of an install, and starts the
	/// erosion of a world set up as `erosion` says.
	pub fn open(install: &Path, erosion: &ErosionSetup) -> Result<WorldSource, String> {
		let roots: Vec<PathBuf> = vec![maps_root(install)];
		let found = open_map_folders(DEFAULT_MAP_SETTING, &roots).map_err(|e| e.to_string())?;
		let grid = MetaGrid::load(found.folders);
		let entities =
			read_entity_sprites(&script_sources(install, &[])).map_err(|e| e.to_string())?;
		let table = load_sprite_table(&stock_tile_files(install), &[], &entities);
		let mut problems = grid.problems.clone();
		problems.extend(table.problems.iter().cloned());
		let erosion = Erosion::start(erosion);
		if let Some(warning) = erosion.warning() {
			problems.insert(0, warning);
		}
		Ok(WorldSource {
			grid,
			sprites: TileSprites::new(table.sprites),
			chunks: HashMap::new(),
			erosion,
			eroded: HashMap::new(),
			problems,
		})
	}

	/// The loaded map's rooms and buildings.
	pub fn grid(&self) -> &MetaGrid {
		&self.grid
	}

	/// What the pictures of this world leave out because of erosion, for the sidecar's `unsupported` list.
	pub fn erosion_unsupported(&self) -> Vec<String> {
		self.erosion.unsupported()
	}

	/// Makes the chunk holding a square if it is not made yet, and lets erosion dress its level 0 squares.
	pub fn ensure_chunk_of(&mut self, x: i32, y: i32) {
		let pos = (chunk_of(x), chunk_of(y));
		if self.chunks.contains_key(&pos) {
			return;
		}
		let created = create_chunk(&self.grid, &mut self.sprites, pos);
		self.problems.extend(created.problems.iter().cloned());
		self.chunks.insert(pos, created);
		self.dress_chunk(pos);
	}

	/// The square at (x, y, z), `None` when its chunk is not made or the square does not exist.
	pub fn square_at(&self, x: i32, y: i32, z: i32) -> Option<SquareContents> {
		let chunk = self.chunks.get(&(chunk_of(x), chunk_of(y)))?;
		let (lx, ly) = local_square(x, y);
		let map_objects = chunk.squares.get(&(z, lx, ly))?;
		if z == 0
			&& let Some(eroded) = self.eroded.get(&(x, y))
		{
			return Some(SquareContents {
				objects: eroded.clone(),
			});
		}
		let objects = map_objects
			.objects
			.iter()
			.map(|object| self.object_sprites(object))
			.collect();
		Some(SquareContents { objects })
	}

	fn object_sprites(&self, object: &MapObject) -> ObjectSprites {
		ObjectSprites {
			shown: self.sprites.name(object.visible_sprite()).to_owned(),
			attached: object
				.attached
				.iter()
				.map(|&key| self.sprites.name(key).to_owned())
				.collect(),
			lamp_overlay: lit_lamp_overlay(&self.sprites, object),
		}
	}

	/// Visits the level 0 squares of a made chunk once (erosion R10) and keeps the objects of those it changed.
	fn dress_chunk(&mut self, pos: ChunkPos) {
		let squares = self.level_zero_squares(pos);
		let Some(result) = self.erosion.visit(pos, &squares) else {
			return;
		};
		let changed: Vec<((i32, i32), Vec<ObjectSprites>)> = squares
			.iter()
			.zip(&result.squares)
			.filter(|(_, eroded)| eroded.record.is_some())
			.filter_map(|(square, eroded)| {
				let objects = self.eroded_objects(pos, square, eroded)?;
				Some(((square.x, square.y), objects))
			})
			.collect();
		self.eroded.extend(changed);
	}

	/// The squares of level 0 that hold objects, as erosion wants them: rows (y) outer, columns (x) inner, which is the
	/// order the plant picture cycle depends on (`spec/data/erosion.md` R38).
	fn level_zero_squares(&self, pos: ChunkPos) -> Vec<ChunkSquare> {
		let Some(chunk) = self.chunks.get(&pos) else {
			return Vec::new();
		};
		let under_a_floor = columns_under_a_floor(&self.sprites, chunk);
		let wall_type = object_type_index("wall");
		let mut squares: Vec<ChunkSquare> = chunk
			.squares
			.range((0, 0, 0)..(1, 0, 0))
			.filter(|(_, square)| !square.objects.is_empty())
			.map(|(&(_, lx, ly), square)| {
				let (x, y) = (
					pos.0 * CHUNK_SQUARES + i32::from(lx),
					pos.1 * CHUNK_SQUARES + i32::from(ly),
				);
				ChunkSquare {
					x,
					y,
					objects: square
						.objects
						.iter()
						.map(|o| self.sprites.name(o.visible_sprite()).to_owned())
						.collect(),
					exterior: is_exterior(&self.grid, &under_a_floor, (x, y), (lx, ly)),
					holds_wall: square.objects.iter().any(|o| {
						let sprite = self.sprites.sprite(o.visible_sprite());
						wall_type.is_some() && sprite.object_type == wall_type
					}),
				}
			})
			.collect();
		squares.sort_by_key(|square| (square.y, square.x));
		squares
	}

	/// The objects of an eroded square: the map's objects that stayed (lamps and attachments intact) and the objects
	/// erosion made, in the list places erosion gave them.
	fn eroded_objects(
		&self,
		pos: ChunkPos,
		square: &ChunkSquare,
		eroded: &SquareErosion,
	) -> Option<Vec<ObjectSprites>> {
		let (lx, ly) = local_square(square.x, square.y);
		let originals = &self.chunks.get(&pos)?.squares.get(&(0, lx, ly))?.objects;
		let mut remaining = originals.iter();
		let mut objects = Vec::with_capacity(eroded.objects.len());
		for object in &eroded.objects {
			match object {
				SquareObject::Map(name) => {
					let original = remaining
						.by_ref()
						.find(|o| self.sprites.name(o.visible_sprite()) == name)?;
					objects.push(self.object_sprites(original));
				}
				SquareObject::Erosion(made) => objects.push(ObjectSprites {
					shown: made.picture.clone(),
					attached: made.attached.clone(),
					lamp_overlay: None,
				}),
			}
		}
		Some(objects)
	}
}

/// A square's place inside its chunk.
fn local_square(x: i32, y: i32) -> (u8, u8) {
	let side = CHUNK_SQUARES;
	(x.rem_euclid(side) as u8, y.rem_euclid(side) as u8)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn object(shown: &str, attached: &[&str]) -> ObjectSprites {
		ObjectSprites {
			shown: shown.to_owned(),
			attached: attached.iter().map(|name| (*name).to_owned()).collect(),
			lamp_overlay: None,
		}
	}

	#[test]
	fn an_object_with_an_empty_picture_stays_in_the_list_but_draws_nothing() {
		let square = SquareContents {
			objects: vec![
				object("blends_natural_01_1", &[]),
				object("", &[]),
				object("f_bushes_1_4", &["f_bushes_1_68"]),
			],
		};
		assert_eq!(
			square.sprite_names(),
			["blends_natural_01_1", "f_bushes_1_4", "f_bushes_1_68"]
		);
		assert_eq!(square.objects.len(), 3);
	}
}
