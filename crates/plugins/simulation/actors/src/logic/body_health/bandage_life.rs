//! A bandage's life falls while it covers a wound (spec injury-medicine D13).

use crate::logic::body_health::wound_kinds::WoundKind;
use crate::logic::body_parts::PartInjury;

/// D13: while the part has a bleeding time, a deep wound uses up this much per update and unit of the multiplier.
const BLEEDING_DEEP_WOUND_LOSS: f64 = 5.0e-3;
/// D13: and any other wound this much (the worst kind counts once).
const BLEEDING_OTHER_LOSS: f64 = 3.0e-4;
/// D13: an infected wound (a bitten part counts as infected) uses up this much more.
const INFECTED_WOUND_LOSS: f64 = 2.0e-4;

impl PartInjury {
	/// D13: a bandage with no life left is dirty.
	pub fn bandage_is_dirty(&self) -> bool {
		self.bandage_life <= 0.0
	}
}

fn life_loss_per_multiplier(part: &PartInjury) -> f64 {
	let mut loss: f64 = part.carried_wounds().map(WoundKind::bandage_life_loss).sum();
	if part.bleeding_time > 0.0 {
		loss += if part.carries(WoundKind::DeepWound) {
			BLEEDING_DEEP_WOUND_LOSS
		} else {
			BLEEDING_OTHER_LOSS
		};
	}
	if part.wound_infected {
		loss += INFECTED_WOUND_LOSS;
	}
	loss
}

/// D13: the life of the part's bandage falls by this update's share.
pub fn use_up_bandage_life(
	part: &mut PartInjury,
	multiplier: f64,
) {
	if !part.bandaged {
		return;
	}
	let loss = life_loss_per_multiplier(part) * multiplier;
	if loss > 0.0 {
		part.bandage_life = (f64::from(part.bandage_life) - loss).max(0.0) as f32;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec D13: a Bandage of power 4 on a bleeding cut turns dirty after 12,900 units of the multiplier.
	#[test]
	fn a_bleeding_cut_uses_up_a_bandage_in_about_12900_units() {
		let mut part = PartInjury {
			cut_time: 15.0,
			bleeding_time: 4.0,
			bandaged: true,
			bandage_life: 4.0,
			..PartInjury::default()
		};
		let mut units = 0.0_f64;
		while !part.bandage_is_dirty() {
			use_up_bandage_life(&mut part, 1.0);
			units += 1.0;
		}
		assert!((units - 12_900.0).abs() < 100.0, "{units}");
	}

	#[test]
	fn an_unbandaged_part_has_nothing_to_use_up() {
		let mut part = PartInjury {
			cut_time: 15.0,
			bandage_life: 4.0,
			..PartInjury::default()
		};
		use_up_bandage_life(&mut part, 1.0);
		assert_eq!(part.bandage_life, 4.0);
	}
}
