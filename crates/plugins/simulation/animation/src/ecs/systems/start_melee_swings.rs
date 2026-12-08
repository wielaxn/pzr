//! Animation stage, before the machine runs: the accepted presses of the attack button and the shove key start a melee swing, a shove or a stomp (spec
//! player-combat PA2, PA3, PA14; weapon-melee WM1, WM3, WM10; combat-hit S1 to S4).

use pz_actors::ecs::calls::combat::{AttackTarget, Fighter, critical_chance, held_weapon_level};
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::logic::body_parts::Injuries;
use pz_actors::logic::combat::attack_kind::{AttackKind, SwingFamily, choose_attack_kind};
use pz_actors::logic::combat::config::CombatKey;
use pz_actors::logic::combat::swing_roll::modifier_perk_level;
use pz_actors::logic::combat::weapon_skills::perk_of_weapon_skill;
use pz_actors::logic::combat::swing_speed::{
	SwingSpeedInputs, arm_slowing, clothing_factor, swing_speed,
};
use pz_actors::logic::held_hands::{HandsHeld, WEAPON_VARIABLE};
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::logic::perks::Perk;
use pz_actors::placement::{Facing, Position};
use pz_actors::logic::combat::shove::{
	ShoveCriticalInputs, shove_critical_chance, shove_shape, shoved_targets, stomped_target,
};
use pz_actors::{
	AttackReport, AttackReports, BareHandsWeapon, CombatConfig, Inventory, MeleeTarget, SimOptions,
	Skills,
};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_items::inventory::ItemStore;
use pz_items::weapon::{SwingKind, WeaponScript, WeaponSkill};
use pz_player::Aiming;
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::handoffs::{AcceptedPress, AttackPresses, PressedKey};
use crate::logic::melee_press::{SwingVariables, attack_variation};
use crate::logic::swing_setup::{SwingSetup, WorldTarget, strikes_from_behind, swinger_at};

/// Keeps the draws of a swing apart from the other streams of the Animation stage.
const PRESS_STREAM_TAG: u64 = 0x5357_494e;
/// The Axeman trait, which lifts the axe's slower swing.
const AXEMAN_TRAIT: &str = "base:axeman";
/// PA14: a critical swing plays faster by this factor.
const CRITICAL_SPEED_FACTOR: f32 = 1.1;
/// WM10: the chance, in percent, that a knife's close kill at a zombie that looks at the player is a critical, which is the kill.
// pzr:dev D1573 a knife's close kill from the front is critical at a fixed 10 percent whatever the skill and moodles; the rule that gives the stock's 9.75 percent is not known
// fitted: 10 from 400 clicks of the stock at Small Blade 0: 39 critical close kills (9.75 percent, 95 percent 7.2 to 13.1; run
// wpn4_stomp_knife-20261122T102222Z-409c8b); the chance of C3 (25 less a fifth, plus the 5 of the default) would be 21; how the skill moves it is not measured; the
// fit has no hold-out
const KNIFE_CLOSE_KILL_FRONT_CHANCE_PERCENT: u64 = 10;

type PlayerParts<'a> = (
	Entity,
	&'a Position,
	&'a Facing,
	&'a Inventory,
	&'a Skills,
	&'a Moodles,
	Option<&'a Injuries>,
	Option<&'a KnownTraits>,
	&'a Aiming,
	&'a mut AnimationVariables,
);

/// What the rules of the press need of the world, in one place.
struct Resources<'a> {
	items: &'a ItemStore,
	config: &'a CombatConfig,
	options: &'a SimOptions,
	/// The bare-hands weapon of the item scripts, when the game has them.
	bare_hands: Option<WeaponScript>,
	seed: u64,
}

