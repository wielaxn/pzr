//! The level of each of the 76 stock categories (spec LG4, LG5): which of their lines are written.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::role::Role;
use crate::stock_category::{STOCK_CATEGORY_COUNT, StockCategory};
use crate::stock_level::StockLevel;

/// Category levels, changeable while the process runs (the caller advances the generation after a change; `Logger` does).
#[derive(Debug)]
pub struct CompatLevels {
	levels: [AtomicU8; STOCK_CATEGORY_COUNT],
	role: Role,
}

impl CompatLevels {
	/// The levels at start for a process of this role. With `debug_mode` every category that is Off or Warning goes to General and
	/// DetailedInfo goes on (spec LG5).
	pub fn at_start(role: Role, debug_mode: bool) -> CompatLevels {
		let levels = CompatLevels {
			levels: std::array::from_fn(|i| {
				AtomicU8::new(StockCategory::from_index(i).default_level(role) as u8)
			}),
			role,
		};
		if debug_mode {
			levels.raise_for_debug_mode();
		}
		levels
	}

	/// The role the start-up levels were taken for.
	pub fn role(&self) -> Role {
		self.role
	}

	/// The level of a category.
	pub fn level(&self, category: StockCategory) -> StockLevel {
		StockLevel::from_index(self.levels[category.index()].load(Ordering::Relaxed))
	}

	/// Sets the level of a category.
	pub fn set(&self, category: StockCategory, level: StockLevel) {
		self.levels[category.index()].store(level as u8, Ordering::Relaxed);
	}

	/// Turns every category off, General included.
	pub fn turn_all_off(&self) {
		for category in StockCategory::all() {
			self.set(category, StockLevel::Off);
		}
	}

	/// True when the category writes a line of level `line`.
	pub fn writes(&self, category: StockCategory, line: StockLevel) -> bool {
		self.level(category).writes(line)
	}

	fn raise_for_debug_mode(&self) {
		for category in StockCategory::all() {
			if matches!(self.level(category), StockLevel::Off | StockLevel::Warning) {
				self.set(category, StockLevel::General);
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn named(name: &str) -> StockCategory {
		StockCategory::by_name(name).unwrap()
	}

	#[test]
	fn a_client_starts_with_six_categories_on() {
		let levels = CompatLevels::at_start(Role::Client, false);
		let on = StockCategory::all()
			.filter(|c| levels.level(*c) == StockLevel::General)
			.count();
		assert_eq!(on, 6);
		assert_eq!(levels.level(named("Zombie")), StockLevel::Off);
	}

	#[test]
	fn a_server_logs_warnings_of_the_rest() {
		let levels = CompatLevels::at_start(Role::Server, false);
		assert!(levels.writes(named("Zombie"), StockLevel::Warning));
		assert!(!levels.writes(named("Zombie"), StockLevel::General));
		assert_eq!(levels.level(named("DetailedInfo")), StockLevel::Off);
	}

	#[test]
	fn debug_mode_puts_all_76_at_general() {
		for role in [Role::Client, Role::Server] {
			let levels = CompatLevels::at_start(role, true);
			assert!(StockCategory::all().all(|c| levels.level(c) == StockLevel::General));
		}
	}

	#[test]
	fn turning_everything_off_includes_general() {
		let levels = CompatLevels::at_start(Role::Server, false);
		levels.turn_all_off();
		assert!(!levels.writes(named("General"), StockLevel::Error));
	}
}
