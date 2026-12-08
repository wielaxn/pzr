//! Every number the fight rules use, in one place, with its unit and where it comes from.
//!
//! The vanilla values are `Default`. The few values with no measurement are placeholders the spec names no number for; each carries a
//! deviation tag (row D040 of `docs/parity/deviations.md`) and is the first thing to replace when the oracle measures it. The stagger
//! length is the one fight number that stays a placeholder: F3 measured five lengths and no rule.

use crate::logic::stats::SpeedKind;

/// The lunge: the quick step a zombie takes toward its target until it touches it (spec `sim/zombie-behaviour.md` F1, `sim/client-rates.md` Z2).
#[derive(Debug, Clone, PartialEq)]
pub struct LungeTunables {
	/// How near the target a fast shambler or shambler starts a lunge, in squares (F1: 3.26 to 3.49, median 3.43, from a far start).
	pub start_distance: f64,
	/// The same for a sprinter (F1: 3.0 to 3.4; the middle).
	pub sprinter_start_distance: f64,
	/// How near a fast shambler or shambler gets before the lunge ends and the first attack starts, centre to centre (ZC-RUN-1: the attack
	/// starts at 0.683, 8 of 8 trials; F1 saw 0.68 as the stop of the lunge).
	pub contact_distance: f64,
	/// The same for a sprinter (ZC-RUN-1: 0.631, 8 of 8 trials; F1: 0.62).
	pub sprinter_contact_distance: f64,
	/// The same for a crawler (ZC-RUN-1: 1.001, 8 of 8 trials; the source reading of 1.3 was wrong).
	pub crawler_contact_distance: f64,
	/// Squares per second of a sprinter (Z2: 3.985).
	pub sprinter_speed: f64,
	/// Squares per second of a fast shambler (Z2: 1.523).
	pub fast_shambler_speed: f64,
	/// Squares per second of a shambler (Z2: 1.525); a crawler's lunge has no measurement and reads this.
	pub shambler_speed: f64,
}

impl Default for LungeTunables {
	fn default() -> Self {
		LungeTunables {
			start_distance: 3.43,
			sprinter_start_distance: 3.2,
			contact_distance: 0.683,
			sprinter_contact_distance: 0.631,
			crawler_contact_distance: 1.001,
			sprinter_speed: 3.985,
			fast_shambler_speed: 1.523,
			shambler_speed: 1.525,
		}
	}
}

impl LungeTunables {
	/// How near the target a zombie of this kind starts to lunge.
	pub fn start_distance(
		&self,
		kind: SpeedKind,
	) -> f64 {
		match kind {
			SpeedKind::Sprinter => self.sprinter_start_distance,
			_ => self.start_distance,
		}
	}

	/// How near the target a zombie of this kind gets: the lunge stops there and the attack starts there.
	pub fn contact_distance(
		&self,
		kind: SpeedKind,
	) -> f64 {
		match kind {
			SpeedKind::Sprinter => self.sprinter_contact_distance,
			SpeedKind::Crawler => self.crawler_contact_distance,
			SpeedKind::FastShambler | SpeedKind::Shambler => self.contact_distance,
		}
	}

	/// Squares per second of the lunge of this kind.
	pub fn speed(
		&self,
		kind: SpeedKind,
	) -> f64 {
		match kind {
			SpeedKind::Sprinter => self.sprinter_speed,
			SpeedKind::FastShambler => self.fast_shambler_speed,
			SpeedKind::Shambler | SpeedKind::Crawler => self.shambler_speed,
		}
	}
}

/// The stagger a hit gives (client-rates Z2, Z3).
#[derive(Debug, Clone, PartialEq)]
pub struct StaggerTunables {
	/// Seconds of one stagger-back state (Z3: 0.68 for every kind).
	// pzr:dev D040 a stagger lasts 0.68 s whatever the weapon and the attacker; F3 measured 0.683, 0.717, 0.850, 0.883 and 1.017 s with no rule that fits them
	pub duration_s: f64,
	/// Squares per second backward, for a sprinter (Z2: 1.666), a fast shambler (1.663) and a shambler (1.677).
	pub sprinter_speed: f64,
	pub fast_shambler_speed: f64,
	pub shambler_speed: f64,
}

impl Default for StaggerTunables {
	fn default() -> Self {
		StaggerTunables {
			duration_s: 0.68,
			sprinter_speed: 1.666,
			fast_shambler_speed: 1.663,
			shambler_speed: 1.677,
		}
	}
}

