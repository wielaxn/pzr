//! The six kinds of wound a part can carry and the amounts each one sets (spec injury-medicine D1 to D4, D13).

use crate::logic::body_parts::PartInjury;

/// A kind of wound with a time that heals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WoundKind {
	Scratch,
	Cut,
	DeepWound,
	Bite,
	Burn,
	Fracture,
}

impl WoundKind {
	pub const ALL: [WoundKind; 6] = [
		WoundKind::Scratch,
		WoundKind::Cut,
		WoundKind::DeepWound,
		WoundKind::Bite,
		WoundKind::Burn,
		WoundKind::Fracture,
	];

	/// D1: the health a part with this wound loses per update and unit of the raw multiplier (a bullet and glass add nothing of their own).
	pub fn steady_loss(self) -> f64 {
		match self {
			WoundKind::Scratch => 0.0033569,
			WoundKind::Cut => 0.0087145,
			WoundKind::DeepWound => 0.0158573,
			WoundKind::Bite => 0.0104997,
			WoundKind::Burn => 0.0194287,
			WoundKind::Fracture => 0.0158573,
		}
	}

	/// D2: how far the wound's time falls per update and unit of the raw multiplier. fitted: on the decay cases, 2,000 updates.
	pub fn time_decay(self) -> f64 {
		match self {
			WoundKind::Scratch => 1.0e-5,
			WoundKind::Cut => 1.0e-6,
			WoundKind::DeepWound => 2.0e-6,
			WoundKind::Bite | WoundKind::Burn | WoundKind::Fracture => 5.0e-6,
		}
	}

	/// D3: the pain per unit of the wound's time (a bite's pain is its added pain, 50).
	pub fn pain_per_time(self) -> f64 {
		match self {
			WoundKind::Scratch => 1.7,
			WoundKind::Cut => 2.5,
			WoundKind::DeepWound => 3.7,
			WoundKind::Bite => 0.0,
			WoundKind::Burn | WoundKind::Fracture => 1.0,
		}
	}

	/// D4: how many times faster the wound's time falls under a bandage. fitted; a bite, burn and fracture under a bandage were not measured.
	pub fn bandaged_time_factor(self) -> f64 {
		match self {
			WoundKind::Cut => 50.0,
			WoundKind::Scratch => 15.0,
			WoundKind::DeepWound => 10.0,
			WoundKind::Bite | WoundKind::Burn | WoundKind::Fracture => 1.0,
		}
	}

	/// D13: the bandage life this wound uses up per update and unit of the raw multiplier.
	pub fn bandage_life_loss(self) -> f64 {
		match self {
			WoundKind::Scratch => 8.0e-5,
			WoundKind::Cut => 1.0e-5,
			WoundKind::DeepWound | WoundKind::Burn | WoundKind::Bite => 1.0e-4,
			WoundKind::Fracture => 0.0,
		}
	}
}

impl PartInjury {
	/// The time of the wound of this kind; 0 when the part carries none.
	pub fn wound_time(
		&self,
		kind: WoundKind,
	) -> f32 {
		match kind {
			WoundKind::Scratch => self.scratch_time,
			WoundKind::Cut => self.cut_time,
			WoundKind::DeepWound => self.deep_wound_time,
			WoundKind::Bite => self.bite_time,
			WoundKind::Burn => self.burn_time,
			WoundKind::Fracture => self.fracture_time,
		}
	}

	pub fn wound_time_mut(
		&mut self,
		kind: WoundKind,
	) -> &mut f32 {
		match kind {
			WoundKind::Scratch => &mut self.scratch_time,
			WoundKind::Cut => &mut self.cut_time,
			WoundKind::DeepWound => &mut self.deep_wound_time,
			WoundKind::Bite => &mut self.bite_time,
			WoundKind::Burn => &mut self.burn_time,
			WoundKind::Fracture => &mut self.fracture_time,
		}
	}

	/// The kinds of wound the part carries now (a time above 0).
	pub fn carried_wounds(&self) -> impl Iterator<Item = WoundKind> + '_ {
		WoundKind::ALL.into_iter().filter(|&kind| self.wound_time(kind) > 0.0)
	}

	pub fn carries(
		&self,
		kind: WoundKind,
	) -> bool {
		self.wound_time(kind) > 0.0
	}

	/// D4, D7: whether the part's wounds take health: not under a bandage (a deep wound still does), and not a splinted fracture alone.
	pub fn loses_health_to_wounds(&self) -> bool {
		if self.bandaged {
			return self.carries(WoundKind::DeepWound);
		}
		let mut kinds = self.carried_wounds();
		match kinds.next() {
			None => false,
			Some(WoundKind::Fracture) if self.splinted => kinds.next().is_some(),
			Some(_) => true,
		}
	}

	/// D6: the part bleeds now: a bleeding time above 0 and no bandage.
	pub fn bleeds(&self) -> bool {
		self.bleeding_time > 0.0 && !self.bandaged
	}

	/// The part carries a wound of any kind.
	pub fn is_wounded(&self) -> bool {
		self.carried_wounds().next().is_some()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_bandage_stops_the_loss_of_all_but_a_deep_wound() {
		let mut part = PartInjury {
			cut_time: 5.0,
			..PartInjury::default()
		};
		assert!(part.loses_health_to_wounds());
		part.bandaged = true;
		assert!(!part.loses_health_to_wounds());
		part.deep_wound_time = 4.0;
		assert!(part.loses_health_to_wounds());
	}

	#[test]
	fn a_splinted_fracture_alone_takes_no_health() {
		let mut part = PartInjury {
			fracture_time: 30.0,
			splinted: true,
			..PartInjury::default()
		};
		assert!(!part.loses_health_to_wounds());
		part.scratch_time = 3.0;
		assert!(part.loses_health_to_wounds());
	}

	#[test]
	fn bleeding_needs_time_and_no_bandage() {
		let mut part = PartInjury {
			bleeding_time: 2.0,
			..PartInjury::default()
		};
		assert!(part.bleeds());
		part.bandaged = true;
		assert!(!part.bleeds());
	}
}
