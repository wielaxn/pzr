//! Where basements go in a new world (spec map-extras.md B6).
//!
//! Placement is exact: a function of the world seed text, the definitions and the locations. One generator,
//! seeded from the text, serves every location in registration order; a location draws one whole number below
//! the number of its choices. A save keeps the placements it was made with (B9), so no existing world changes.

use std::collections::HashMap;

use pz_core::rng::SeedRandom;
use pz_data_maps::basements::{BasementDefinition, DefinitionSet, Placement, SpawnLocation, Stamp};
use pz_data_maps::grid::cell_of_square;

/// B6f: the level a stamp without a room (not an outside area) counts as having.
const NO_ROOM_LEVEL: i32 = -100;

/// A basement the catalog can offer: its definition and what its stamp says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogBasement {
	pub definition: BasementDefinition,
	/// B4: the size of its single building.
	pub width: i32,
	pub height: i32,
	/// The levels the stamp covers (a basement's lowest level is the location's level minus this).
	pub levels: i32,
	/// B6f: the highest level of a room of its building (not an outside area); with the lowest level it gives the
	/// level range the overlap rule uses.
	pub highest_room_level: i32,
}

/// An access stamp the catalog can place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogAccess {
	pub definition: BasementDefinition,
}

/// The usable basements and access stamps of a map, in definition order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
	pub basements: Vec<CatalogBasement>,
	pub access: HashMap<String, CatalogAccess>,
	/// Definitions left out, with the reason (no stamp file, not exactly one building).
	pub left_out: Vec<String>,
}

impl Catalog {
	/// B4: the basements whose stamp could be read and has exactly one building, and the access definitions
	/// whose stamp could be read. `load_basement` and `load_access` give a stamp by its file stem.
	pub fn build(
		definitions: &DefinitionSet,
		load_basement: &dyn Fn(&str) -> Option<Stamp>,
		load_access: &dyn Fn(&str) -> Option<Stamp>,
	) -> Catalog {
		let mut catalog = Catalog::default();
		for definition in &definitions.basements {
			let Some(stamp) = load_basement(&definition.name) else {
				catalog
					.left_out
					.push(format!("{}: no readable stamp", definition.name));
				continue;
			};
			let Some((_, _, width, height)) = stamp.single_building_bounds() else {
				catalog
					.left_out
					.push(format!("{}: not exactly one building", definition.name));
				continue;
			};
			catalog.basements.push(CatalogBasement {
				definition: definition.clone(),
				width,
				height,
				levels: stamp.levels,
				highest_room_level: stamp.highest_room_level().unwrap_or(NO_ROOM_LEVEL),
			});
		}
		for definition in &definitions.access {
			if load_access(&definition.name).is_some() {
				catalog.access.insert(
					definition.name.clone(),
					CatalogAccess {
						definition: definition.clone(),
					},
				);
			} else {
				catalog
					.left_out
					.push(format!("{}: no readable access stamp", definition.name));
			}
		}
		catalog
	}

	fn basement_named(&self, name: &str) -> Option<&CatalogBasement> {
		self.basements.iter().find(|b| b.definition.name == name)
	}
}

/// The level range and box of a placed basement, for the overlap rule (B6f).
#[derive(Debug, Clone, Copy)]
struct PlacedBox {
	x: i32,
	y: i32,
	width: i32,
	height: i32,
	lowest: i32,
	highest: i32,
}

impl PlacedBox {
	/// B6f: the boxes overlap and so do the level ranges, both ends included. The rooms are not looked at
	/// (quirk Q064).
	fn overlaps(&self, other: &PlacedBox) -> bool {
		let across = i64::from(self.x) < i64::from(other.x) + i64::from(other.width)
			&& i64::from(other.x) < i64::from(self.x) + i64::from(self.width)
			&& i64::from(self.y) < i64::from(other.y) + i64::from(other.height)
			&& i64::from(other.y) < i64::from(self.y) + i64::from(self.height);
		across && self.lowest <= other.highest && other.lowest <= self.highest
	}
}

fn box_of_placed(catalog: &Catalog, placement: &Placement) -> Option<PlacedBox> {
	let basement = catalog.basement_named(&placement.name)?;
	Some(PlacedBox {
		x: placement.x,
		y: placement.y,
		width: placement.width,
		height: placement.height,
		lowest: placement.z,
		highest: placement.z.saturating_add(basement.highest_room_level),
	})
}

/// B6c: the definitions a location considers: the names it writes (in order, an unknown name skipped, a name
/// twice counting twice), else every basement in definition order.
fn candidates<'a>(location: &SpawnLocation, catalog: &'a Catalog) -> Vec<&'a CatalogBasement> {
	match location
		.choices
		.as_deref()
		.filter(|names| !names.is_empty())
	{
		Some(names) => names
			.iter()
			.filter_map(|name| catalog.basement_named(name))
			.collect(),
		None => catalog.basements.iter().collect(),
	}
}