/// Rolls the attack of each accepted press (PA2, PA3, PA14, S1): the kind, the critical roll, the swing speed and the variation, sets the variables the
/// machine and the nodes read and raises `initiateAttack`, and tells the Lua host the attack began. A click with a weapon that does not swing in melee (a
/// gun, a thrown item: their presses are other tasks) starts nothing.
/// The hit list of PA12 decides the kind (a miss when it is empty and the target is not on the floor, the spear's overhead from far), the floor swing, the
/// shove and the swing from behind. The shove key, and a click with the hands empty, make a shove, a stomp at a zombie on the floor within 0.6 tiles.
pub fn start_melee_swings(
	accepted: In<AttackPresses>,
	items: Option<Res<ItemStore>>,
	config: Res<CombatConfig>,
	(options, time, seed, bare_hands): (
		Res<SimOptions>,
		Res<Time>,
		Res<WorldSeedNumber>,
		Res<BareHandsWeapon>,
	),
	mut reports: ResMut<AttackReports>,
	mut players: Query<PlayerParts<'_>>,
	mut targets: Query<(Entity, &Position, &Facing, &MeleeTarget)>,
) {
	let Some(items) = items else {
		return;
	};
	let world = Resources {
		items: &items,
		config: &config,
		options: &options,
		bare_hands: bare_hands.0,
		seed: seed.phase_seed(time.ticks(), SimStage::Animation) ^ PRESS_STREAM_TAG,
	};
	let in_the_world: Vec<WorldTarget> = targets
		.iter()
		.map(|(entity, place, facing, info)| WorldTarget {
			entity,
			place: *place,
			facing: *facing,
			info: *info,
		})
		.collect();
	for &AcceptedPress {
		player,
		key,
	} in &accepted.0
	{
		let mut view = players.view();
		let Some((_, place, facing, inventory, skills, moodles, injuries, traits, aiming, variables)) =
			view.get_mut(player)
		else {
			continue;
		};
		let hands = HandsHeld::of_inventory(world.items, inventory.container);
		let fighter = Fighter {
			skills,
			moodles,
			inventory: *inventory,
		};
		let aim = Aim {
			place,
			facing,
			targets: &in_the_world,
		};
		let press = Press {
			player,
			key,
			aiming: aiming.0,
		};
		let Some(swing) =
			roll_swing(&world, &press, hands, &fighter, (injuries, traits), &aim, variables)
		else {
			continue;
		};
		swing.write_to(variables);
		reports.0.push(AttackReport::Started {
			player,
			bare_hands: swing.shove,
		});
	}
}

/// Where the swinger stands and looks, and the characters around it.
struct Aim<'a> {
	place: &'a Position,
	facing: &'a Facing,
	targets: &'a [WorldTarget],
}

/// The press being rolled: who pressed which key, and whether the aim input was held.
struct Press {
	player: Entity,
	key: PressedKey,
	aiming: bool,
}

/// The draws of the press: the kind, the critical roll, the swing speed and the variation. `None` for a click with a weapon that does not swing in melee (a
/// gun, a thrown item: their presses are other tasks).
fn roll_swing(
	world: &Resources<'_>,
	press: &Press,
	hands: HandsHeld,
	fighter: &Fighter<'_>,
	(injuries, traits): (Option<&Injuries>, Option<&KnownTraits>),
	aim: &Aim<'_>,
	variables: &AnimationVariables,
) -> Option<SwingVariables> {
	let weapon_type = variables.text(WEAPON_VARIABLE);
	let family = SwingFamily::of_weapon_type(&weapon_type);
	let shoves_with_bare_hands = press.key == PressedKey::Shove || weapon_type.is_empty();
	if family.is_none() && !shoves_with_bare_hands {
		return None;
	}
	let mut rng = WorldRng::for_stream(world.seed, press.player.to_bits().get());
	if shoves_with_bare_hands {
		let combat_speed = combat_speed(world, hands, fighter, injuries, traits, rng.unit_f64() as f32);
		let variation = attack_variation(rng.unit_f64(), rng.unit_f64());
		let draws = ShoveDraws {
			combat_speed,
			variation,
			critical_draw: rng.below(PERCENT),
		};
		return Some(bare_hands_shove(world, press, hands, (fighter, aim), draws));
	}
	let setup = setup_of_press(world, hands, fighter, aim);
	let kind = match family {
		Some(family) => choose_attack_kind(family, &setup.press_targets(), &mut rng),
		None => AttackKind::Miss,
	};
	let from_behind = from_behind_the_first_target(&setup, aim);
	let crowded_close_range = setup.list.close_range && chasing_the_player(aim.targets) > 1;
	let shove = setup.list.shoves || crowded_close_range;
	if shove {
		let combat_speed = combat_speed(world, hands, fighter, injuries, traits, rng.unit_f64() as f32);
		let variation = attack_variation(rng.unit_f64(), rng.unit_f64());
		let draws = ShoveDraws {
			combat_speed,
			variation,
			critical_draw: rng.below(PERCENT),
		};
		return Some(bare_hands_shove(world, press, hands, (fighter, aim), draws));
	}
	let close_kill = setup.list.close_range;
	let critical = if close_kill {
		always_critical(from_behind) || rng.below(PERCENT) < KNIFE_CLOSE_KILL_FRONT_CHANCE_PERCENT
	} else {
		// a swing at nothing is never critical (weapon-melee PB4: 0 of 185 in the stock); the draw is still taken
		let rolled = family != Some(SwingFamily::Knife) && rolls_a_critical(world, fighter, &mut rng, from_behind);
		rolled && kind != AttackKind::Miss
	};
	let combat_speed = combat_speed(world, hands, fighter, injuries, traits, rng.unit_f64() as f32);
	let variation = attack_variation(rng.unit_f64(), rng.unit_f64());
	Some(SwingVariables {
		kind,
		critical,
		on_floor: setup.list.on_the_floor,
		from_behind: from_behind.is_some(),
		shove,
		stomp: false,
		shove_aiming: shove,
		combat_speed: if critical {
			combat_speed * CRITICAL_SPEED_FACTOR
		} else {
			combat_speed
		},
		variation,
	})
}

