//! How far a shoved zombie slides, and which way (spec `sim/weapon-melee.md` "Measured on the stock: the shove ...", "What the zombie does").
//!
//! A shove moves the zombie by a profile that no constant speed makes: it hardly moves for the first ten updates, then slides, and goes on a while after the
//! stagger ended. The profile depends on whether the shove was a critical (the knock-down) and on how the zombie looked at the attacker. The distances below are the
//! stock's means at the offsets 10, 20, 40 and 80 updates after the collision moment, between which the profile is straight.
//!
//! A plain shove pushes the zombie away from the attacker. A knock-down slides along the zombie's own facing as its fall plays: backwards when it looked at the attacker
//! or across, forwards when its back was turned.

use pz_actors::combat::shove::LyingFacing;
use pz_core::Tick;

/// Updates a second of the stock's own count: the offsets of the profile are counted in these.
const UPDATES_PER_SECOND: u64 = 60;

/// The update, counted from the collision moment of the swing, in which the zombie takes the hit (D1571: its reaction lands one update after the swing's).
pub const HIT_REACHES_ZOMBIE_AFTER_UPDATES: u32 = 1;

/// The distance in tiles, along the slide's direction, at an offset in updates after the collision moment.
type Profile = [(u32, f64); 5];

// pzr:dev D1583 a shoved zombie slides by a table of the stock's means for six cases (critical or not, looking at the player, back turned, across), not by the hit force, the zombie's weight or the angle; a zombie at another angle gets the case of its nearest facing
// fitted: the means of 1080 shoves of the stock at one zombie 0.8 tiles ahead (run wpn4_shove-20261122T093305Z-40f267: 326 plain looking at the player, 86 plain back
// turned, 124 plain across, 274 critical looking, 154 critical back turned, 116 critical across), read at 10, 20, 40 and 80 updates after the collision moment; no hold-out.
const PLAIN_TOWARD: Profile = [(0, 0.0), (10, 0.015), (20, 0.147), (40, 0.576), (80, 0.838)];
const PLAIN_AWAY: Profile = [(0, 0.0), (10, 0.014), (20, 0.129), (40, 0.406), (80, 0.406)];
const PLAIN_ACROSS: Profile = [(0, 0.0), (10, 0.010), (20, 0.124), (40, 0.456), (80, 0.564)];
const KNOCKED_TOWARD: Profile = [(0, 0.0), (10, 0.015), (20, 0.106), (40, 0.450), (80, 1.434)];
const KNOCKED_AWAY: Profile = [(0, 0.0), (10, 0.074), (20, 0.344), (40, 0.733), (80, 0.773)];
const KNOCKED_ACROSS: Profile = [(0, 0.0), (10, 0.009), (20, 0.076), (40, 0.278), (80, 0.289)];

/// A zombie sliding from a shove: when it began, which profile it follows and the way it goes; `travelled` is how far it has gone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
	pub since: Tick,
	pub critical: bool,
	pub looked: LyingFacing,
	/// The unit vector the zombie slides along.
	pub direction: (f64, f64),
	pub travelled: f64,
}

impl Slide {
	/// The slide of a shove that was `critical` or not at a zombie that looked as `looked` and faces `facing` (radians), pushed along `away` (the unit vector from the
	/// attacker), starting at `since`.
	pub fn of_shove(
		since: Tick,
		critical: bool,
		looked: LyingFacing,
		facing: f64,
		away: (f64, f64),
	) -> Slide {
		let along_facing = (facing.cos(), facing.sin());
		let direction = match (critical, looked) {
			(false, _) => away,
			(true, LyingFacing::Away) => along_facing,
			(true, _) => (-along_facing.0, -along_facing.1),
		};
		Slide {
			since,
			critical,
			looked,
			direction,
			travelled: 0.0,
		}
	}

	/// The distance the profile has reached `updates` after the collision moment; it stays at its last value after the 80th.
	pub fn distance_at(
		&self,
		updates: u32,
	) -> f64 {
		let profile = profile_of(self.critical, self.looked);
		let Some(next) = profile.iter().position(|&(at, _)| at >= updates) else {
			return profile[profile.len() - 1].1;
		};
		if next == 0 {
			return profile[0].1;
		}
		let ((from_at, from), (to_at, to)) = (profile[next - 1], profile[next]);
		from + (to - from) * f64::from(updates - from_at) / f64::from(to_at - from_at)
	}

