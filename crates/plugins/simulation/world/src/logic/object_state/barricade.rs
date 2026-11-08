//! A barricade on a door or a window: planks, a metal sheet or metal bars, and the health they give (spec
//! `spec/sim/doors-windows.md` B1 to B4).
//!
//! The rules here are the ones the spec states exactly: how many planks fit, what mixing kinds does, how the health is worked out
//! from the pieces, what blocks sight, how much light gets through, and what removing a plank does. What a hit takes away is the
//! combat step's business and is not here.

/// B1: planks that fit on one barricade; a fifth is ignored.
pub const MAX_PLANKS: usize = 4;
/// B1: a barricade of planks holds at most this much health (more can be kept: a skilled builder's single plank reads above it).
const PLANK_MAX_HEALTH: i32 = 1000;
/// B2: the sheet's most health.
const METAL_SHEET_MAX_HEALTH: i32 = 5000;
/// B2: the bars' most health.
const METAL_BARS_MAX_HEALTH: i32 = 3000;
/// B2: a barricade with nothing on it.
const EMPTY_MAX_HEALTH: i32 = 5000;
/// B1: a plank of condition `c` adds `c * 100` health before the builder's multiplier.
const HEALTH_PER_PLANK_CONDITION: i32 = 100;
/// B2: a sheet or a set of bars adds this health before the multiplier.
const METAL_BASE_HEALTH: i32 = 5000;
/// B1: each plank takes this share of the light away.
const LIGHT_LOST_PER_PLANK: f32 = 0.15;
/// B1: this many planks, or a metal sheet, stop sight.
const PLANKS_THAT_BLOCK_SIGHT: u8 = 3;
/// B2: the Metal Welding level from which the sheet's strength follows it instead of Carpentry.
const WELDING_LEVEL_THAT_COUNTS: u8 = 2;
/// The skill multiplier by level 0 to 10 (spec `skills-traits.md` K1, quoted in doors-windows B1).
const STRENGTH_BY_LEVEL: [f32; 11] = [1.0, 1.0, 1.1, 1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.4, 1.5];

/// The multiplier of a builder's skill level (levels past 10 count as 10).
fn strength(level: u8) -> f32 {
	STRENGTH_BY_LEVEL[usize::from(level).min(STRENGTH_BY_LEVEL.len() - 1)]
}

/// B1: the health one plank adds: its condition times 100 times the Carpentry multiplier, the fraction dropped.
pub fn plank_health(
	condition: i32,
	carpentry: u8,
) -> i32 {
	((condition * HEALTH_PER_PLANK_CONDITION) as f32 * strength(carpentry)) as i32
}

/// B2: the health a metal sheet or a set of bars adds. The skill that counts is Metal Welding from level 2, else Carpentry.
pub fn metal_health(
	carpentry: u8,
	welding: u8,
) -> i32 {
	let level = if welding >= WELDING_LEVEL_THAT_COUNTS {
		welding
	} else {
		carpentry
	};
	(METAL_BASE_HEALTH as f32 * strength(level)) as i32
}

/// What is nailed or welded across a door or window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Barricade {
	plank_health: [i32; MAX_PLANKS],
	plank_count: u8,
	metal_sheet: bool,
	metal_bars: bool,
	health: i32,
}

impl Barricade {
	/// A barricade with nothing on it. It exists, and blocks walking, until its last plank is taken off.
	pub fn empty() -> Barricade {
		Barricade::default()
	}

	/// Adds a plank of the given health. False (and no change) when it is refused: after a sheet or bars, or with four planks on.
	pub fn add_plank(
		&mut self,
		health: i32,
	) -> bool {
		if !self.can_add_plank() {
			return false;
		}
		self.plank_health[usize::from(self.plank_count)] = health;
		self.plank_count += 1;
		self.health = self.average_plank_health();
		true
	}

	/// B3: a sheet is refused after planks and after another sheet; bars before it are accepted.
	pub fn add_metal_sheet(
		&mut self,
		health: i32,
	) -> bool {
		if self.plank_count > 0 || self.metal_sheet {
			return false;
		}
		self.metal_sheet = true;
		self.health = health;
		true
	}

