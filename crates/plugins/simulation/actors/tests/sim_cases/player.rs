//! The scenario player: one character made of the crate's rules, as the oracle's scenario player is (idle, awake,
//! empty-handed). The test owns this composition; the crate itself only offers the rules.

use std::collections::BTreeMap;

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_health::pain_statistic::update_pain;
use pz_actors::body_health::update::{UpdateInputs, illness_is_worse_than_infection, update_body_health};
use pz_actors::body_parts::Injuries;
use pz_actors::body_rates::{BodyConditions, SleepRules, StatsDecrease, update_body_stats_with};
use pz_actors::extra_stats::{ExtraStat, ExtraStats};
use pz_core::WorldRng;
use pz_actors::carrying::{max_carry_weight, moodle_weight_reduction, strength_weight_modifier};
use pz_actors::experience::{
	BoostContext, Experience, ProfessionBoosts, SandboxExperienceMultipliers,
};
use pz_actors::moodles::Moodles;
use pz_actors::perks::Perk;
use pz_actors::stats::BodyStats;
use pz_actors::traits::TraitSet;
use pz_actors::tunables::Tunables;

/// The character's own carry factor: 1 unless set (spec S1).
const DEFAULT_CARRY_FACTOR: f32 = 1.0;

pub struct ScenarioPlayer {
	pub stats: BodyStats,
	pub traits: TraitSet,
	pub moodles: Moodles,
	pub experience: Experience,
	pub profession: ProfessionBoosts,
	pub sandbox_experience: SandboxExperienceMultipliers,
	pub conditions: BodyConditions,
	/// The base rates; the oracle cases always run the vanilla values.
	pub rates: Tunables,
	/// Levels set directly by `setPerkLevelDebug`; they win over the levels the experience gives.
	level_overrides: BTreeMap<Perk, u8>,
	max_weight: i32,
	/// The weight the moodles took off at the last update (S1 uses the previous update's levels).
	last_moodle_reduction: i32,
	pub injuries: Injuries,
	pub body: BodyHealth,
	pub extra: ExtraStats,
	/// The character's health reached 0 (injury-medicine P3).
	pub dead: bool,
	/// The draws of the update (a wound's infection setting in); the cases are deterministic apart from those.
	rng: WorldRng,
}

/// The draws of a case come from this seed.
const CASE_SEED: u64 = 1;
/// The stock `WoundInfectionFactor`.
const DEFAULT_WOUND_INFECTION_FACTOR: f32 = 1.0;

impl ScenarioPlayer {
	pub fn new(
		conditions: BodyConditions,
		sandbox_experience: SandboxExperienceMultipliers,
	) -> Self {
		ScenarioPlayer {
			stats: BodyStats::new(),
			traits: TraitSet::new(),
			moodles: Moodles::new(),
			experience: Experience::new(),
			profession: ProfessionBoosts::none(),
			sandbox_experience,
			conditions,
			rates: Tunables::default(),
			level_overrides: BTreeMap::new(),
			max_weight: max_carry_weight(0, 0, DEFAULT_CARRY_FACTOR),
			last_moodle_reduction: 0,
			injuries: Injuries::new(),
			body: BodyHealth::default(),
			extra: ExtraStats::new(),
			dead: false,
			rng: WorldRng::from_seed(CASE_SEED),
		}
	}

	/// One call of the character's update: the carrying capacity from the previous update's moodles, then the
	/// moodles from the statistics as they stand, then the statistics move.
	pub fn update(&mut self) {
		self.max_weight = max_carry_weight(
			self.perk_level(Perk::Strength),
			self.last_moodle_reduction,
			DEFAULT_CARRY_FACTOR,
		);
		self.moodles.refresh(&self.stats);
		self.last_moodle_reduction = moodle_weight_reduction(&self.moodles);
		self.update_health();
		update_body_stats_with(&mut self.stats, self.traits, &self.conditions, &self.rates);
		self.update_injury_pain();
	}

