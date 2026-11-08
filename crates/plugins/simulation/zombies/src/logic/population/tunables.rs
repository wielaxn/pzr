//! Every number the population uses, in one place, with its unit and where it comes from.
//!
//! The values are measured in the oracle (labels in `.local/golden/zombies/`, rules P1 to P22 of `spec/sim/zombie-population.md`),
//! not read from a data file, so they are engine constants and candidates for the engine's tuning settings. Where the oracle
//! measured an outcome and not the rule behind it, the field says so and the value is the best fit; the parity harness always
//! runs the defaults.

/// How the population multiplier changes the outdoor count (P5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopulationCurve {
	/// The factor for every setting from just above 0 up to `knee`: 0.3 and 0.65 gave the same count (0.60, 0.54, 0.55 against 0.555).
	pub floor: f64,
	/// The setting above which the factor rises (the stock 0.65).
	pub knee: f64,
	/// Above the knee the factor is `floor x (setting / knee) ^ exponent`; 3.1 at 1.3 fixes it. Two points only: **a fit, not a rule**
	/// (QUESTIONS `sim.pop.totals.001`).
	pub exponent: f64,
}

/// The measured outcome of redistribution and refill (P16, P17), as parameters. The rule behind them is open
/// (`sim.pop.redistribute.001`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RedistributionTunables {
	/// Share of an away area's outdoor zombies that stay on their square when the area is rearranged (12 of 65 and 12 of 53).
	pub keep_share: f64,
	/// Share of the moved zombies that go to a uniformly drawn chunk of the area; the others go to a chunk of non-zero intensity.
	/// Fits 21 of 50 outdoor zombies in zero-intensity chunks after the rearrangement (3 of 64 before).
	pub uniform_share: f64,
	/// An area is refilled from its border only when it holds less than this share of what its first load would give (an emptied
	/// area has 0; an untouched one is near 1 and gained nothing, P17).
	pub refill_below_share: f64,
	/// Share of the missing zombies that come back with redistribution on (24 and 5 of about 66: the mean, 0.22).
	pub refill_share: f64,
	/// Share of the refilled zombies that stand in the north row of the loaded area (11 of 24 and 14 of 36); the rest are spread
	/// over the area's chunks whatever their intensity.
	pub border_row_share: f64,
}

/// Respawn (P18).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RespawnTunables {
	/// The share of the missing zombies that one completed interval returns at multiplier 1. Intervals completed are
	/// `floor((hours away - unseen hours) / RespawnHours)`; the share is linear in intervals and multiplier. Fit to 36 (12 h), 10 (12 h at
	/// 0.3), 8 (24 h) of 65 to 79 missing; **the schedule is open** (`sim.pop.respawn.rate.001`: the 24 h row is 2 sigma under the fit).
	pub step_share: f64,
}

/// Zombies in rooms (P6, P14b); they do not depend on the intensity of the chunk.
#[derive(Debug, Clone, PartialEq)]
pub struct IndoorTunables {
	/// Chance that a building gets a group of zombies when its first chunk is made (the town: 2.3 of 28 buildings, 0.08).
	pub first_load_chance: f64,
	/// Chance that a building gets a new group when its chunk is made again (+1, +1, +6, +4 on four reloads of the town, 0.045 per
	/// building and about 2.9 zombies). The east area gained none. **The cause is open** (`sim.pop.indoor.001`).
	pub reload_chance: f64,
	/// The sizes of a group and how many groups of each size were seen (107 groups).
	pub group_size_weights: [(u32, u32); 8],
	/// Share of groups that stand on another level than the ground (2 of 107).
	pub upper_level_share: f64,
	/// Share of room zombies that are female (84 of 181).
	pub female_share: f64,
}