	/// B3: bars are refused after planks, a sheet or other bars.
	pub fn add_metal_bars(
		&mut self,
		health: i32,
	) -> bool {
		if self.plank_count > 0 || self.metal_sheet || self.metal_bars {
			return false;
		}
		self.metal_bars = true;
		self.health = health;
		true
	}

	/// B4: takes the last plank off; the health becomes the average of the rest. False when there is no plank.
	pub fn remove_plank(&mut self) -> bool {
		if self.plank_count == 0 {
			return false;
		}
		self.plank_count -= 1;
		self.plank_health[usize::from(self.plank_count)] = 0;
		self.health = self.average_plank_health();
		true
	}

	/// F4: a thump takes `amount` from the last plank, which comes off when none is left, so the barricade's health falls by a quarter
	/// of it with four planks; or from the metal sheet, which is gone when its health is. Bars take no damage (not measured).
	pub fn hurt(
		&mut self,
		amount: i32,
	) {
		// pzr:dev D042 a plank comes off and a sheet is gone when its health is: what a barricade does at zero was not measured; bars take no damage
		if self.plank_count > 0 {
			let last = usize::from(self.plank_count) - 1;
			self.plank_health[last] -= amount;
			if self.plank_health[last] <= 0 {
				self.remove_plank();
			} else {
				self.health = self.average_plank_health();
			}
		} else if self.metal_sheet {
			self.health -= amount;
			if self.health <= 0 {
				self.metal_sheet = false;
				self.health = 0;
			}
		}
	}

	fn average_plank_health(&self) -> i32 {
		if self.plank_count == 0 {
			return 0;
		}
		self.plank_health.iter().sum::<i32>() / i32::from(self.plank_count)
	}

	/// B1: a plank is accepted until four are on, and not after a sheet or bars.
	pub fn can_add_plank(&self) -> bool {
		!self.metal_sheet && !self.metal_bars && usize::from(self.plank_count) < MAX_PLANKS
	}

	pub fn planks(&self) -> u8 {
		self.plank_count
	}

	pub fn has_metal_sheet(&self) -> bool {
		self.metal_sheet
	}

	pub fn has_metal_bars(&self) -> bool {
		self.metal_bars
	}

	/// Whether anything is on it (B4: a barricade with its last plank gone is removed from the door or window).
	pub fn is_empty(&self) -> bool {
		self.plank_count == 0 && !self.metal_sheet && !self.metal_bars
	}

	pub fn health(&self) -> i32 {
		self.health
	}

	/// B1, B2: the most health of what is on it.
	pub fn max_health(&self) -> i32 {
		if self.plank_count > 0 {
			PLANK_MAX_HEALTH
		} else if self.metal_sheet {
			METAL_SHEET_MAX_HEALTH
		} else if self.metal_bars {
			METAL_BARS_MAX_HEALTH
		} else {
			EMPTY_MAX_HEALTH
		}
	}

	/// B1, B2: whether sight is stopped: by 3 or 4 planks and by a metal sheet; bars and 1 or 2 planks let it through.
	pub fn blocks_sight(&self) -> bool {
		self.metal_sheet || self.plank_count >= PLANKS_THAT_BLOCK_SIGHT
	}

