//! Hand-written checks of the examples and edges in spec `spec/sim/body-skills.md`. The expected numbers come from the
//! spec text (its examples and tables), not from the code under test. The oracle cases are in `tests/sim_cases`.

use pz_actors::body_rates::{BodyConditions, SleepRules, StatsDecrease, update_body_stats};
use pz_actors::carrying::{max_carry_weight, strength_weight_modifier};
use pz_actors::experience::{
	BoostContext, Experience, ProfessionBoosts, SandboxExperienceMultipliers,
};
use pz_actors::moodles::{MoodleType, Moodles, level_for_stats};
use pz_actors::perks::{PERK_COUNT, Perk};
use pz_actors::stats::{BodyStats, Stat};
use pz_actors::traits::{Trait, TraitSet};

fn conditions(multiplier: f32, day_minutes: f64) -> BodyConditions {
	BodyConditions {
		multiplier,
		day_length_minutes: day_minutes,
		stats_decrease: StatsDecrease::Normal,
		sleep_rules: SleepRules {
			sleep_allowed: true,
			sleep_needed: true,
		},
		in_room: true,
	}
}

fn one_update(stats: &mut BodyStats, traits: TraitSet, conditions: &BodyConditions) {
	update_body_stats(stats, traits, conditions);
}

fn close(actual: f32, expected: f64, relative: f64) -> bool {
	(f64::from(actual) - expected).abs() <= relative * expected.abs()
}

// B1: the spec's example, multiplier 4.5, 90-minute day, hunger 0, gives +1.44e-5.
#[test]
fn hunger_grows_by_the_specified_example_amount() {
	let mut stats = BodyStats::new();
	one_update(&mut stats, TraitSet::new(), &conditions(4.5, 90.0));
	assert!(close(stats.get(Stat::Hunger), 1.44e-5, 1e-6));
}

// B1: Hearty Appetite 1.5, Light Eater 0.75, both multiply.
#[test]
fn appetite_traits_scale_hunger_gain() {
	let gain = |traits: &[Trait]| {
		let mut set = TraitSet::new();
		traits.iter().for_each(|t| set.add(*t));
		let mut stats = BodyStats::new();
		one_update(&mut stats, set, &conditions(4.5, 90.0));
		f64::from(stats.get(Stat::Hunger))
	};
	let base = gain(&[]);
	assert!((gain(&[Trait::HeartyAppetite]) / base - 1.5).abs() < 1e-5);
	assert!((gain(&[Trait::LightEater]) / base - 0.75).abs() < 1e-5);
	assert!((gain(&[Trait::HeartyAppetite, Trait::LightEater]) / base - 1.125).abs() < 1e-5);
}

// B1: hunger is limited to 1.
#[test]
fn hunger_stays_within_one() {
	let mut stats = BodyStats::new();
	stats.set(Stat::Hunger, 1.0);
	one_update(&mut stats, TraitSet::new(), &conditions(4.5, 90.0));
	assert_eq!(stats.get(Stat::Hunger), 1.0);
}

// B2: High Thirst doubles, Low Thirst halves, both leave it unchanged.
#[test]
fn thirst_traits_scale_thirst_gain() {
	let gain = |traits: &[Trait]| {
		let mut set = TraitSet::new();
		traits.iter().for_each(|t| set.add(*t));
		let mut stats = BodyStats::new();
		one_update(&mut stats, set, &conditions(1.0, 90.0));
		f64::from(stats.get(Stat::Thirst))
	};
	let base = gain(&[]);
	assert!((gain(&[Trait::HighThirst]) / base - 2.0).abs() < 1e-5);
	assert!((gain(&[Trait::LowThirst]) / base - 0.5).abs() < 1e-5);
	assert!((gain(&[Trait::HighThirst, Trait::LowThirst]) / base - 1.0).abs() < 1e-5);
}

// B0: a rate with the day-length factor is 60 x coefficient per game minute whatever the day length; the game clock
// advances m / (2 * minutes per day) game minutes per update, so a day of 30 real minutes has three times the rate
// per update of a day of 90 minutes.
#[test]
fn thirst_rate_per_update_follows_day_length() {
	let thirst_after = |day_minutes: f64| {
		let mut stats = BodyStats::new();
		one_update(&mut stats, TraitSet::new(), &conditions(1.0, day_minutes));
		stats.get(Stat::Thirst)
	};
	assert!((thirst_after(30.0) / thirst_after(90.0) - 3.0).abs() < 1e-4);
}