	/// The updates of the stock's count that `ticks` of a clock of `ticks_per_second` are.
	pub fn updates_in(
		ticks: u64,
		ticks_per_second: u32,
	) -> u32 {
		(ticks * UPDATES_PER_SECOND / u64::from(ticks_per_second.max(1))) as u32
	}

	/// Whether the profile has reached its end at `updates`.
	pub fn is_over_at(
		&self,
		updates: u32,
	) -> bool {
		let profile = profile_of(self.critical, self.looked);
		updates >= profile[profile.len() - 1].0
	}
}

fn profile_of(
	critical: bool,
	looked: LyingFacing,
) -> &'static Profile {
	match (critical, looked) {
		(false, LyingFacing::Toward) => &PLAIN_TOWARD,
		(false, LyingFacing::Away) => &PLAIN_AWAY,
		(false, LyingFacing::Across) => &PLAIN_ACROSS,
		(true, LyingFacing::Toward) => &KNOCKED_TOWARD,
		(true, LyingFacing::Away) => &KNOCKED_AWAY,
		(true, LyingFacing::Across) => &KNOCKED_ACROSS,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn slide(
		critical: bool,
		looked: LyingFacing,
	) -> Slide {
		Slide::of_shove(Tick(0), critical, looked, std::f64::consts::PI, (1.0, 0.0))
	}

	// ledger: sim.combat.shove.001
	// spec weapon-melee "What the zombie does": a plain shove at a zombie that looked at the player slides it 0.15, 0.58 and 0.84 tiles at 20, 40 and 80 updates after the
	// collision moment (plus or minus 0.1), one that is knocked down 0.11, 0.45 and 1.43.
	#[test]
	fn the_slide_follows_the_stocks_means_at_twenty_forty_and_eighty_updates() {
		let plain = slide(false, LyingFacing::Toward);
		let knocked = slide(true, LyingFacing::Toward);
		for (profile, at, expected) in [
			(&plain, 20, 0.15),
			(&plain, 40, 0.58),
			(&plain, 80, 0.84),
			(&knocked, 20, 0.11),
			(&knocked, 40, 0.45),
			(&knocked, 80, 1.43),
		] {
			assert!((profile.distance_at(at) - expected).abs() < 0.1, "{at} updates: {}", profile.distance_at(at));
		}
		assert_eq!(plain.distance_at(0), 0.0);
		assert_eq!(plain.distance_at(200), 0.838, "it stays where it stopped");
	}

	// spec weapon-melee: with its back turned a plain shove slides it 0.41 tiles at 40 and at 80 updates, across 0.46 and 0.56.
	#[test]
	fn a_zombie_whose_back_is_turned_slides_less_and_stops_sooner() {
		let away = slide(false, LyingFacing::Away);
		assert!((away.distance_at(40) - 0.41).abs() < 0.1 && (away.distance_at(80) - 0.41).abs() < 0.1);
		let across = slide(false, LyingFacing::Across);
		assert!((across.distance_at(40) - 0.46).abs() < 0.1 && (across.distance_at(80) - 0.56).abs() < 0.1);
	}

	// spec weapon-melee: a knock-down slides a zombie that looked at the player backwards along its facing, one with its back turned forwards, one across backwards.
	#[test]
	fn a_knock_down_slides_along_the_zombies_facing() {
		let facing_west = std::f64::consts::PI;
		let toward = Slide::of_shove(Tick(0), true, LyingFacing::Toward, facing_west, (1.0, 0.0));
		assert!((toward.direction.0 - 1.0).abs() < 1e-9, "away from a player it looked at");
		let away = Slide::of_shove(Tick(0), true, LyingFacing::Away, 0.0, (1.0, 0.0));
		assert!((away.direction.0 - 1.0).abs() < 1e-9, "forwards, which is away from the player behind it");
		let across = Slide::of_shove(Tick(0), true, LyingFacing::Across, std::f64::consts::FRAC_PI_2, (1.0, 0.0));
		assert!((across.direction.1 + 1.0).abs() < 1e-9, "backwards along its facing");
	}

	#[test]
	fn the_stocks_updates_are_sixtieth_parts_of_a_second() {
		assert_eq!(Slide::updates_in(30, 30), 60);
		assert_eq!(Slide::updates_in(41, 60), 41);
	}
}