	/// B1, B2: the share of light let through: 1 less 0.15 for each plank, none for a sheet, all for bars.
	pub fn light_passed(&self) -> f32 {
		if self.metal_sheet {
			return 0.0;
		}
		1.0 - LIGHT_LOST_PER_PLANK * f32::from(self.plank_count)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn planked(
		conditions: &[i32],
		carpentry: u8,
	) -> Barricade {
		let mut barricade = Barricade::empty();
		for &condition in conditions {
			barricade.add_plank(plank_health(condition, carpentry));
		}
		barricade
	}

	// spec: doors-windows B1: conditions 1, 5, 10, 10 give 100, 300, 533, 650 after each plank.
	#[test]
	fn the_health_is_the_whole_number_average_of_the_planks() {
		let mut barricade = Barricade::empty();
		let mut seen = Vec::new();
		for condition in [1, 5, 10, 10] {
			barricade.add_plank(plank_health(condition, 0));
			seen.push(barricade.health());
		}
		assert_eq!(seen, [100, 300, 533, 650]);
	}

	// spec: zombie-behaviour F4: four planks of 1000 lose a quarter of each thump's strength: 1000 to 995 in six thumps of 3.
	#[test]
	fn a_thump_takes_the_strength_from_the_last_plank() {
		let mut barricade = planked(&[10; 4], 0);
		for _ in 0..6 {
			barricade.hurt(3);
		}
		assert_eq!(barricade.health(), 995);
		let mut sheet = Barricade::empty();
		sheet.add_metal_sheet(5000);
		sheet.hurt(4);
		assert_eq!(sheet.health(), 4996);
	}

	// spec: B1: a fifth plank is ignored; a level 10 single plank reads 1500 of 1000.
	#[test]
	fn four_planks_fit_and_the_most_health_stays_1000() {
		let mut barricade = planked(&[10; 4], 0);
		assert!(!barricade.can_add_plank());
		assert!(!barricade.add_plank(1000));
		assert_eq!(barricade.planks(), 4);
		let skilled = planked(&[10], 10);
		assert_eq!((skilled.health(), skilled.max_health()), (1500, 1000));
	}

	// spec: B1: light is 0.85, 0.7, 0.55, 0.4 for 1 to 4 planks and sight stops from 3.
	#[test]
	fn light_and_sight_follow_the_number_of_planks() {
		let lights: Vec<f32> = (1..=4).map(|n| planked(&vec![10; n], 0).light_passed()).collect();
		for (light, want) in lights.iter().zip([0.85, 0.7, 0.55, 0.4]) {
			assert!((light - want).abs() < 1e-6, "{light} against {want}");
		}
		let blocks: Vec<bool> = (0..=4).map(|n| planked(&vec![10; n], 0).blocks_sight()).collect();
		assert_eq!(blocks, [false, false, false, true, true]);
	}

	// spec: B2, B3: a sheet or bars give 5000 times the multiplier; a sheet blocks sight and light, bars neither.
	#[test]
	fn metal_health_follows_welding_from_level_two_else_carpentry() {
		assert_eq!(metal_health(0, 0), 5000);
		assert_eq!(metal_health(10, 0), 7500);
		assert_eq!(metal_health(10, 1), 7500);
		assert_eq!(metal_health(0, 2), 5500);
		let mut sheet = Barricade::empty();
		assert!(sheet.add_metal_sheet(metal_health(0, 0)));
		assert_eq!((sheet.blocks_sight(), sheet.light_passed()), (true, 0.0));
		assert_eq!(sheet.max_health(), 5000);
		let mut bars = Barricade::empty();
		assert!(bars.add_metal_bars(metal_health(0, 0)));
		assert_eq!((bars.blocks_sight(), bars.light_passed()), (false, 1.0));
		assert_eq!(bars.max_health(), 3000);
	}

	// spec: B3: planks shut out both metals; a sheet shuts out planks and bars; bars shut out planks and a second set but accept a sheet.
	#[test]
	fn mixing_kinds_follows_the_order_they_came() {
		let mut planks = planked(&[10], 0);
		assert!(!planks.add_metal_sheet(5000) && !planks.add_metal_bars(5000));
		let mut sheet = Barricade::empty();
		sheet.add_metal_sheet(5000);
		assert!(!sheet.add_plank(1000) && !sheet.add_metal_bars(5000) && !sheet.add_metal_sheet(1));
		let mut bars = Barricade::empty();
		bars.add_metal_bars(5000);
		assert!(!bars.add_plank(1000) && !bars.add_metal_bars(1));
		assert!(bars.add_metal_sheet(5000));
		assert!(bars.has_metal_sheet() && bars.has_metal_bars());
	}

	// spec: B4: removing a plank leaves the average of the rest; the last one leaves an empty barricade.
	#[test]
	fn removing_planks_leaves_the_average_of_the_rest() {
		let mut barricade = planked(&[10, 1, 10], 0);
		assert_eq!(barricade.health(), 700);
		assert!(barricade.remove_plank());
		assert_eq!((barricade.planks(), barricade.health()), (2, 550));
		assert!(barricade.remove_plank());
		assert_eq!((barricade.planks(), barricade.health()), (1, 1000));
		assert!(barricade.remove_plank());
		assert!(barricade.is_empty());
		assert_eq!(barricade.health(), 0);
		assert!(!barricade.remove_plank());
	}
}