// B5 and Q089: boredom does not depend on the day length.
#[test]
fn boredom_outside_a_room_ignores_day_length() {
	let boredom_after = |day_minutes: f64| {
		let mut stats = BodyStats::new();
		stats.set(Stat::Boredom, 50.0);
		let mut outdoors = conditions(2.0, day_minutes);
		outdoors.in_room = false;
		one_update(&mut stats, TraitSet::new(), &outdoors);
		stats.get(Stat::Boredom)
	};
	assert_eq!(boredom_after(30.0), boredom_after(90.0));
	assert!(close(boredom_after(90.0), 50.0 - 0.0385 * 0.1 * 2.0, 1e-6));
}

// B3: where sleep is not allowed or not needed (the stock default) fatigue never rises above one update's step.
#[test]
fn fatigue_is_reset_where_sleep_is_not_needed() {
	let mut stats = BodyStats::new();
	stats.set(Stat::Fatigue, 0.5);
	let mut stock = conditions(1.0, 90.0);
	stock.sleep_rules = SleepRules::default();
	one_update(&mut stats, TraitSet::new(), &stock);
	assert!(stats.get(Stat::Fatigue) < 1e-4);
}

// B3: fatigue gain is 0.0000345 x StatsDecrease x max(1 - endurance, 0.3) x m x day factor.
#[test]
fn fatigue_gain_follows_endurance_with_a_floor() {
	let gain_at = |endurance: f64| {
		let mut stats = BodyStats::new();
		stats.set(Stat::Endurance, endurance);
		one_update(&mut stats, TraitSet::new(), &conditions(3.0, 90.0));
		f64::from(stats.get(Stat::Fatigue))
	};
	let unit = 0.0000345 * 3.0 / 3.0;
	assert!((gain_at(1.0) / (unit * 0.3) - 1.0).abs() < 1e-4);
	assert!((gain_at(0.25) / (unit * 0.75) - 1.0).abs() < 1e-4);
}

// B4: stress falls and does not go below 0.
#[test]
fn stress_falls_to_zero_and_no_further() {
	let mut stats = BodyStats::new();
	stats.set(Stat::Stress, 0.0001);
	for _ in 0..10 {
		one_update(&mut stats, TraitSet::new(), &conditions(4.5, 90.0));
	}
	assert_eq!(stats.get(Stat::Stress), 0.0);
}

// B5: in a room idleness grows and then boredom grows with the idleness of the previous update; boredom is limited to 100.
#[test]
fn boredom_grows_with_the_previous_updates_idleness() {
	let mut stats = BodyStats::new();
	one_update(&mut stats, TraitSet::new(), &conditions(1.0, 90.0));
	assert_eq!(
		stats.get(Stat::Boredom),
		0.0,
		"idleness was 0 before the first update"
	);
	assert!(stats.get(Stat::Idleness) > 0.0);
	one_update(&mut stats, TraitSet::new(), &conditions(1.0, 90.0));
	assert!(stats.get(Stat::Boredom) > 0.0);
	stats.set(Stat::Boredom, 100.0);
	stats.set(Stat::Idleness, 1.0);
	one_update(&mut stats, TraitSet::new(), &conditions(1.0, 90.0));
	assert_eq!(stats.get(Stat::Boredom), 100.0);
}

// M1: StatsDecrease options 1 to 5 are 2.0, 1.6, 1.0, 0.8, 0.65.
#[test]
fn stats_decrease_option_values() {
	let multipliers: Vec<f64> = (1..=5)
		.map(|v| StatsDecrease::from_option_value(v).unwrap().multiplier())
		.collect();
	assert_eq!(multipliers, vec![2.0, 1.6, 1.0, 0.8, 0.65]);
	assert!(StatsDecrease::from_option_value(6).is_none());
}

// M1: a level is the number of thresholds strictly exceeded; sitting exactly on a threshold does not count.
#[test]
fn moodle_level_counts_thresholds_strictly_exceeded() {
	let level_at = |moodle: MoodleType, stat: Stat, value: f64| {
		let mut stats = BodyStats::new();
		stats.set(stat, value);
		level_for_stats(moodle, &stats)
	};
	assert_eq!(level_at(MoodleType::Hungry, Stat::Hunger, 0.0), 0);
	assert_eq!(level_at(MoodleType::Hungry, Stat::Hunger, 0.25), 1);
	assert_eq!(level_at(MoodleType::Hungry, Stat::Hunger, 0.252), 2);
	assert_eq!(level_at(MoodleType::Hungry, Stat::Hunger, 1.0), 4);
	assert_eq!(level_at(MoodleType::Bored, Stat::Boredom, 25.0), 0);
	assert_eq!(level_at(MoodleType::Bored, Stat::Boredom, 25.2), 1);
	assert_eq!(level_at(MoodleType::Panic, Stat::Panic, 6.2), 1);
	assert_eq!(level_at(MoodleType::Angry, Stat::Anger, 0.752), 4);
}