/// The draws of a shove's press: the swing speed, the variation and the critical (a whole percent, 0 to 99).
struct ShoveDraws {
	combat_speed: f32,
	variation: f32,
	critical_draw: u64,
}

/// What the press of a shove found in front of the player.
struct ShoveFront {
	/// The shove is a stomp at a zombie on the floor (PA3 2).
	stomp: bool,
	/// The first character the shove or stomp reaches has its back turned and no target of its own.
	unaware_from_behind: bool,
}

/// PA3 2: a shove with the bare hands is a stomp when the nearest lying zombie is within the stomp distance of the way it lies and no standing one is in reach.
fn shove_front(
	world: &Resources<'_>,
	hands: HandsHeld,
	aim: &Aim<'_>,
) -> ShoveFront {
	let Some(bare_hands) = world.bare_hands else {
		return ShoveFront {
			stomp: false,
			unaware_from_behind: false,
		};
	};
	let setup = shove_setup(&bare_hands, hands, (world.items, world.options.multi_hit_zombies), aim);
	let swinger = swinger_at(aim.place, aim.facing);
	let stomped = stomped_target(&swinger, &setup.shape, &setup.candidates);
	let first = stomped.or_else(|| shoved_targets(&swinger, &setup.shape, &setup.candidates).first().copied());
	ShoveFront {
		stomp: stomped.is_some(),
		unaware_from_behind: first.is_some_and(|reached| {
			let target = &aim.targets[reached.candidate];
			!target.info.has_target && strikes_from_behind(aim.place, target)
		}),
	}
}

/// PA14: the shove's critical roll at the press, which is the knock-down, and the 1.1 times faster swing of a critical. The shove's own kind is the unarmed one,
/// which has no node choice: it is drawn as a miss.
fn bare_hands_shove(
	world: &Resources<'_>,
	press: &Press,
	hands: HandsHeld,
	(fighter, aim): (&Fighter<'_>, &Aim<'_>),
	draws: ShoveDraws,
) -> SwingVariables {
	let front = shove_front(world, hands, aim);
	let weapon_in_hands = [hands.primary, hands.secondary]
		.into_iter()
		.flatten()
		.any(|held| world.items.item(held).weapon().is_some());
	let level_of = |moodle| fighter.moodles.level(moodle);
	let chance = shove_critical_chance(
		&ShoveCriticalInputs {
			strength_level: fighter.skills.level(Perk::Strength),
			endurance_level: level_of(MoodleType::Endurance),
			heavy_load_level: level_of(MoodleType::HeavyLoad),
			panic_level: level_of(MoodleType::Panic),
			unaware_target_from_behind_with_empty_hands: front.unaware_from_behind && !weapon_in_hands,
		},
		world.config,
	);
	let critical = (draws.critical_draw as f32) < chance;
	SwingVariables {
		kind: AttackKind::Miss,
		critical,
		on_floor: false,
		from_behind: false,
		shove: true,
		stomp: front.stomp,
		shove_aiming: press.aiming,
		combat_speed: if critical {
			draws.combat_speed * CRITICAL_SPEED_FACTOR
		} else {
			draws.combat_speed
		},
		variation: draws.variation,
	}
}

/// PA13: the shape the bare hands shove with, and the characters around, for a swinger who holds a weapon or not.
fn shove_setup(
	bare_hands: &WeaponScript,
	hands: HandsHeld,
	(items, multi_hit_zombies): (&ItemStore, bool),
	aim: &Aim<'_>,
) -> SwingSetup {
	let weapon_in_hands = [hands.primary, hands.secondary]
		.into_iter()
		.flatten()
		.any(|held| items.item(held).weapon().is_some());
	SwingSetup::with_shape(shove_shape(bare_hands, weapon_in_hands, multi_hit_zombies), aim.targets)
}

