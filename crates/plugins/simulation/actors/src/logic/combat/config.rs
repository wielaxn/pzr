//! The combat configuration: sixty named numbers that the combat rules read when they run (spec movement-combat C1,
//! F3; table `spec/data/combat-config.tsv`, measured on the pinned build).
//!
//! Each key has a default, a minimum and a maximum; setting a value outside the range stores the nearest end. A Lua mod
//! can retune any key at any time and every later swing or shot uses the new value, so the rules take the
//! [`CombatConfig`] as an argument and read it where they need a number, never a copy made earlier. The key names are
//! the interface Lua calls (`CombatConfigKey.NAME`), so [`CombatKey::from_name`] and [`CombatKey::name`] spell them as
//! the game does.

/// The group a key belongs to (spec C1 families).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCategory {
	General,
	Firearm,
	Melee,
	Ballistics,
}

/// One key's measured limits and default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyLimits {
	pub category: KeyCategory,
	pub default: f64,
	pub minimum: f64,
	pub maximum: f64,
}

macro_rules! combat_keys {
	($($variant:ident => ($name:literal, $category:ident, $default:expr, $min:expr, $max:expr),)*) => {
		/// A key of the combat configuration.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
		pub enum CombatKey {
			$($variant,)*
		}

		impl CombatKey {
			/// Every key, in the order of the table.
			pub const ALL: [CombatKey; KEY_COUNT] = [$(CombatKey::$variant,)*];

			/// The name Lua uses (`CombatConfigKey.NAME`).
			pub fn name(self) -> &'static str {
				match self {
					$(CombatKey::$variant => $name,)*
				}
			}

			/// The key with this Lua name.
			pub fn from_name(name: &str) -> Option<CombatKey> {
				match name {
					$($name => Some(CombatKey::$variant),)*
					_ => None,
				}
			}

			/// The default, minimum, maximum and group of the key.
			pub fn limits(self) -> KeyLimits {
				match self {
					$(CombatKey::$variant => KeyLimits {
						category: KeyCategory::$category,
						default: $default,
						minimum: $min,
						maximum: $max,
					},)*
				}
			}
		}
	};
}

/// How many keys there are.
pub const KEY_COUNT: usize = 60;