// M1: a level shows what the statistics were when the update began.
#[test]
fn moodles_show_the_level_before_the_updates_changes() {
	let mut stats = BodyStats::new();
	stats.set(Stat::Wetness, 14.8);
	let mut moodles = Moodles::new();
	assert_eq!(moodles.level(MoodleType::Wet), 0, "no update yet");
	stats.set(Stat::Wetness, 40.2);
	moodles.refresh(&stats);
	assert_eq!(moodles.level(MoodleType::Wet), 2);
}

// Experience: level totals of the spec's two tables.
#[test]
fn level_totals_of_the_two_tables() {
	assert_eq!(Perk::Cooking.level_for_experience(74.9), 0);
	assert_eq!(Perk::Cooking.level_for_experience(75.0), 1);
	assert_eq!(Perk::Cooking.level_for_experience(32775.0), 10);
	assert_eq!(Perk::Strength.level_for_experience(1499.0), 0);
	assert_eq!(Perk::Fitness.level_for_experience(1500.0), 1);
	assert_eq!(Perk::Strength.level_for_experience(487500.0), 10);
	assert_eq!(Perk::Fitness.max_experience(), 487500.0);
}

#[test]
fn the_perk_list_has_42_perks_in_order() {
	assert_eq!(Perk::Butchering.index(), PERK_COUNT - 1);
	assert_eq!(
		Perk::from_id("PlantScavenging"),
		Some(Perk::PlantScavenging)
	);
	assert_eq!(Perk::Lightfoot.id(), "Lightfoot");
	assert_eq!(Perk::Cooking.group(), Some(Perk::Crafting));
	assert_eq!(Perk::Doctor.group(), Some(Perk::Survivalist));
	assert_eq!(Perk::from_id("Nope"), None);
}

// X1: experience is limited to 0 and the level-10 total; every level crossed is gained or lost.
#[test]
fn plain_experience_is_limited_and_moves_levels() {
	let mut xp = Experience::new();
	xp.add_plain(Perk::Cooking, 1_000_000.0);
	assert_eq!(
		(xp.points(Perk::Cooking), xp.level(Perk::Cooking)),
		(32775.0, 10)
	);
	xp.add_plain(Perk::Cooking, 5.0);
	assert_eq!(xp.points(Perk::Cooking), 32775.0);
	xp.add_plain(Perk::Cooking, -1_000_000.0);
	assert_eq!(
		(xp.points(Perk::Cooking), xp.level(Perk::Cooking)),
		(0.0, 0)
	);
	xp.add_plain(Perk::Cooking, 225.0);
	assert_eq!(xp.level(Perk::Cooking), 2);
	xp.add_plain(Perk::Cooking, -1.0);
	assert_eq!(xp.level(Perk::Cooking), 1);
}

fn boosted_gain(
	perk: Perk,
	profession: &ProfessionBoosts,
	traits: &[Trait],
	sandbox: &SandboxExperienceMultipliers,
) -> f32 {
	let mut set = TraitSet::new();
	traits.iter().for_each(|t| set.add(*t));
	let context = BoostContext {
		profession,
		traits: set,
		sandbox,
	};
	let mut xp = Experience::new();
	xp.add_boosted(perk, 100.0, &context);
	xp.points(perk)
}

// X2: profession level 0 or unlisted gives 0.25, 1 gives 1 (1.25 for Sprinting), 2 gives 1.33, 3 or more 1.66.
#[test]
fn profession_boost_levels() {
	let stock = SandboxExperienceMultipliers::default();
	let profession = ProfessionBoosts::from_levels([
		("Cooking", 4),
		("Axe", 2),
		("Aiming", 1),
		("Sprinting", 1),
		("Maintenance", 0),
	]);
	let gain = |perk| boosted_gain(perk, &profession, &[], &stock);
	assert_eq!(gain(Perk::Cooking), 166.0);
	assert_eq!(gain(Perk::Axe), 133.0);
	assert_eq!(gain(Perk::Aiming), 100.0);
	assert_eq!(gain(Perk::Sprinting), 125.0);
	assert_eq!(gain(Perk::Maintenance), 25.0);
	assert_eq!(gain(Perk::Fishing), 25.0, "not listed");
}