impl StaggerTunables {
	/// Squares per second backward for this kind.
	pub fn speed(
		&self,
		kind: SpeedKind,
	) -> f64 {
		match kind {
			SpeedKind::Sprinter => self.sprinter_speed,
			SpeedKind::FastShambler => self.fast_shambler_speed,
			SpeedKind::Shambler | SpeedKind::Crawler => self.shambler_speed,
		}
	}
}

/// A knocked-down zombie (spec `sim/zombie-behaviour.md` F2).
#[derive(Debug, Clone, PartialEq)]
pub struct KnockdownTunables {
	/// Seconds of the fall (F2: 1.17 in 54 of 71).
	pub fall_s: f64,
	/// Seconds of getting up (F2: 2.40 in 55 of 71).
	pub get_up_s: f64,
	/// The seconds on the ground and how many of the 71 measured knock-downs lay about that long (F2: counts per 0.25 s bin from 0.75 s,
	/// 2, 9, 4, 5, 3, 8, 17, 9, 9, 5, each at the 0.267 s grid point its bin holds, the bin of 1.25 to 1.5 s at its middle).
	pub lying_s: [(f64, u32); LYING_CHOICES],
}

/// Updates of the stock's count from the collision moment of a knock-down by a shove to the first update the zombie is on the floor: looking at the player,
/// with its back turned and across (weapon-melee "What the zombie does": 65, 75 and 85).
// fitted: the first update the stock's zombie was on the floor in 274, 154 and 116 critical shoves of run wpn4_shove-20261122T093305Z-40f267 (64 to 65, 72 to 76 and 78 to 85
// by facing; the middle of each is taken); no hold-out
pub const SHOVE_FALL_UPDATES: ShoveFallUpdates = ShoveFallUpdates {
	toward: 65,
	away: 75,
	across: 85,
};

/// The updates to the floor of a shove's knock-down, by how the zombie looked at the attacker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShoveFallUpdates {
	pub toward: u32,
	pub away: u32,
	pub across: u32,
}

/// How many different lying times the measured spread is held as.
pub const LYING_CHOICES: usize = 10;

impl Default for KnockdownTunables {
	fn default() -> Self {
		KnockdownTunables {
			fall_s: 1.17,
			get_up_s: 2.40,
			lying_s: [
				(0.967, 2),
				(1.233, 9),
				(1.375, 4),
				(1.5, 5),
				(1.767, 3),
				(2.033, 8),
				(2.3, 17),
				(2.567, 9),
				(2.833, 9),
				(3.1, 5),
			],
		}
	}
}

impl KnockdownTunables {
	/// The lying time for a draw in `[0, 1)`: the measured times, each as often as it was seen.
	pub fn lying_for(
		&self,
		draw: f64,
	) -> f64 {
		let total: u32 = self.lying_s.iter().map(|(_, seen)| seen).sum();
		let mut pick = (draw * f64::from(total)) as u32;
		for (seconds, seen) in self.lying_s {
			if pick < seen {
				return seconds;
			}
			pick -= seen;
		}
		self.lying_s[LYING_CHOICES - 1].0
	}
}

/// What a zombie's health starts as (zombie-behaviour B3).
#[derive(Debug, Clone, PartialEq)]
pub struct ToughnessTunables {
	/// The health of options 1 (tough), 2 (normal) and 3 (fragile), before the uniform part.
	pub base_by_option: [f32; 3],
	/// The width of the uniform part added to those (B3: up to 0.3).
	pub spread: f32,
	/// The range of the random option (B3: 0.58 to 3.8, spread over the whole range).
	pub random_range: (f32, f32),
}

impl Default for ToughnessTunables {
	fn default() -> Self {
		ToughnessTunables {
			base_by_option: [3.5, 1.5, 0.5],
			spread: 0.3,
			random_range: (0.58, 3.8),
		}
	}
}

/// What a thump does to a door, a window, a barricade or a wall piece (spec `sim/zombie-behaviour.md` F4). The health of the objects is the world's.
#[derive(Debug, Clone, PartialEq)]
pub struct ThumpTunables {
	/// A door or gate takes nothing from fewer thumpers than this (F4: one thumper does nothing, two or three do the strength).
	pub door_thumpers_needed: u32,
	/// The Strength option is Superhuman (option 1), read at the time of the thump (F4).
	pub superhuman_option: bool,
	/// Under that option a door takes this much more for each thumper (F4: strength + 2 per thumper).
	pub superhuman_per_thumper: i32,
	/// A wall piece loses this many eighths of a point per thumper per thump whatever the strength (F4: one eighth).
	pub wall_eighths_per_thumper: i32,
	/// The noise one thump makes: radius and volume (F5: 20 and 20).
	pub noise: (u32, u32),
}

