//! The erosion of the natural ground: the grass, plants, bushes and trees the stock world shows where the map files
//! only place stand-ins (spec `spec/render/erosion.md`, `spec/data/erosion.md`; ledger `render.erosion.*`).
//!
//! The rules live in `pz-erosion`. This module owns what the renderer adds to them: loading the draw table of the
//! user's install, the start date and clock of the world, and visiting each chunk once when it is made. When the draw
//! table is missing the world carries no erosion objects at all, and says so in the sidecar's `unsupported` list;
//! it never falls back to made-up numbers.

use std::path::PathBuf;

use pz_erosion::ErosionTables;
use pz_erosion::calendar::{DEFAULT_TEMPERATURE_SETTING, GameDate, SeasonCalendar};
use pz_erosion::chunk::{ChunkErosion, ChunkSquare, visit_chunk};
use pz_erosion::draw_table::DEFAULT_TABLE_PATH;
pub use pz_erosion::plant_pictures::ErosionSwitches;
use pz_erosion::plant_pictures::PlantPictures;
use pz_erosion::season::SeasonOnDate;
use pz_erosion::square::ErosionEnv;

/// Year of a default world's start (spec `spec/data/erosion.md` R44: the default start is 9 July 1993).
const DEFAULT_START_YEAR: i32 = 1993;
const DEFAULT_START_MONTH: u32 = 7;
const DEFAULT_START_DAY: u32 = 9;
/// The erosion clock of a default world at its start (`spec/render/erosion.md` Inputs).
const DEFAULT_CLOCK: i32 = 0;

/// What the stock world does that this renderer leaves out, named in the sidecar (`spec/data/erosion.md`, "Walls, street
/// cracks, flower beds, wall vines and snow are not covered", question R-erosion-walls).
const NOT_DRAWN_BY_EROSION: &str = "erosion: wall cracks and vines, street cracks, flower beds, ferns (d_generic) and snow are not drawn";

/// A calendar date as a player reads it: month 1 to 12, day of month from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartDate {
	pub year: i32,
	pub month: u32,
	pub day: u32,
}

impl Default for StartDate {
	fn default() -> Self {
		StartDate {
			year: DEFAULT_START_YEAR,
			month: DEFAULT_START_MONTH,
			day: DEFAULT_START_DAY,
		}
	}
}

impl StartDate {
	/// R41: the date as the season object takes it, month 0 to 11 and the day of month minus one.
	fn game_date(self) -> GameDate {
		GameDate {
			year: self.year,
			month: self.month.saturating_sub(1),
			day: self.day as i32 - 1,
		}
	}
}

/// How the world starts, as far as erosion is concerned.
#[derive(Debug, Clone)]
pub struct ErosionSetup {
	/// The draw table file the prepare step made (`pz-erosion` `DEFAULT_TABLE_PATH`, relative to the repository).
	pub draw_table: PathBuf,
	pub start: StartDate,
	/// The erosion clock the pictures are made at (spec `spec/render/erosion.md`: 0 for a default start).
	pub clock: i32,
	/// The quirk switches (`docs/parity/fixes.md`, Q065); the parity harness runs the faithful profile.
	pub switches: ErosionSwitches,
}

impl ErosionSetup {
	/// A default world's start with the draw table at its default place under `repository_root`.
	pub fn default_in(repository_root: &std::path::Path) -> ErosionSetup {
		ErosionSetup {
			draw_table: repository_root.join(DEFAULT_TABLE_PATH),
			start: StartDate::default(),
			clock: DEFAULT_CLOCK,
			switches: ErosionSwitches::FAITHFUL,
		}
	}
}

/// The erosion of one world: working, or switched off because it cannot start.
pub(super) enum Erosion {
	Active(Box<ActiveErosion>),
	Unavailable { reason: String },
}

/// Everything a chunk visit needs: the tables, the plant picture cycle of the run, the clock and the season.
pub(super) struct ActiveErosion {
	tables: ErosionTables,
	plants: PlantPictures,
	clock: i32,
	date: SeasonOnDate,
}

impl Erosion {
	/// Loads the draw table and works out the season of the start date.
	pub(super) fn start(setup: &ErosionSetup) -> Erosion {
		match ErosionTables::load(&setup.draw_table) {
			Ok(tables) => Erosion::Active(Box::new(ActiveErosion::new(tables, setup))),
			Err(error) => Erosion::Unavailable {
				reason: error.to_string(),
			},
		}
	}

	/// Erosion objects of a chunk's level 0 squares, `None` when erosion cannot run.
	pub(super) fn visit(
		&mut self,
		chunk: (i32, i32),
		squares: &[ChunkSquare],
	) -> Option<ChunkErosion> {
		match self {
			Erosion::Active(active) => Some(active.visit(chunk, squares)),
			Erosion::Unavailable { .. } => None,
		}
	}

	/// What the pictures leave out because of erosion, for the sidecar's `unsupported` list.
	pub(super) fn unsupported(&self) -> Vec<String> {
		match self {
			Erosion::Active(_) => vec![NOT_DRAWN_BY_EROSION.to_owned()],
			Erosion::Unavailable { reason } => vec![format!(
				"erosion: no plants, bushes, trees, ground cover or new grass are drawn, only the map's own stand-ins ({reason})"
			)],
		}
	}

	/// The warning for the console when erosion cannot start.
	pub(super) fn warning(&self) -> Option<String> {
		match self {
			Erosion::Active(_) => None,
			Erosion::Unavailable { reason } => Some(format!("erosion is off: {reason}")),
		}
	}
}

impl ActiveErosion {
	fn new(tables: ErosionTables, setup: &ErosionSetup) -> ActiveErosion {
		let calendar = SeasonCalendar::new(&tables.spec.season_noise, DEFAULT_TEMPERATURE_SETTING);
		let date = calendar.season_on(setup.start.game_date());
		ActiveErosion {
			tables,
			plants: PlantPictures::new(setup.switches),
			clock: setup.clock,
			date,
		}
	}

	fn visit(&mut self, chunk: (i32, i32), squares: &[ChunkSquare]) -> ChunkErosion {
		let env = ErosionEnv {
			tables: &self.tables,
			clock: self.clock,
			date: self.date,
		};
		visit_chunk(&env, &mut self.plants, chunk.0, chunk.1, squares)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_missing_draw_table_switches_erosion_off_and_says_so() {
		let setup = ErosionSetup {
			draw_table: PathBuf::from("/nonexistent/draw-table.bin"),
			start: StartDate::default(),
			clock: 0,
			switches: ErosionSwitches::FAITHFUL,
		};
		let mut erosion = Erosion::start(&setup);
		assert!(erosion.visit((0, 0), &[]).is_none());
		let warning = erosion.warning().expect("a warning");
		assert!(warning.contains("draw-table.bin") && warning.contains("erosion_prepare"));
		let unsupported = erosion.unsupported();
		assert_eq!(unsupported.len(), 1);
		assert!(unsupported[0].starts_with("erosion: no plants"));
	}

	#[test]
	fn the_default_start_is_game_date_july_eighth() {
		let date = StartDate::default().game_date();
		assert_eq!((date.year, date.month, date.day), (1993, 6, 8));
	}
}