combat_keys! {
	BaseWeaponDamageMultiplier => ("BASE_WEAPON_DAMAGE_MULTIPLIER", General, 0.3, 0.0, 1.0),
	WeaponLevelDamageMultiplierIncrement => ("WEAPON_LEVEL_DAMAGE_MULTIPLIER_INCREMENT", General, 0.1, 0.0, 1.0),
	PlayerReceivedDamageMultiplier => ("PLAYER_RECEIVED_DAMAGE_MULTIPLIER", General, 0.4, 0.0, 1.0),
	NonPlayerReceivedDamageMultiplier => ("NON_PLAYER_RECEIVED_DAMAGE_MULTIPLIER", General, 1.5, 0.0, 10.0),
	HeadHitDamageSplitModifier => ("HEAD_HIT_DAMAGE_SPLIT_MODIFIER", General, 3.0, 0.0, 10.0),
	LegHitDamageSplitModifier => ("LEG_HIT_DAMAGE_SPLIT_MODIFIER", General, 0.05, 0.0, 1.0),
	AdditionalCriticalHitChanceFromBehind => ("ADDITIONAL_CRITICAL_HIT_CHANCE_FROM_BEHIND", General, 30.0, 0.0, 100.0),
	AdditionalCriticalHitChanceDefault => ("ADDITIONAL_CRITICAL_HIT_CHANCE_DEFAULT", General, 5.0, 0.0, 100.0),
	RecoilDelay => ("RECOIL_DELAY", Firearm, 10.0, 0.0, 100.0),
	PointBlankDistance => ("POINT_BLANK_DISTANCE", Firearm, 3.5, 0.0, 10.0),
	LowLightThreshold => ("LOW_LIGHT_THRESHOLD", Firearm, 0.75, 0.0, 1.0),
	LowLightToHitMaximumPenalty => ("LOW_LIGHT_TO_HIT_MAXIMUM_PENALTY", Firearm, 50.0, 0.0, 100.0),
	PointBlankToHitMaximumBonus => ("POINT_BLANK_TO_HIT_MAXIMUM_BONUS", Firearm, 40.0, 0.0, 100.0),
	PointBlankDropOffToHitPenalty => ("POINT_BLANK_DROP_OFF_TO_HIT_PENALTY", Firearm, 0.7, 0.0, 1.0),
	PostShotAimingDelayRecoilModifier => ("POST_SHOT_AIMING_DELAY_RECOIL_MODIFIER", Firearm, 0.25, 0.0, 1.0),
	PostShotAimingDelayAimingModifier => ("POST_SHOT_AIMING_DELAY_AIMING_MODIFIER", Firearm, 0.05, 0.0, 1.0),
	OptimalRangeToHitMaximumBonus => ("OPTIMAL_RANGE_TO_HIT_MAXIMUM_BONUS", Firearm, 15.0, 0.0, 100.0),
	OptimalRangeDropOffToHitPenalty => ("OPTIMAL_RANGE_DROP_OFF_TO_HIT_PENALTY", Firearm, 4.0, 0.0, 10.0),
	OptimalRangeDropOffToHitPenaltyIncrement => ("OPTIMAL_RANGE_DROP_OFF_TO_HIT_PENALTY_INCREMENT", Firearm, 0.3, 0.0, 1.0),
	MinimumToHitChance => ("MINIMUM_TO_HIT_CHANCE", Firearm, 5.0, 0.0, 100.0),
	MaximumStartToHitChance => ("MAXIMUM_START_TO_HIT_CHANCE", Firearm, 95.0, 0.0, 100.0),
	MaximumToHitChance => ("MAXIMUM_TO_HIT_CHANCE", Firearm, 100.0, 0.0, 100.0),
	MovingToHitPenalty => ("MOVING_TO_HIT_PENALTY", Firearm, 5.0, 0.0, 100.0),
	RunningToHitPenalty => ("RUNNING_TO_HIT_PENALTY", Firearm, 15.0, 0.0, 100.0),
	SprintingToHitPenalty => ("SPRINTING_TO_HIT_PENALTY", Firearm, 25.0, 0.0, 100.0),
	MarksmanTraitToHitBonus => ("MARKSMAN_TRAIT_TO_HIT_BONUS", Firearm, 20.0, 0.0, 100.0),
	ArmPainToHitModifier => ("ARM_PAIN_TO_HIT_MODIFIER", Firearm, 0.1, 0.0, 1.0),
	PanicToHitBasePenalty => ("PANIC_TO_HIT_BASE_PENALTY", Firearm, 4.0, 0.0, 10.0),
	PanicToHitDistanceModifier => ("PANIC_TO_HIT_DISTANCE_MODIFIER", Firearm, 0.5, 0.0, 1.0),
	StressToHitBasePenalty => ("STRESS_TO_HIT_BASE_PENALTY", Firearm, 4.0, 0.0, 10.0),
	StressToHitDistanceModifier => ("STRESS_TO_HIT_DISTANCE_MODIFIER", Firearm, 0.5, 0.0, 1.0),
	TiredToHitBasePenalty => ("TIRED_TO_HIT_BASE_PENALTY", Firearm, 2.5, 0.0, 10.0),
	EnduranceToHitBasePenalty => ("ENDURANCE_TO_HIT_BASE_PENALTY", Firearm, 2.5, 0.0, 10.0),
	DrunkToHitBasePenalty => ("DRUNK_TO_HIT_BASE_PENALTY", Firearm, 4.0, 0.0, 10.0),
	DrunkToHitDistanceModifier => ("DRUNK_TO_HIT_DISTANCE_MODIFIER", Firearm, 0.5, 0.0, 1.0),
	WindIntensityToHitPenalty => ("WIND_INTENSITY_TO_HIT_PENALTY", Firearm, 6.0, 0.0, 10.0),
	WindIntensityToHitAimingModifier => ("WIND_INTENSITY_TO_HIT_AIMING_MODIFIER", Firearm, 0.2, 0.0, 1.0),
	WindIntensityToHitMinimumMarksmanModifier => ("WIND_INTENSITY_TO_HIT_MINIMUM_MARKSMAN_MODIFIER", Firearm, 0.6, 0.0, 1.0),
	WindIntensityToHitMaximumMarksmanModifier => ("WIND_INTENSITY_TO_HIT_MAXIMUM_MARKSMAN_MODIFIER", Firearm, 1.0, 0.0, 10.0),
	RainIntensityToHitDistanceModifier => ("RAIN_INTENSITY_TO_HIT_DISTANCE_MODIFIER", Firearm, 0.5, 0.0, 1.0),
	FogIntensityDistanceModifier => ("FOG_INTENSITY_DISTANCE_MODIFIER", Firearm, 10.0, 0.0, 100.0),
	PointBlankMaximumDistanceModifier => ("POINT_BLANK_MAXIMUM_DISTANCE_MODIFIER", Firearm, 1.0, 0.0, 10.0),
	SightlessToHitBaseDistance => ("SIGHTLESS_TO_HIT_BASE_DISTANCE", Firearm, 15.0, 0.0, 100.0),
	SightlessToHitProneModifier => ("SIGHTLESS_TO_HIT_PRONE_MODIFIER", Firearm, 2.0, 0.0, 10.0),
	SightlessAimDelayToHitDistanceModifier => ("SIGHTLESS_AIM_DELAY_TO_HIT_DISTANCE_MODIFIER", Firearm, 0.1, 0.0, 1.0),
	PiercingBulletDamageReduction => ("PIERCING_BULLET_DAMAGE_REDUCTION", Firearm, 5.0, 0.0, 100.0),
	FirearmRecoilMuscleStrainModifier => ("FIREARM_RECOIL_MUSCLE_STRAIN_MODIFIER", Firearm, 0.05, 0.0, 1.0),
	DrivebyDotOptimalAngle => ("DRIVEBY_DOT_OPTIMAL_ANGLE", Firearm, -0.7, -1.0, 1.0),
	DrivebyDotMaximumAngle => ("DRIVEBY_DOT_MAXIMUM_ANGLE", Firearm, -0.1, -1.0, 1.0),
	DrivebyDotToHitMaximumPenalty => ("DRIVEBY_DOT_TO_HIT_MAXIMUM_PENALTY", Firearm, 40.0, 0.0, 100.0),
	GlobalMeleeDamageReductionMultiplier => ("GLOBAL_MELEE_DAMAGE_REDUCTION_MULTIPLIER", Melee, 0.15, 0.0, 1.0),
	DamagePenaltyOneHandedTwoHandedWeaponMultiplier => ("DAMAGE_PENALTY_ONE_HANDED_TWO_HANDED_WEAPON_MULTIPLIER", Melee, 0.5, 0.0, 1.0),
	EnduranceLossTwoHandedPenaltyDivisor => ("ENDURANCE_LOSS_TWO_HANDED_PENALTY_DIVISOR", Melee, 1.5, 0.0, 10.0),
	EnduranceLossTwoHandedPenaltyScale => ("ENDURANCE_LOSS_TWO_HANDED_PENALTY_SCALE", Melee, 10.0, 0.0, 100.0),
	EnduranceLossFloorShoveMultiplier => ("ENDURANCE_LOSS_FLOOR_SHOVE_MULTIPLIER", Melee, 2.0, 0.0, 10.0),
	EnduranceLossCloseKillModifier => ("ENDURANCE_LOSS_CLOSE_KILL_MODIFIER", Melee, 0.2, 0.0, 1.0),
	EnduranceLossBaseScale => ("ENDURANCE_LOSS_BASE_SCALE", Melee, 0.28, 0.0, 1.0),
	EnduranceLossWeightModifier => ("ENDURANCE_LOSS_WEIGHT_MODIFIER", Melee, 0.3, 0.0, 1.0),
	EnduranceLossFinalMultiplier => ("ENDURANCE_LOSS_FINAL_MULTIPLIER", Melee, 0.04, 0.0, 1.0),
	BallisticsControllerDistanceThreshold => ("BALLISTICS_CONTROLLER_DISTANCE_THRESHOLD", Ballistics, 2.75, 0.0, 10.0),
}