impl Default for ThumpTunables {
	fn default() -> Self {
		ThumpTunables {
			door_thumpers_needed: 2,
			superhuman_option: false,
			superhuman_per_thumper: 2,
			wall_eighths_per_thumper: 1,
			noise: (20, 20),
		}
	}
}

/// The shuffle a zombie makes toward the body it has begun to eat (spec F8: at most 0.25 squares in the first 0.75 s of eating, then still).
#[derive(Debug, Clone, PartialEq)]
pub struct EatTunables {
	/// Seconds from the start of eating in which the zombie shuffles (F8: 0.75).
	pub shuffle_s: f64,
	/// Squares per second of the shuffle (F8: 0.33; 0.0055 squares in each of 45 updates).
	pub shuffle_speed: f64,
	/// The shuffle stops no nearer the body than this (F8: the zombies ended 0.21 and 0.33 from the body's centre; "about 0.2").
	pub nearest: f64,
}

impl Default for EatTunables {
	fn default() -> Self {
		EatTunables {
			shuffle_s: 0.75,
			shuffle_speed: 0.33,
			nearest: 0.2,
		}
	}
}

/// When and whether an attack's bite lands (spec `sim/zombie-catalogue.md` ZC3, ZC4, "Oracle runs": ZC-RUN-1).
#[derive(Debug, Clone, PartialEq)]
pub struct BiteTunables {
	/// Seconds from the start of an attack to the update the bite lands: 33 updates at the 60 a second of the measurement (121 of 144 wounds).
	pub delay_s: f64,
	/// How near the target a bite must still find it (measured, player-danger DG1 (e), P2.5: 1.0 square; 40 trials per distance).
	pub reach: f64,
	/// The same for a crawler (measured, P2.5: 1.3).
	pub crawler_reach: f64,
	/// A zombie within this many degrees of the front of the victim is in front (the bins of the ZC-RUN-1 report: 45 either way).
	pub front_half_angle_degrees: f64,
	/// A zombie farther than this many degrees from the victim's front is behind it (the bins of the report: 135).
	pub behind_from_degrees: f64,
	/// The bite from a side still lands when a roll of 0 to 99 is at most this (ZC4, source only: 75).
	// pzr:dev D1531 a bite from the side of a shoving player lands on a roll of 0 to 99 of at most 75, the source's three in four; 11 of 27 measured (0.25 to 0.59), unresolved
	pub side_lands_roll_at_most: u64,
}

impl Default for BiteTunables {
	fn default() -> Self {
		BiteTunables {
			delay_s: 33.0 / MEASURED_UPDATES_PER_SECOND,
			reach: 1.0,
			crawler_reach: 1.3,
			front_half_angle_degrees: 45.0,
			behind_from_degrees: 135.0,
			side_lands_roll_at_most: 75,
		}
	}
}

/// The updates a second of the stock runs the attack numbers were measured at (step multiplier 0.5).
pub const MEASURED_UPDATES_PER_SECOND: f64 = 60.0;

/// What a sprinter's attack does to the one it attacks (ZC5, "Oracle runs": 8 of 8 sprinter trials; shamblers and crawlers never change it).
/// Every number is per measured update (60 a second); the systems scale them to the update they run at.
#[derive(Debug, Clone, PartialEq)]
pub struct SlowTunables {
	/// The slow factor at the first update of the attack.
	pub first_factor: f64,
	/// What the factor rises by each update after that.
	pub factor_rise: f64,
	/// The factor stops rising here.
	pub factor_cap: f64,
	/// The slow timer at the first update.
	pub first_timer: f64,
	/// What the timer rises by each update after that.
	pub timer_rise: f64,
	/// The timer stops rising here.
	pub timer_cap: f64,
}

impl Default for SlowTunables {
	fn default() -> Self {
		SlowTunables {
			first_factor: 0.03,
			factor_rise: 0.022,
			factor_cap: 0.5,
			first_timer: 30.8,
			timer_rise: 0.78,
			timer_cap: 60.0,
		}
	}
}