// X2: Fitness and Strength ignore the 0.25 and the increases; Sprinting ignores the 0.25 and Slow Learner.
#[test]
fn physical_perks_ignore_some_boosts() {
	let stock = SandboxExperienceMultipliers::default();
	let none = ProfessionBoosts::none();
	assert_eq!(boosted_gain(Perk::Strength, &none, &[], &stock), 100.0);
	assert_eq!(
		boosted_gain(Perk::Fitness, &none, &[Trait::FastLearner], &stock),
		100.0
	);
	let high = ProfessionBoosts::from_levels([("Fitness", 3), ("Sprinting", 0)]);
	assert_eq!(boosted_gain(Perk::Fitness, &high, &[], &stock), 100.0);
	assert_eq!(
		boosted_gain(Perk::Sprinting, &high, &[Trait::SlowLearner], &stock),
		100.0
	);
}

// X2: Fast Learner 1.3, Slow Learner 0.7, Pacifist 0.75 for weapon skills and Aiming, Crafty 1.3 for the Crafting group.
#[test]
fn trait_factors_on_experience() {
	let stock = SandboxExperienceMultipliers::default();
	let level_one = ProfessionBoosts::from_levels([
		("Cooking", 1),
		("Axe", 1),
		("Aiming", 1),
		("Fishing", 1),
		("Lightfoot", 1),
	]);
	let gain = |perk, traits: &[Trait]| boosted_gain(perk, &level_one, traits, &stock);
	assert_eq!(gain(Perk::Cooking, &[Trait::FastLearner]), 130.0);
	assert_eq!(gain(Perk::Cooking, &[Trait::SlowLearner]), 70.0);
	assert_eq!(gain(Perk::Axe, &[Trait::Pacifist]), 75.0);
	assert_eq!(gain(Perk::Aiming, &[Trait::Pacifist]), 75.0);
	assert_eq!(gain(Perk::Fishing, &[Trait::Pacifist]), 100.0);
	assert_eq!(gain(Perk::Cooking, &[Trait::Crafty]), 130.0);
	assert_eq!(
		gain(Perk::Fishing, &[Trait::Crafty]),
		100.0,
		"Fishing is not a Crafting skill"
	);
	assert_eq!(gain(Perk::Lightfoot, &[Trait::Crafty]), 100.0);
}

// X2: the global multiplier when its toggle is on, the skill's own otherwise.
#[test]
fn sandbox_multipliers_on_experience() {
	let level_one = ProfessionBoosts::from_levels([("Cooking", 1)]);
	let mut sandbox = SandboxExperienceMultipliers {
		use_global: true,
		global: 2.0,
		..Default::default()
	};
	sandbox.per_perk.insert(Perk::Cooking, 3.0);
	assert_eq!(
		boosted_gain(Perk::Cooking, &level_one, &[], &sandbox),
		200.0
	);
	sandbox.use_global = false;
	assert_eq!(
		boosted_gain(Perk::Cooking, &level_one, &[], &sandbox),
		300.0
	);
}

// S1: the maximum weight at Strength levels 0, 5, 8, 10 is 6, 12, 16, 20 (measured); hunger level 3 takes 2 off.
#[test]
fn carrying_capacity_examples() {
	assert_eq!(max_carry_weight(0, 0, 1.0), 6);
	assert_eq!(max_carry_weight(5, 0, 1.0), 12);
	assert_eq!(max_carry_weight(8, 0, 1.0), 16);
	assert_eq!(max_carry_weight(10, 0, 1.0), 20);
	assert_eq!(max_carry_weight(5, 2, 1.0), 10);
	assert_eq!(max_carry_weight(0, 100, 1.0), 0, "never below 0");
	assert_eq!(strength_weight_modifier(2), 1.07);
}

// Data link: the boosts of a profession definition read by pz-data-characters drive the factors.
#[test]
fn boosts_come_from_a_profession_definition() {
	use pz_data_characters::character_definitions::{CharacterDefinition, DefinitionKind};
	let definition = CharacterDefinition {
		kind: DefinitionKind::Profession,
		type_id: "base:chef".to_owned(),
		ui_name_key: None,
		ui_description_key: None,
		cost: 0,
		is_free: false,
		disabled_in_multiplayer: false,
		granted_recipes: Vec::new(),
		granted_traits: Vec::new(),
		mutually_exclusive: Vec::new(),
		xp_boosts: [("Cooking".to_owned(), 4), ("Butchering".to_owned(), 2)].into(),
	};
	let boosts = ProfessionBoosts::from_definition(&definition);
	let stock = SandboxExperienceMultipliers::default();
	assert_eq!(boosted_gain(Perk::Cooking, &boosts, &[], &stock), 166.0);
	assert_eq!(boosted_gain(Perk::Butchering, &boosts, &[], &stock), 133.0);
}