/// The live values of the combat configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct CombatConfig {
	values: [f64; KEY_COUNT],
}

impl Default for CombatConfig {
	fn default() -> Self {
		let mut values = [0.0; KEY_COUNT];
		for key in CombatKey::ALL {
			values[key as usize] = key.limits().default;
		}
		CombatConfig {
			values,
		}
	}
}

impl CombatConfig {
	/// A configuration with every key at its default.
	pub fn new() -> CombatConfig {
		CombatConfig::default()
	}

	/// The value of a key right now.
	pub fn get(
		&self,
		key: CombatKey,
	) -> f64 {
		self.values[key as usize]
	}

	/// Stores a value, limited to the key's minimum and maximum (C1).
	pub fn set(
		&mut self,
		key: CombatKey,
		value: f64,
	) {
		let limits = key.limits();
		self.values[key as usize] = value.clamp(limits.minimum, limits.maximum);
	}

	/// The value as a 32-bit number, for the rules that compute in single precision.
	pub fn get_f32(
		&self,
		key: CombatKey,
	) -> f32 {
		self.get(key) as f32
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The measured table, committed with the spec.
	const MEASURED_TABLE: &str = include_str!("../../../../../../../spec/data/combat-config.tsv");

	#[test]
	fn every_key_has_the_default_and_limits_the_oracle_measured() {
		let rows: Vec<Vec<&str>> =
			MEASURED_TABLE.lines().skip(1).map(|line| line.split('\t').collect()).collect();
		assert_eq!(rows.len(), KEY_COUNT);
		for row in rows {
			let key = CombatKey::from_name(row[0]).expect("every measured key is known");
			let limits = key.limits();
			let number = |text: &str| text.parse::<f64>().expect("the table holds numbers");
			assert_eq!(
				(limits.default, limits.minimum, limits.maximum),
				(number(row[2]), number(row[3]), number(row[4])),
				"{}",
				row[0]
			);
		}
	}

	#[test]
	fn a_value_outside_the_range_is_stored_as_the_nearest_end() {
		let mut config = CombatConfig::new();
		config.set(CombatKey::HeadHitDamageSplitModifier, 1.0e6);
		assert_eq!(config.get(CombatKey::HeadHitDamageSplitModifier), 10.0);
		config.set(CombatKey::DrivebyDotOptimalAngle, -1.0e6);
		assert_eq!(config.get(CombatKey::DrivebyDotOptimalAngle), -1.0);
	}

	#[test]
	fn a_new_value_is_what_the_next_read_sees() {
		let mut config = CombatConfig::new();
		assert_eq!(config.get(CombatKey::PointBlankToHitMaximumBonus), 40.0);
		config.set(CombatKey::PointBlankToHitMaximumBonus, 10.0);
		assert_eq!(config.get(CombatKey::PointBlankToHitMaximumBonus), 10.0);
	}
}