/// How zombies behave in contact with their target and with each other (spec `sim/zombie-crowd.md` CR1, CR5, CR7). Every number is read
/// off the stock's runs of the crowd; `fitted:` marks the ones that are a fit and not a measured value.
#[derive(Debug, Clone, PartialEq)]
pub struct CrowdTunables {
	/// Seconds over which a lunge builds up to its full speed, from the update the state begins (fitted: a linear build-up of 0.30 s (18 updates) puts a
	/// shambler 0.18, 0.48 and 0.64 squares along after 16, 28 and 34 updates against the stock's 0.181, 0.483 and 0.636; the first attack of a ring at 2.5
	/// squares then begins at 82 to 83 updates, as in the 12 stock trials).
	pub lunge_ramp_s: f64,
	/// Seconds after a lunge begins before it moves the zombie (fitted: one update; with the build-up the first attack of a ring at 2.5 squares then begins at 83 updates, as in
	/// the stock's trials).
	pub lunge_start_delay_s: f64,
	/// Seconds an attack lasts when the zombie steps back after it (CR5: 76 updates), against `attack_cycle_s` (79 updates) when it attacks again.
	pub cut_attack_s: f64,
	/// Seconds between the end of an attack that is followed by another and the start of that one (CR5: gap 82 updates between attack starts against an attack of 79).
	pub turn_after_attack_s: f64,
	/// Seconds between the end of a step back and the start of the lunge that follows it (fitted: the stock reports idle and walk toward for one update each, and
	/// the lunge from a standstill is two updates slower than the first lunge of a ring, which came from a walk; the gap between attack starts is then 163 updates as in the stock).
	pub turn_after_step_back_s: f64,
	/// Squares an attack that begins at the end of a lunge moves the zombie toward its target (CR1: 0.19 in every one of 49 lone attacks: 0.685 to 0.495;
	/// a sprinter's attack at 0.631 ends at 0.44; an attack that repeats in contact does not move).
	pub close_in_squares: f64,
	/// Seconds that move takes (the stock's zombie was in place 8 updates after the attack began: 0.143 squares after 6 updates).
	pub close_in_s: f64,
	/// The chance that a zombie steps back after an attack when it is the only one attacking (fitted to the stock's mean gap of 2.03 s for one zombie: half the
	/// gaps 82 updates and half 163).
	pub step_back_alone: f64,
	/// The chance falls as the number of zombies attacking or lunging at the same target to the power of minus this (fitted to the mean gap of 1.51 s of eight:
	/// the chance is 0.10 for eight; the gaps of 2, 3 and 5 are not used in the fit).
	pub step_back_exponent: f64,
	/// Squares per second of the step back after an attack (the stock's zombie moved 1.009 squares in the 41 updates: 0.494 to 1.503).
	pub step_back_speed: f64,
	/// The most zombies that eat one body at once (CR7: 3 of 3, 3 of 4, 3 of 6, 3 of 8).
	pub eaters_at_most: u32,
}

impl Default for CrowdTunables {
	fn default() -> Self {
		CrowdTunables {
			lunge_ramp_s: 0.30,
			lunge_start_delay_s: 1.0 / MEASURED_UPDATES_PER_SECOND,
			cut_attack_s: 1.27,
			turn_after_attack_s: 3.0 / MEASURED_UPDATES_PER_SECOND,
			turn_after_step_back_s: 4.0 / MEASURED_UPDATES_PER_SECOND,
			close_in_squares: 0.19,
			close_in_s: 8.0 / MEASURED_UPDATES_PER_SECOND,
			step_back_alone: 0.49,
			step_back_exponent: 0.75,
			step_back_speed: 1.476,
			eaters_at_most: 3,
		}
	}
}

impl CrowdTunables {
	/// The chance of stepping back after an attack when `attackers` zombies (this one included) attack or lunge at the same target.
	pub fn step_back_chance(
		&self,
		attackers: u32,
	) -> f64 {
		self.step_back_alone / f64::from(attackers.max(1)).powf(self.step_back_exponent)
	}
}

/// All the fight numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct FightTunables {
	pub lunge: LungeTunables,
	/// Seconds of one attack cycle (Z3: 1.32).
	pub attack_cycle_s: f64,
	pub bite: BiteTunables,
	pub slow: SlowTunables,
	/// A weapon hit that leaves a standing zombie alive flags it to become a crawler one time in this many (ZC13, ZC-RUN-2a: 20 of 600, one in 30 is 0.033).
	pub crawler_flag_one_in: u64,
	pub eat: EatTunables,
	pub stagger: StaggerTunables,
	pub knockdown: KnockdownTunables,
	pub toughness: ToughnessTunables,
	pub thump: ThumpTunables,
	pub crowd: CrowdTunables,
}

impl Default for FightTunables {
	fn default() -> Self {
		FightTunables {
			lunge: LungeTunables::default(),
			attack_cycle_s: 1.32,
			bite: BiteTunables::default(),
			slow: SlowTunables::default(),
			crawler_flag_one_in: 30,
			eat: EatTunables::default(),
			stagger: StaggerTunables::default(),
			knockdown: KnockdownTunables::default(),
			toughness: ToughnessTunables::default(),
			thump: ThumpTunables::default(),
			crowd: CrowdTunables::default(),
		}
	}
}