/// PA3 3: how many zombies have a target (chase the player).
fn chasing_the_player(targets: &[WorldTarget]) -> usize {
	targets.iter().filter(|target| target.info.has_target).count()
}

/// PA14: a close kill from behind at a zombie that has no target is always critical (measured: 400 of 400).
fn always_critical(from_behind: Option<&WorldTarget>) -> bool {
	from_behind.is_some_and(|target| !target.info.has_target)
}

/// PA12: the hit list of the press with the weapon in the primary hand; none for bare hands.
fn setup_of_press(
	world: &Resources<'_>,
	hands: HandsHeld,
	fighter: &Fighter<'_>,
	aim: &Aim<'_>,
) -> SwingSetup {
	let script = hands.primary.and_then(|held| world.items.item(held).weapon().map(|w| w.script));
	let Some(script) = script else {
		return SwingSetup::empty();
	};
	let perk_level = modifier_perk_level(
		script.skill,
		fighter.skills.level(perk_of_weapon_skill(script.skill)),
	);
	SwingSetup::make(
		aim.place,
		aim.facing,
		&script,
		perk_level,
		world.options.multi_hit_zombies,
		aim.targets,
	)
}

/// PA15: the first target of a swing that is not at the floor, when it is struck from behind: the target's state tells the critical roll if it has a
/// target of its own.
fn from_behind_the_first_target<'a>(
	setup: &SwingSetup,
	aim: &'a Aim<'_>,
) -> Option<&'a WorldTarget> {
	if setup.list.on_the_floor {
		return None;
	}
	setup
		.first_target(aim.targets)
		.filter(|target| strikes_from_behind(aim.place, target))
}

/// A critical roll is a draw of 0 to 99 below a chance in percent.
const PERCENT: u64 = 100;

/// PA14: a critical happens when a draw of 0 to 99 is below the weapon's chance plus an addition: 30 for a swing from behind at a zombie that has no
/// target, 5 for every other. No weapon, no critical.
fn rolls_a_critical(
	world: &Resources<'_>,
	fighter: &Fighter<'_>,
	rng: &mut WorldRng,
	from_behind: Option<&WorldTarget>,
) -> bool {
	let target = AttackTarget {
		distance_tiles: 0.0,
	};
	let Ok(chance) = critical_chance(world.items, world.config, world.options, fighter, target)
	else {
		return false;
	};
	let unaware_target = from_behind.is_some_and(|target| !target.info.has_target);
	let addition = world.config.get_f32(if unaware_target {
		CombatKey::AdditionalCriticalHitChanceFromBehind
	} else {
		CombatKey::AdditionalCriticalHitChanceDefault
	});
	let total = chance as f32 + addition;
	(rng.below(PERCENT) as f32) < total
}

/// S1 to S4: the swing speed of the press, from the weapon, the character's levels and moodles, the injuries of the right arm.
fn combat_speed(
	world: &Resources<'_>,
	hands: HandsHeld,
	fighter: &Fighter<'_>,
	injuries: Option<&Injuries>,
	traits: Option<&KnownTraits>,
	draw: f32,
) -> f32 {
	let script = hands.primary.and_then(|held| world.items.item(held).weapon().map(|w| w.script));
	let weapon_level = held_weapon_level(world.items, fighter).unwrap_or(0);
	let level_of = |moodle| fighter.moodles.level(moodle);
	let inputs = SwingSpeedInputs {
		base_speed: script.map_or(1.0, |script| script.base_speed),
		axe: script.is_some_and(|script| script.skill == WeaponSkill::Axe),
		axeman: traits.is_some_and(|traits| traits.has(AXEMAN_TRAIT)),
		two_handed_in_one_hand: script.is_some_and(|script| script.two_handed)
			&& !hands.in_both_hands(),
		weapon_level,
		fitness_level: fighter.skills.level(Perk::Fitness),
		endurance_level: level_of(MoodleType::Endurance),
		heavy_load_level: level_of(MoodleType::HeavyLoad),
		heavy_swing: script.is_some_and(|script| script.swing == SwingKind::Heavy),
	};
	let arm = injuries.map(arm_slowing).unwrap_or_default();
	swing_speed(&inputs, arm, clothing_factor([]), draw)
}
