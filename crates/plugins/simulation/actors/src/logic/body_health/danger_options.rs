//! The sandbox options that decide how dangerous the zombies are to a character's body (spec player-danger Inputs).
//!
//! The defaults are the stock's (`spec/data/sandbox-options.tsv`).

/// `ZombieLore.Transmission`: which wounds infect (injury-medicine I6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transmission {
	BloodAndSaliva,
	SalivaOnly,
	Everyone,
	None,
}

impl Transmission {
	pub fn from_option_value(value: i64) -> Option<Transmission> {
		match value {
			1 => Some(Transmission::BloodAndSaliva),
			2 => Some(Transmission::SalivaOnly),
			3 => Some(Transmission::Everyone),
			4 => Some(Transmission::None),
			_ => None,
		}
	}
}

/// The options the danger chain reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DangerOptions {
	/// `ZombieLore.Transmission`, stock 1.
	pub transmission: Transmission,
	/// `ZombieLore.Mortality`, stock 5 (two to three days).
	pub mortality: u8,
	/// `ZombieLore.Reanimate`, stock 3 (zero to one minute).
	pub reanimate: u8,
	/// `ZombieLore.Strength`, stock 2.
	pub zombie_strength: u8,
	/// `ZombieLore.ZombiesDragDown`, stock true.
	pub drag_down: bool,
	/// `ZombieLore.ZombiesCrawlersDragDown`, stock false.
	pub crawlers_drag_down: bool,
	/// `RearVulnerability`, stock 3.
	pub rear_vulnerability: u8,
	/// `InjurySeverity`, stock 2.
	pub injury_severity: u8,
	/// `WoundInfectionFactor`, stock 1.
	pub wound_infection_factor: f32,
}

impl Default for DangerOptions {
	fn default() -> Self {
		DangerOptions {
			transmission: Transmission::BloodAndSaliva,
			mortality: 5,
			reanimate: 3,
			zombie_strength: 2,
			drag_down: true,
			crawlers_drag_down: false,
			rear_vulnerability: 3,
			injury_severity: 2,
			wound_infection_factor: 1.0,
		}
	}
}