/// B6: the basements a location offers, given the basements placed before it (placements whose names are not
/// basements of the catalog, such as access stamps, are ignored). `cell_in_map` says whether a cell belongs to
/// the map.
pub fn choices_for<'a>(
	location: &SpawnLocation,
	catalog: &'a Catalog,
	placed: &[Placement],
	cell_in_map: &dyn Fn((i32, i32)) -> bool,
) -> Vec<&'a CatalogBasement> {
	if !cell_in_map((cell_of_square(location.x), cell_of_square(location.y))) {
		return Vec::new();
	}
	let earlier: Vec<PlacedBox> = placed
		.iter()
		.filter_map(|p| box_of_placed(catalog, p))
		.collect();
	candidates(location, catalog)
		.into_iter()
		.filter(|basement| basement.definition.stair_direction == location.direction)
		.filter(|basement| fits_and_is_free(location, basement, &earlier))
		.collect()
}

/// B6c (2), (3), (5): the basement's box from the stair square fits the zone (when the zone is larger than one
/// square each way) and overlaps no earlier basement.
fn fits_and_is_free(
	location: &SpawnLocation,
	basement: &CatalogBasement,
	earlier: &[PlacedBox],
) -> bool {
	let Some((x, y)) = stair_origin(location, &basement.definition) else {
		return false;
	};
	if is_zone_form(location) && !fits_in_zone(location, (x, y), (basement.width, basement.height))
	{
		return false;
	}
	let lowest = location.z.saturating_sub(basement.levels);
	let candidate = PlacedBox {
		x,
		y,
		width: basement.width,
		height: basement.height,
		lowest,
		highest: lowest.saturating_add(basement.highest_room_level),
	};
	!earlier.iter().any(|p| p.overlaps(&candidate))
}

/// B6c (3), B6d (quirk Q065): a location larger than one square both ways is placed by its stair square; a
/// narrower one is placed by its own corner.
fn is_zone_form(location: &SpawnLocation) -> bool {
	location.width > 1 && location.height > 1
}

/// B6c (2): the stamp's corner when its stair is on the location's stair square.
fn stair_origin(location: &SpawnLocation, definition: &BasementDefinition) -> Option<(i32, i32)> {
	Some((
		location.stair_x.checked_sub(definition.stair_x)?,
		location.stair_y.checked_sub(definition.stair_y)?,
	))
}

fn fits_in_zone(location: &SpawnLocation, (x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
	i64::from(x) >= i64::from(location.x)
		&& i64::from(x) + i64::from(width) <= i64::from(location.x) + i64::from(location.width)
		&& i64::from(y) >= i64::from(location.y)
		&& i64::from(y) + i64::from(height) <= i64::from(location.y) + i64::from(location.height)
}

/// B6d (quirk Q065): the placement of a chosen basement. A location of one square (or one row) places the
/// stamp by the location's corner, whatever its stair offset says.
pub fn basement_placement(
	location: &SpawnLocation,
	basement: &CatalogBasement,
) -> Option<Placement> {
	let (stair_based_x, stair_based_y) = stair_origin(location, &basement.definition)?;
	let (x, y) = if is_zone_form(location) {
		(stair_based_x, stair_based_y)
	} else {
		(
			location.x.checked_sub(basement.definition.stair_x)?,
			location.y.checked_sub(basement.definition.stair_y)?,
		)
	};
	Some(Placement {
		x,
		y,
		z: location.z.checked_sub(basement.levels)?,
		width: basement.width,
		height: basement.height,
		name: basement.definition.name.clone(),
	})
}

/// B6e: the access stamp a location names, placed so that its stair meets the placed basement's stair, at the
/// location's level; nothing when the location names none or the name is not an access definition.
pub fn access_placement(
	location: &SpawnLocation,
	catalog: &Catalog,
	basement: (&Placement, &CatalogBasement),
) -> Option<Placement> {
	let access = &catalog.access.get(location.access.as_deref()?)?.definition;
	let (placement, chosen) = basement;
	Some(Placement {
		x: placement
			.x
			.checked_add(chosen.definition.stair_x)?
			.checked_sub(access.stair_x)?,
		y: placement
			.y
			.checked_add(chosen.definition.stair_y)?
			.checked_sub(access.stair_y)?,
		z: location.z,
		width: access.width,
		height: access.height,
		name: access.name.clone(),
	})
}

/// B6: places the locations in order: for each, one of its choices drawn from the shared generator, then its
/// access stamp. A location with no choice draws nothing and gets nothing.
pub fn place_all(
	locations: &[SpawnLocation],
	catalog: &Catalog,
	cell_in_map: &dyn Fn((i32, i32)) -> bool,
	rng: &mut SeedRandom,
) -> Vec<Placement> {
	let mut placed: Vec<Placement> = Vec::new();
	for location in locations {
		let choices = choices_for(location, catalog, &placed, cell_in_map);
		if choices.is_empty() {
			continue;
		}
		let drawn = rng.next_below(i32::try_from(choices.len()).unwrap_or(i32::MAX));
		let chosen = choices[usize::try_from(drawn).unwrap_or(0)];
		let Some(basement) = basement_placement(location, chosen) else {
			continue;
		};
		let access = access_placement(location, catalog, (&basement, chosen));
		placed.push(basement);
		placed.extend(access);
	}
	placed
}

/// B6a: the placements of a world made from a seed text.
pub fn place_world(
	seed_text: &str,
	locations: &[SpawnLocation],
	catalog: &Catalog,
	cell_in_map: &dyn Fn((i32, i32)) -> bool,
) -> Vec<Placement> {
	place_all(
		locations,
		catalog,
		cell_in_map,
		&mut SeedRandom::from_seed_text(seed_text),
	)
}

#[cfg(test)]
mod tests;