	/// The Characters stage's body update, with the stock's quiet conditions: awake, no heavy load, no poison.
	fn update_health(&mut self) {
		let inputs = UpdateInputs {
			multiplier: f64::from(self.conditions.multiplier),
			asleep: false,
			heavy_load_hit: false,
			poison: self.extra.get(ExtraStat::Poison),
			illness_is_worse_than_infection: illness_is_worse_than_infection(
				&self.extra,
				&self.injuries,
				DEFAULT_WOUND_INFECTION_FACTOR,
			),
		};
		let rng = &mut self.rng;
		update_body_health(&mut self.injuries, &mut self.body, &mut self.moodles, &inputs, &mut || rng.unit_f64());
		self.dead |= self.body.overall <= 0.0;
	}

	/// The Movement stage's part of the update: the added pain falls, then the Pain statistic follows.
	fn update_injury_pain(&mut self) {
		self.injuries.raise_short_deep_wounds();
		self.injuries.decay_added_pain(self.conditions.multiplier);
		update_pain(&self.injuries, &mut self.extra, &mut self.moodles, self.body.updates);
	}

	pub fn perk_level(
		&self,
		perk: Perk,
	) -> u8 {
		match self.level_overrides.get(&perk) {
			Some(&level) => level,
			None => self.experience.level(perk),
		}
	}

	pub fn set_perk_level_debug(
		&mut self,
		perk: Perk,
		level: u8,
	) {
		self.level_overrides.insert(perk, level);
	}

	pub fn max_weight(&self) -> i32 {
		self.max_weight
	}

	pub fn weight_modifier(&self) -> f32 {
		strength_weight_modifier(self.perk_level(Perk::Strength))
	}

	/// `AddXP` with the five-argument form: `boost` chooses between the plain and the boosted addition.
	pub fn add_experience(
		&mut self,
		perk: Perk,
		amount: f32,
		boost: bool,
	) {
		if !boost {
			self.experience.add_plain(perk, amount);
			return;
		}
		let context = BoostContext {
			profession: &self.profession,
			traits: self.traits,
			sandbox: &self.sandbox_experience,
		};
		self.experience.add_boosted(perk, amount, &context);
	}
}

/// The conditions a case's `setup` asks for, with the defaults of the stock server (spec scenario-format).
pub fn conditions_from_setup(setup: &serde_json::Value) -> BodyConditions {
	let number =
		|key: &str, default: f64| setup.get(key).and_then(|v| v.as_f64()).unwrap_or(default);
	let option = |group: &str, key: &str| setup.get(group).and_then(|g| g.get(key));
	let stats_decrease = option("sandbox", "StatsDecrease")
		.and_then(|v| v.as_u64())
		.and_then(|v| StatsDecrease::from_option_value(v as u8))
		.unwrap_or(StatsDecrease::Normal);
	let flag = |key: &str| option("server", key).and_then(|v| v.as_bool()).unwrap_or(false);
	BodyConditions {
		multiplier: number("multiplier", 4.5) as f32,
		day_length_minutes: number("minutes_per_day", 90.0),
		stats_decrease,
		sleep_rules: SleepRules {
			sleep_allowed: flag("SleepAllowed"),
			sleep_needed: flag("SleepNeeded"),
		},
		in_room: setup.get("place").and_then(|v| v.as_str()) != Some("outdoors"),
	}
}

/// The sandbox experience multipliers a case's `setup` asks for (spec X2); the stock settings otherwise.
pub fn experience_multipliers_from_setup(
	setup: &serde_json::Value
) -> SandboxExperienceMultipliers {
	let mut multipliers = SandboxExperienceMultipliers::default();
	let Some(sandbox) = setup.get("sandbox").and_then(|v| v.as_object()) else {
		return multipliers;
	};
	for (key, value) in sandbox {
		match key.as_str() {
			"MultiplierConfig.GlobalToggle" => {
				multipliers.use_global = value.as_bool() == Some(true)
			}
			"MultiplierConfig.Global" => multipliers.global = value.as_f64().unwrap_or(1.0) as f32,
			other => {
				let perk = other.strip_prefix("MultiplierConfig.").and_then(Perk::from_id);
				if let (Some(perk), Some(factor)) = (perk, value.as_f64()) {
					multipliers.per_perk.insert(perk, factor as f32);
				}
			}
		}
	}
	multipliers
}