/// What the events of the server console and a called horde do (P10, P22).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventTunables {
	/// A gunshot or an alarm brings this many zombies at least ... (3, 9 and 10 in all after the two commands of three runs)
	pub arrivals_low: u32,
	/// ... and at most. The cause that pulls them is open (`sim.pop.border.001`); the measured result is modelled.
	pub arrivals_high: u32,
	/// Game hours until the arrivals stand in the loaded area: none after 0.025 h, all within 0.1 h (22 s at 90 minutes a day).
	pub arrival_delay_hours: (f64, f64),
	/// A horde stands at the border after 11 to 22 seconds (0.05 to 0.09 game hours at 90 minutes a day).
	pub horde_delay_hours: (f64, f64),
	/// Squares inside the border where horde zombies stand (x = 10750.8 to 10751.0 for a border at 10750).
	pub horde_inset: f64,
	/// Squares of spread along the border row of the call (within 1.8).
	pub horde_spread: f64,
}

/// All the numbers of the population.
#[derive(Debug, Clone, PartialEq)]
pub struct PopulationTunables {
	/// P2: the chance that a chunk of stored intensity 1, 2 or 3 holds a zombie at the stock options (0.67, 0.47, 0.44 over 1,134
	/// chunks). Higher values use the last. Values 4 to 10 were not met in the oracle's places.
	pub chance_by_intensity: [f64; 3],
	/// P4: the chance of a zombie in any chunk with `Distribution` 2 (0.17 and 0.18 per chunk in the town).
	pub uniform_chance: f64,
	/// P5.
	pub curve: PopulationCurve,
	/// P2: relative spread of a cell's population beyond independent chunks. The town's six fresh worlds had sd 11 on 66 against 8 for
	/// independent chunks (0.1), but the eight world-day runs of P19 were within 4 percent of each other where independent chunks give 8,
	/// so the middle, 0.05. The cause is not measured.
	pub cell_spread: f64,
	/// P7: share of outdoor zombies that are female.
	pub female_share: f64,
	/// P7, P12: the chance that an outdoor zombie tries to sit against a wall. A wall within the search distance exists for 37 percent of
	/// the open squares of chunks with intensity (probe ground check over 10 stock places), and 10.3 percent of the zombies sit, so the
	/// roll is 0.28.
	/// Nearly all of the oracle's sitters (57 of 59) stand beside a wall edge of the world, against 6.6 percent of the others.
	pub sit_roll_chance: f64,
	/// P12: squares in each direction that a sitting zombie looks for a wall (the moved ones stood 1 to 3 squares from their old place).
	pub sit_search_squares: i32,
	/// B3: starting health for toughness 1, 2 and 3: the base and the width of the uniform part.
	pub health_by_toughness: [(f64, f64); 3],
	/// B3: the range of the random option (0.58 to 3.8 seen).
	pub random_health_range: (f64, f64),
	/// P14b, P17, P22 and P10.
	pub indoor: IndoorTunables,
	/// P16, P17.
	pub redistribution: RedistributionTunables,
	/// P18.
	pub respawn: RespawnTunables,
	/// P10, P22.
	pub events: EventTunables,
}

impl Default for PopulationTunables {
	fn default() -> Self {
		PopulationTunables {
			chance_by_intensity: [0.67, 0.47, 0.44],
			uniform_chance: 0.175,
			curve: PopulationCurve {
				floor: 1.0,
				knee: 0.65,
				exponent: 1.63,
			},
			cell_spread: 0.05,
			female_share: 0.52,
			sit_roll_chance: 0.28,
			sit_search_squares: 3,
			health_by_toughness: [(3.5, 0.3), (1.5, 0.3), (0.5, 0.3)],
			random_health_range: (0.58, 3.8),
			indoor: IndoorTunables {
				first_load_chance: 0.08,
				reload_chance: 0.045,
				group_size_weights: [
					(1, 33),
					(2, 33),
					(3, 9),
					(4, 12),
					(5, 11),
					(6, 4),
					(7, 2),
					(8, 3),
				],
				upper_level_share: 0.02,
				female_share: 0.46,
			},
			redistribution: RedistributionTunables {
				keep_share: 0.2,
				uniform_share: 0.67,
				refill_below_share: 0.5,
				refill_share: 0.22,
				border_row_share: 0.42,
			},
			respawn: RespawnTunables {
				step_share: 0.18,
			},
			events: EventTunables {
				arrivals_low: 1,
				arrivals_high: 6,
				arrival_delay_hours: (0.03, 0.09),
				horde_delay_hours: (0.05, 0.09),
				horde_inset: 1.1,
				horde_spread: 1.8,
			},
		}
	}
}
