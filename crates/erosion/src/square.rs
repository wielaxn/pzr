//! The erosion of one square over time: the first visit when its chunk loads (spec `spec/data/erosion.md`, R10 to
//! R23, R35) and later visits that apply the clock and the date (R50).

use crate::bloom::in_bloom;
use crate::category::Category;
use crate::decision::{Decision, SquareInput, SquareNumbers, decide};
use crate::display_season::{display_season, grass_floor_limit};
use crate::pictures::{GRASS_NAME, Look, bush_look, grass_look, plant_look, tree_look};
use crate::plant_pictures::{PictureList, PlantPictures};
use crate::position::{ErosionTables, magic_number};
use crate::record::Record;
use crate::season::SeasonOnDate;

/// Display seasons whose plant picture comes from the picture cycle: spring and autumn (R36).
const SPRING_DISPLAY: u8 = 1;
const AUTUMN_DISPLAY: u8 = 4;

/// What a visit needs to know about the world: the tables, the erosion clock and the date.
#[derive(Debug, Clone, Copy)]
pub struct ErosionEnv<'a> {
	pub tables: &'a ErosionTables,
	/// The erosion clock, a whole number from 0 (R50 to R53).
	pub clock: i32,
	/// The season, season day and season length of the game date (R44).
	pub date: SeasonOnDate,
}

/// An object made by erosion: its picture, its name and the pictures attached to it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ErosionObject {
	/// Empty for a plant in winter, which draws nothing.
	pub picture: String,
	pub name: String,
	pub attached: Vec<String>,
}

/// One object of the square's list after erosion: as the map left it, or made by erosion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SquareObject {
	Map(String),
	Erosion(ErosionObject),
}

/// The erosion object that is in the object list, and what it shows.
#[derive(Debug, Clone, Copy)]
struct Shown {
	/// Place in the object list.
	index: usize,
	/// The display season of the picture built last; `None` before the first picture.
	display_season: Option<u8>,
}

/// What a later visit needs about the square.
#[derive(Debug, Clone)]
struct SquareFacts {
	x: i32,
	y: i32,
	magic: f32,
	floor: String,
}

/// A square after erosion: its record, its object list and the memory the next visit needs.
#[derive(Debug, Clone)]
pub struct SquareErosion {
	/// The square's growth; `None` when the rules leave it alone.
	pub record: Option<Record>,
	/// The object list after erosion.
	pub objects: Vec<SquareObject>,
	facts: SquareFacts,
	shown: Option<Shown>,
}

impl SquareErosion {
	/// The first visit of a square (R10 to R23), then its showing at the clock and date of `env` (R50).
	pub fn first_visit(
		env: &ErosionEnv<'_>,
		plants: &mut PlantPictures,
		square: &SquareInput<'_>,
		numbers: &SquareNumbers,
	) -> SquareErosion {
		let mut eroded = SquareErosion {
			record: None,
			objects: square
				.objects
				.iter()
				.map(|name| SquareObject::Map(name.clone()))
				.collect(),
			facts: SquareFacts {
				x: square.x,
				y: square.y,
				magic: magic_number(numbers.draw),
				floor: square.objects.first().cloned().unwrap_or_default(),
			},
			shown: None,
		};
		if let Some(decision) = decide(&env.tables.spec, square, numbers) {
			eroded.apply(square, decision);
			eroded.revisit(env, plants);
		}
		eroded
	}

	/// R50: a later visit. The record shows once the clock reaches its first appearance, grows with the clock, and
	/// its picture is rebuilt only when its step or its display season changed.
	pub fn revisit(&mut self, env: &ErosionEnv<'_>, plants: &mut PlantPictures) {
		let Some(record) = self.record else { return };
		if !record.shows_at(env.clock) {
			return;
		}
		let step = record.step_at(env.clock);
		let display = self.display_season_of(&record, env);
		let built = self.shown.and_then(|shown| shown.display_season);
		if built == Some(display) && step == record.step_reached {
			return;
		}
		let Some((look, name)) = self.look(env, plants, &record, step, display, built.is_none())
		else {
			return;
		};
		self.show(
			ErosionObject {
				picture: look.picture,
				name,
				attached: look.attached,
			},
			display,
		);
		if let Some(record) = self.record.as_mut() {
			record.step_reached = step;
		}
	}

	/// Replaces the map objects the decision removes and keeps the place of one that stays (R35).
	fn apply(&mut self, square: &SquareInput<'_>, decision: Decision) {
		self.objects.clear();
		for (index, name) in square.objects.iter().enumerate() {
			if decision.removed.contains(&index) {
				continue;
			}
			if decision.in_place == Some(index) {
				self.shown = Some(Shown {
					index: self.objects.len(),
					display_season: None,
				});
				self.objects
					.push(SquareObject::Erosion(ErosionObject::default()));
			} else {
				self.objects.push(SquareObject::Map(name.clone()));
			}
		}
		self.record = Some(decision.record);
	}

	/// Puts the object in its place in the list, at the end if the record has not shown yet.
	fn show(&mut self, object: ErosionObject, display_season: u8) {
		let index = match self.shown {
			Some(shown) => shown.index,
			None => {
				self.objects
					.push(SquareObject::Erosion(ErosionObject::default()));
				self.objects.len() - 1
			}
		};
		self.objects[index] = SquareObject::Erosion(object);
		self.shown = Some(Shown {
			index,
			display_season: Some(display_season),
		});
	}

	/// R30, R31: the display season of the record on this date.
	fn display_season_of(&self, record: &Record, env: &ErosionEnv<'_>) -> u8 {
		let display = display_season(record.category, &env.date, self.facts.magic);
		match record.category {
			Category::Grass => display.max(grass_floor_limit(&self.facts.floor)),
			_ => display,
		}
	}

	/// R32 to R39: the pictures and the name of the record at this step and display season. `placement` is true when
	/// the object is made now (a plant then asks the picture cycle for a placement, otherwise for a change).
	fn look(
		&self,
		env: &ErosionEnv<'_>,
		plants: &mut PlantPictures,
		record: &Record,
		step: u8,
		display: u8,
		placement: bool,
	) -> Option<(Look, String)> {
		let kinds = &env.tables.spec.kinds;
		let magic = self.facts.magic;
		if record.category == Category::Grass {
			return Some((
				grass_look(record.kind, step, display),
				GRASS_NAME.to_owned(),
			));
		}
		let kind = kinds.get(record.category, usize::from(record.kind))?;
		let bloom = in_bloom(kind, &env.date, magic);
		let look = match record.category {
			Category::Tree => tree_look(kind, step, display),
			Category::Bush => bush_look(record.kind, step, display, bloom),
			_ => {
				let list_picture = self.plant_list_picture(plants, record.kind, display, placement);
				plant_look(record.kind, display, list_picture, bloom)
			}
		};
		Some((look, kind.name.clone()))
	}

	/// R38: the picture number of a spring or autumn plant, from the cycle; 0 for the other display seasons.
	fn plant_list_picture(
		&self,
		plants: &mut PlantPictures,
		kind: u8,
		display: u8,
		placement: bool,
	) -> u8 {
		let list = match display {
			SPRING_DISPLAY => PictureList::Spring,
			AUTUMN_DISPLAY => PictureList::Autumn,
			_ => return 0,
		};
		let (x, y) = (self.facts.x, self.facts.y);
		let within_list = if placement {
			plants.for_placement(kind, list, x, y)
		} else {
			plants.for_change(kind, list, x, y)
		};
		list.first_picture() + within_list
	}
}

#[cfg(test)]
mod tests;
