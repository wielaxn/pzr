//! Animation stage, after the nodes' events fired: a swing, a shove or a stomp that reached its collision moment pays its endurance, decides who it hits, rolls
//! the damage of each hit, makes the noise and tells the zombies and the Lua (spec player-combat PA12, PA16, PA18, PA20; weapon-melee WM3, WM6 to WM9, WM10,
//! WM15, WM16).

use pz_actors::combat::hit_events::{HitPartDraws, damage_of_character_hit, hit_event_part};
use pz_actors::combat::hit_list::Reached;
use pz_actors::combat::close_kill::knife_stays_in_zombie;
use pz_actors::combat::stomp_foot::{FootWound, Footwear, StompFoot, roll_stomp_foot};
use pz_actors::combat::hit_noise::{
	FOLLOW_UP_ONE_IN, HitNoiseKind, LOUD_ONE_IN, WEAPON_HIT_SOUND_RADIUS, WEAPON_HIT_SOUND_VOLUME, hit_noises,
};
use pz_actors::combat::shove::{
	StompBone, StompInputs, bone_damage_factor, shove_hit_cost, shove_shape, shove_swing_cost, shoved_targets, stomp_damage_number,
	stomp_strike,
};
use pz_actors::combat::hit_on_zombie::{
	HitKind, HitWeapon, ZombieHit, health_after, hit_zombie, zombie_faces_attacker,
};
use pz_actors::combat::maintenance_xp::{MaintenanceDraws, MaintenanceInputs, maintenance_experience};
use pz_actors::combat::melee_damage::distance_factor;
use pz_actors::combat::object_blows::{
	door_blow_takes_the_extra, door_exertion, sharpened_script_damage, tree_health_fall,
};
use pz_actors::combat::swing_costs::{CostInputs, HitShare, hit_cost, swing_cost};
use pz_actors::combat::zombie_armour::{Armour, ArmourRules};
use pz_actors::combat::swing_roll::{
	RollInputs, SwingMultipliers, arm_pain_total, damage_multiplier, fatigue_modifier,
	modifier_perk_level, roll_damage, sharpened_maximum, sharpness_share, weight_trait_reduction,
};
use pz_actors::combat::weapon_skills::{perk_of_weapon_skill, weapon_level};
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::held_hands::HandsHeld;
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::logic::perks::Perk;
use pz_actors::logic::stats::{BodyStats, Stat};
use pz_actors::placement::{Facing, Position};
use pz_actors::{
	AttachedItems, AttackReport, AttackReports, BareHandsWeapon, CombatConfig, HitReport, Inventory, MeleeTarget,
	NoiseMade, NoisesMade, SimOptions, Skills, WeaponHits, ZombieClothes,
};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{Commands, In, Query, Res, ResMut, Time};
use pz_world::ecs::components::{PlacedAt, Thumpable};
use pz_world::ecs::resources::object_health::ObjectDamageRequests;
use pz_world::{SquarePos, Terrain};
use pz_items::inventory::{ContainerId, Hand, ItemId, ItemStore};
use pz_items::weapon::{SwingKind, WeaponScript, WeaponSkill};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::handoffs::SwingMoments;
use crate::logic::melee_press::{CRITICAL_HIT, DO_SHOVE, DO_STOMP};
use crate::logic::swing_objects::{
	BuiltAt, ObjectOutcome, WeaponBlow, Wielder, objects_reached, strike_objects,
};
use crate::logic::swing_setup::{SwingSetup, WorldTarget, swinger_at};

/// Keeps the draws of the hits apart from the other streams of the Animation stage.
const HIT_STREAM_TAG: u64 = 0x4849_5453;
/// Keeps the draws of the part the hit event names apart from the draws of the damage.
const PART_STREAM_TAG: u64 = 0x5041_5254;
/// Keeps the draws of the Maintenance experience apart from the draws of the damage.
const MAINTENANCE_STREAM_TAG: u64 = 0x4d41_494e;
/// Keeps the draws of the part the armour is read at apart from the draws of the damage and of the part the event names.
const ARMOUR_STREAM_TAG: u64 = 0x4152_4d52;
/// The body location of shoes: the stomping power of what is worn there counts in a stomp.
const SHOES_LOCATION: &str = "base:shoes";
/// The asthmatic trait, which makes a swing cost more endurance.
const ASTHMATIC_TRAIT: &str = "base:asthmatic";
/// Keeps the draws of the stomper's foot apart from the other streams of the Animation stage.
const FOOT_STREAM_TAG: u64 = 0x464f_4f54;
/// Keeps the draws of the door's rare second damage apart from the other streams of the Animation stage.
const OBJECT_STREAM_TAG: u64 = 0x4f42_4a45;
/// The Axeman trait, whose blows on a tree are half as strong again with an axe.
const AXEMAN_TRAIT: &str = "base:axeman";
/// The Jogger trait, whose door blows cost less endurance.
const JOGGER_TRAIT: &str = "base:jogger";
/// WM12: the radius of the noise each object a swing strikes makes at its square.
const OBJECT_NOISE_RADIUS: u32 = 20;
/// The multiplier of an update's length the door exertion is paid with (1 at normal speed).
const NORMAL_UPDATE_MULTIPLIER: f32 = 1.0;

type AttackerParts<'a> = (
	Entity,
	&'a Position,
	&'a Facing,
	&'a Inventory,
	&'a Skills,
	&'a Moodles,
	Option<&'a mut Injuries>,
	Option<&'a KnownTraits>,
	&'a mut BodyStats,
	&'a AnimationVariables,
);

/// What the rules of the swing need of the world, in one place.
struct Resources<'a> {
	items: &'a ItemStore,
	config: &'a CombatConfig,
	options: &'a SimOptions,
	/// The bare-hands weapon of the item scripts, when the game has them.
	bare_hands: Option<WeaponScript>,
	seed: u64,
	/// The sandbox factor and greatest defense of the zombies' armour.
	armour_rules: ArmourRules,
	/// The armour a target wears; a target with no clothes has none.
	armour_of: &'a dyn Fn(Entity) -> Option<Armour>,
}

/// The swinger as the rules read it.
struct Swinger<'a> {
	entity: Entity,
	container: ContainerId,
	place: &'a Position,
	facing: &'a Facing,
	skills: &'a Skills,
	moodles: &'a Moodles,
	injuries: Option<&'a Injuries>,
	traits: Option<&'a KnownTraits>,
	hands: HandsHeld,
}

/// The weapon in the primary hand and what the rules read of it.
struct Held {
	script: WeaponScript,
	weight: f32,
	sharpness: Option<f32>,
	in_both_hands: bool,
	/// The perk level of WI7.
	perk_level: u8,
}

/// For each attack at its collision moment: the endurance of the swing is paid, even when nothing is hit; each target the list holds takes a hit, posted for the
/// zombies with the damage number, the distance factor and the multipliers of a critical or floor swing, makes its noise and its experience report, and costs
/// endurance by the damage it did. A shove hits the standing characters in the bare hands' reach with its damage ignored, a stomp the lying one in front.
pub fn resolve_melee_swings(
	moments: In<SwingMoments>,
	mut items: Option<ResMut<ItemStore>>,
	(config, options, time, seed, bare_hands): (
		Res<CombatConfig>,
		Res<SimOptions>,
		Res<Time>,
		Res<WorldSeedNumber>,
		Res<BareHandsWeapon>,
	),
	(mut hits, mut noises, mut reports): (
		ResMut<WeaponHits>,
		ResMut<NoisesMade>,
		ResMut<AttackReports>,
	),
	mut attackers: Query<AttackerParts<'_>>,
	mut targets: Query<(Entity, &Position, &Facing, &MeleeTarget)>,
	(mut clothed, mut stuck): (Query<&ZombieClothes>, Query<&mut AttachedItems>),
	(terrain, mut object_damage, mut built, mut commands): (
		Option<Res<Terrain>>,
		Option<ResMut<ObjectDamageRequests>>,
		Query<(Entity, &PlacedAt, &mut Thumpable)>,
		Commands,
	),
) {
	let Some(items) = items.as_deref_mut() else {
		return;
	};
	if moments.0.is_empty() {
		return;
	}
	let mut after_the_loop = AfterTheLoop::default();
	let clothes = clothed.view();
	let armour_of = |target: Entity| clothes.get(target).map(|worn| worn.armour.clone());
	let world = Resources {
		items: &*items,
		config: &config,
		options: &options,
		bare_hands: bare_hands.0,
		seed: seed.phase_seed(time.ticks(), SimStage::Animation) ^ HIT_STREAM_TAG,
		armour_rules: options.zombie_armour,
		armour_of: &armour_of,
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
	for &player in &moments.0 {
		let mut view = attackers.view();
		let Some((
			_,
			place,
			facing,
			inventory,
			skills,
			moodles,
			injuries,
			traits,
			stats,
			variables,
		)) = view.get_mut(player)
		else {
			continue;
		};
		let swinger = Swinger {
			entity: player,
			container: inventory.container,
			place,
			facing,
			skills,
			moodles,
			injuries: injuries.as_deref(),
			traits,
			hands: HandsHeld::of_inventory(world.items, inventory.container),
		};
		let Some(mut outcome) = resolve_attack(&world, &swinger, variables, &in_the_world) else {
			reports.0.push(AttackReport::HitPoint {
				player,
				hit_count: 0,
				bare_hands: variables.flag(DO_SHOVE),
			});
			continue;
		};
		if let Some(swing) = outcome.object_swing.take() {
			let places: Vec<BuiltAt> = built
				.iter()
				.map(|(entity, at, _)| BuiltAt {
					entity,
					square: at.0,
				})
				.collect();
			let objects = strike_world_objects(&world, terrain.as_deref(), &swinger, &swing, &places);
			outcome.endurance_cost += door_exertion_of(&swinger, objects.doors_hit);
			apply_object_outcome(
				player,
				&objects,
				(&mut built, &mut commands, object_damage.as_deref_mut()),
				&mut outcome,
			);
		}
		stats.remove(Stat::Endurance, f64::from(outcome.endurance_cost));
		hits.0.extend(outcome.hits);
		noises.0.extend(outcome.noises);
		reports.0.extend(outcome.reports);
		if let Some((zombie, knife)) = outcome.knife_left_in {
			after_the_loop.knives.push((swinger.container, zombie, knife));
		}
		if let Some(foot) = outcome.stomp_foot.take() {
			if let Some(injuries) = injuries {
				wound_right_foot(injuries, foot.foot.wound);
			}
			after_the_loop.worn_shoes.extend(foot.shoes.filter(|_| foot.foot.shoes_lose_a_point));
		}
	}
	after_the_loop.apply(items, &mut stuck, &mut commands);
}

/// What the loop leaves for after it, because it reads the item store while it runs: the shoes a stomp wore a point off and the knives left in zombies.
#[derive(Default)]
struct AfterTheLoop {
	worn_shoes: Vec<ItemId>,
	/// The container of the killer, the zombie and the knife.
	knives: Vec<(ContainerId, Entity, ItemId)>,
}

impl AfterTheLoop {
	fn apply(
		self,
		items: &mut ItemStore,
		stuck: &mut Query<&mut AttachedItems>,
		commands: &mut Commands,
	) {
		for shoes in self.worn_shoes {
			let condition = items.item_mut(shoes).condition_mut();
			condition.set_current(condition.current() - 1);
		}
		let mut view = stuck.view();
		for (killer, zombie, knife) in self.knives {
			items.set_hand(killer, Hand::Primary, None);
			items.set_hand(killer, Hand::Secondary, None);
			items.remove_item(knife);
			match view.get_mut(zombie) {
				Some(attached) => attached.0.push(knife),
				None => commands.insert_one(zombie, AttachedItems(vec![knife])),
			}
		}
	}
}

/// PA24: what a stomp's wound takes from the stomper's right foot: pain added and health lost.
fn wound_right_foot(injuries: &mut Injuries, wound: Option<FootWound>) {
	let Some(wound) = wound else {
		return;
	};
	let foot = injuries.part_mut(BodyPart::FootRight);
	foot.additional_pain += wound.added_pain;
	foot.health = (foot.health - wound.health_lowered).max(0.0);
}

/// What one swing did.
struct Outcome {
	endurance_cost: f32,
	hits: Vec<HitReport>,
	noises: Vec<NoiseMade>,
	reports: Vec<AttackReport>,
	/// The swing tries the objects round the swinger once it has dealt with the characters (a swing that is not at the floor): where it faces and what its blow does.
	object_swing: Option<ObjectSwing>,
	/// A stomp's effect on the stomper's foot and shoes.
	stomp_foot: Option<StompFootOutcome>,
	/// The zombie a knife was left in by a close kill, and the knife.
	knife_left_in: Option<(Entity, ItemId)>,
}

/// What a stomp did to the stomper: the roll and the shoes it concerns.
struct StompFootOutcome {
	foot: StompFoot,
	/// The shoes worn on the foot, none with bare feet.
	shoes: Option<ItemId>,
}

/// The facing and the blow of a swing that tries objects.
struct ObjectSwing {
	facing: f64,
	blow: WeaponBlow,
}

/// The attack the press made, resolved at its collision moment: a stomp, a shove or a swing; none when the weapon is not a melee weapon the swing can use (or
/// the game has no bare-hands script for a shove).
fn resolve_attack(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	variables: &AnimationVariables,
	in_the_world: &[WorldTarget],
) -> Option<Outcome> {
	if variables.flag(DO_SHOVE) {
		let bare_hands = bare_hands_held(world.bare_hands?);
		let critical = variables.flag(CRITICAL_HIT);
		let strike = if variables.flag(DO_STOMP) {
			Strike::Stomp {
				bone: StompBone::Spine,
				critical,
			}
		} else {
			Strike::Shove {
				critical,
			}
		};
		return Some(resolve_shove(world, swinger, &bare_hands, strike, in_the_world));
	}
	let held = held_weapon(world, swinger)?;
	let critical = variables.flag(CRITICAL_HIT);
	Some(resolve_swing(world, swinger, &held, critical, in_the_world))
}

/// The primary hand's melee weapon, or `None` for bare hands, a gun or a thrown item (their attacks are other tasks).
fn held_weapon(world: &Resources<'_>, swinger: &Swinger<'_>) -> Option<Held> {
	let item = world.items.item(swinger.hands.primary?);
	let weapon = item.weapon()?;
	if weapon.script.ranged {
		return None;
	}
	let skill_level = swinger
		.skills
		.level(perk_of_weapon_skill(weapon.script.skill));
	Some(Held {
		script: weapon.script,
		weight: item.weight(),
		sharpness: weapon.wear().sharpness(),
		in_both_hands: swinger.hands.in_both_hands(),
		perk_level: modifier_perk_level(weapon.script.skill, skill_level),
	})
}

/// The bare hands as the weapon of a shove or a stomp: they have no perk, no edge and no second hand (PA3, WE9).
fn bare_hands_held(script: WeaponScript) -> Held {
	Held {
		script,
		weight: script.script_weight,
		sharpness: None,
		in_both_hands: false,
		perk_level: 0,
	}
}

/// How a hit is made: a swing of the weapon in the hands (critical or not), a shove (its damage ignored) or a stomp at a lying zombie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Strike {
	Swing { critical: bool },
	/// The key or click that pushes the zombie back; a critical knocks it down.
	Shove { critical: bool },
	/// A shove at a zombie on the floor; the bone the foot touches changes the number.
	Stomp { bone: StompBone, critical: bool },
}

impl Strike {
	fn is_swing(self) -> bool {
		matches!(self, Strike::Swing { .. })
	}

	fn is_shove(self) -> bool {
		matches!(self, Strike::Shove { .. })
	}

	fn is_stomp(self) -> bool {
		matches!(self, Strike::Stomp { .. })
	}

	/// The critical roll of the press, for a swing, a shove or a stomp.
	fn critical(self) -> bool {
		match self {
			Strike::Swing { critical } | Strike::Shove { critical } | Strike::Stomp { critical, .. } => critical,
		}
	}
}

fn resolve_swing(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	held: &Held,
	critical: bool,
	in_the_world: &[WorldTarget],
) -> Outcome {
	let setup = SwingSetup::make(
		swinger.place,
		swinger.facing,
		&held.script,
		held.perk_level,
		world.options.multi_hit_zombies,
		in_the_world,
	);
	let reached = setup.list.targets.clone();
	let strike = Strike::Swing { critical };
	let floor_swing = setup.list.on_the_floor;
	let mut outcome = resolve_hits(world, swinger, held, (strike, floor_swing), &reached, in_the_world);
	outcome.object_swing = (!floor_swing).then(|| ObjectSwing {
		facing: swinger.facing.0,
		blow: weapon_blow(swinger, held),
	});
	outcome
}

/// WM12a, WM13: what the weapon in the hands takes from a door and from a tree.
fn weapon_blow(
	swinger: &Swinger<'_>,
	held: &Held,
) -> WeaponBlow {
	let share = sharpness_share(held.sharpness);
	let axeman = swinger.traits.is_some_and(|traits| traits.has(AXEMAN_TRAIT));
	WeaponBlow {
		door_damage: sharpened_script_damage(held.script.door_damage, share),
		tree_fall: tree_health_fall(held.script.tree_damage, share, axeman && held.script.lists_axe),
	}
}

/// WM12 to WM14: the objects the swing reaches and what its blows do to them. The draws of the doors' rare damage are the swing's own stream.
// pzr:dev D1588 a swing at objects does not wear the weapon, the sharpness stays and the tree's wear check is not made: weapon wear is its own task (WPN-11)
fn strike_world_objects(
	world: &Resources<'_>,
	terrain: Option<&Terrain>,
	swinger: &Swinger<'_>,
	swing: &ObjectSwing,
	built: &[BuiltAt],
) -> ObjectOutcome {
	let Some(terrain) = terrain else {
		return ObjectOutcome::default();
	};
	let (x, y, level) = swinger.place.square();
	let standing = SquarePos::new(x, y, level);
	let reached = objects_reached(&*terrain.view(), standing, swing.facing, built);
	let mut rng = WorldRng::for_stream(world.seed ^ OBJECT_STREAM_TAG, swinger.entity.to_bits().get());
	let extra_draws: Vec<bool> = reached.iter().map(|_| door_blow_takes_the_extra(&mut rng)).collect();
	let wielder = Wielder {
		strength_level: swinger.skills.level(Perk::Strength),
	};
	strike_objects(&reached, swing.blow, wielder, &extra_draws)
}

/// WM12a: the endurance the doors the swing struck cost the wielder, beyond the swing's own cost.
fn door_exertion_of(
	swinger: &Swinger<'_>,
	doors_hit: usize,
) -> f32 {
	let jogger = swinger.traits.is_some_and(|traits| traits.has(JOGGER_TRAIT));
	let fitness = swinger.skills.level(Perk::Fitness);
	door_exertion(fitness, NORMAL_UPDATE_MULTIPLIER, jogger) * doors_hit as f32
}

/// Hands the damage to the world, the blows to the built objects, and the noises and the reports of the objects to the swing's outcome.
fn apply_object_outcome(
	player: Entity,
	objects: &ObjectOutcome,
	(built, commands, damage): (
		&mut Query<(Entity, &PlacedAt, &mut Thumpable)>,
		&mut Commands,
		Option<&mut ObjectDamageRequests>,
	),
	outcome: &mut Outcome,
) {
	if let Some(requests) = damage {
		requests.0.extend(objects.damage.iter().copied());
	}
	let mut broken_at = Vec::new();
	let mut view = built.view();
	for &(entity, damage) in &objects.built {
		let Some((_, at, thumpable)) = view.get_mut(entity) else {
			continue;
		};
		thumpable.health -= damage;
		if thumpable.health <= 0 {
			commands.despawn(entity);
			broken_at.push(at.0);
		}
	}
	// WM12d: a blow makes the noise and a built object that breaks makes it again
	let heard_at = objects.noisy_squares.iter().chain(&broken_at);
	outcome.noises.extend(heard_at.map(|square| NoiseMade {
		x: square.x,
		y: square.y,
		level: square.z,
		radius: OBJECT_NOISE_RADIUS,
		volume: OBJECT_NOISE_RADIUS,
	}));
	outcome.reports.extend(objects.struck.iter().map(|&object| AttackReport::ObjectStruck {
		player,
		object,
	}));
	if objects.only_trees {
		outcome.reports.push(AttackReport::TreesStruck {
			player,
		});
	}
}

/// A shove (PA3, PA12, PA13): the standing characters in the bare hands' reach and cone, nearest first, at most three with a weapon in the hands and one
/// without; a stomp: the lying one in front.
fn resolve_shove(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	bare_hands: &Held,
	strike: Strike,
	in_the_world: &[WorldTarget],
) -> Outcome {
	let weapon_in_hands = [swinger.hands.primary, swinger.hands.secondary]
		.into_iter()
		.flatten()
		.any(|held| world.items.item(held).weapon().is_some());
	let setup = SwingSetup::with_shape(
		shove_shape(&bare_hands.script, weapon_in_hands, world.options.multi_hit_zombies),
		in_the_world,
	);
	let place = swinger_at(swinger.place, swinger.facing);
	let (strike, reached) = match strike {
		Strike::Stomp { critical, .. } => match stomp_strike(&place, &setup.shape, &setup.candidates) {
			Some(stomp) => (
				Strike::Stomp {
					bone: stomp.bone,
					critical,
				},
				vec![stomp.reached],
			),
			None => (strike, Vec::new()),
		},
		_ => (strike, shoved_targets(&place, &setup.shape, &setup.candidates)),
	};
	let mut outcome = resolve_hits(world, swinger, bare_hands, (strike, false), &reached, in_the_world);
	if strike.is_stomp() {
		outcome.stomp_foot = Some(stomp_foot_of(world, swinger));
	}
	outcome
}

/// PA24: the roll of what the stomp did to the stomper's foot and shoes. Its draws are the stomper's own stream.
// pzr:dev D1585 a stomp's foot roll is made at its collision moment even when the foot touches nothing, and the foot's muscle strain (0.21 pain at Strength 0) and the spiked armour's wound are not made
fn stomp_foot_of(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
) -> StompFootOutcome {
	let shoes = world.items.worn_at(swinger.container, SHOES_LOCATION);
	let footwear = shoes.map_or(Footwear::Barefoot, |shoes| Footwear::Shod {
		condition_lower_chance_one_in: world.items.item(shoes).condition().lower_chance_one_in(),
	});
	let mut rng = WorldRng::for_stream(world.seed ^ FOOT_STREAM_TAG, swinger.entity.to_bits().get());
	StompFootOutcome {
		foot: roll_stomp_foot(footwear, &mut rng),
		shoes,
	}
}

/// The endurance of the attack, the hit of each target reached and the reports for the Lua: all of one target's reports, then the next target's.
fn resolve_hits(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	held: &Held,
	(strike, floor_swing): (Strike, bool),
	reached: &[Reached],
	in_the_world: &[WorldTarget],
) -> Outcome {
	let bare_hands = !strike.is_swing();
	let mut outcome = Outcome {
		endurance_cost: swing_endurance(world, swinger, held, strike),
		hits: Vec::new(),
		noises: Vec::new(),
		reports: vec![AttackReport::HitPoint {
			player: swinger.entity,
			hit_count: reached.len(),
			bare_hands,
		}],
		object_swing: None,
		stomp_foot: None,
		knife_left_in: None,
	};
	let mut rng = WorldRng::for_stream(world.seed, swinger.entity.to_bits().get());
	let mut part_rng =
		WorldRng::for_stream(world.seed ^ PART_STREAM_TAG, swinger.entity.to_bits().get());
	let mut maintenance_rng =
		WorldRng::for_stream(world.seed ^ MAINTENANCE_STREAM_TAG, swinger.entity.to_bits().get());
	let mut armour_rng =
		WorldRng::for_stream(world.seed ^ ARMOUR_STREAM_TAG, swinger.entity.to_bits().get());
	for (index, reached) in reached.iter().enumerate() {
		let target = &in_the_world[reached.candidate];
		let armour_factor = armour_factor_of(world, target.entity, armour_rng.unit_f64());
		let hit = hit_target(
			world,
			swinger,
			held,
			(strike, floor_swing),
			(index, reached, target, armour_factor),
			&mut rng,
		);
		let part = hit_event_part(strike.critical(), part_draws(&mut part_rng));
		let counter_after = target.info.recent_hits + u32::from(hit.adds_recent_hit);
		outcome.reports.push(AttackReport::ZombieHit {
			player: swinger.entity,
			zombie: target.entity,
			part,
			bare_hands,
		});
		outcome.reports.push(AttackReport::CharacterHit {
			player: swinger.entity,
			target: target.entity,
			damage: damage_of_character_hit(hit.report.damage_number, counter_after),
			bare_hands,
		});
		outcome.reports.push(AttackReport::Struck {
			player: swinger.entity,
			target: target.entity,
			damage_number: hit.report.damage_number,
			killed: hit.killed,
			trains_strength: held.script.knock_back_on_no_death,
			experience: !strike.is_shove(),
			maintenance: maintenance_of_hit(held, strike, &mut maintenance_rng),
			bare_hands,
		});
		outcome.endurance_cost += hit.endurance_cost;
		if let (true, Some(knife)) = (hit.knife_stays, swinger.hands.primary) {
			outcome.knife_left_in = Some((target.entity, knife));
		}
		outcome.hits.push(hit.report);
		outcome.noises.extend(hit.noises);
	}
	outcome
}

/// WM8: the factor the target's clothes multiply the roll by at a part drawn from the ten a hit lands on; a target with no clothes has none.
fn armour_factor_of(
	world: &Resources<'_>,
	target: Entity,
	part_draw: f64,
) -> f32 {
	(world.armour_of)(target)
		.map_or(1.0, |armour| armour.factor_of_hit(part_draw, &world.armour_rules))
}

fn part_draws(rng: &mut WorldRng) -> HitPartDraws {
	HitPartDraws {
		torso: rng.unit_f64(),
		head: rng.unit_f64(),
		critical_head: rng.unit_f64(),
	}
}

/// What one hit did.
struct HitOutcome {
	report: HitReport,
	adds_recent_hit: bool,
	/// The hit takes the rest of the target's health.
	killed: bool,
	endurance_cost: f32,
	noises: Vec<NoiseMade>,
	/// The close kill left the knife in the zombie.
	knife_stays: bool,
}

/// A knife's critical swing is a close kill (PA14: a knife's critical is cancelled unless the swing is a close kill).
fn is_close_kill(held: &Held, strike: Strike) -> bool {
	held.script.swing == SwingKind::Stab && matches!(strike, Strike::Swing { critical: true })
}

fn hit_target(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	held: &Held,
	(strike, floor_swing): (Strike, bool),
	(index, reached, target, armour_factor): (usize, &Reached, &WorldTarget, f32),
	rng: &mut WorldRng,
) -> HitOutcome {
	let strength_level = swinger.skills.level(Perk::Strength);
	let skill_level = swinger
		.skills
		.level(perk_of_weapon_skill(held.script.skill));
	let swing = strike.is_swing();
	let critical = strike.critical();
	let report = HitReport {
		zombie: target.entity,
		attacker: swinger.entity,
		weapon: hit_weapon(&held.script),
		weapon_level: if swing {
			weapon_level(held.script.skill, skill_level)
		} else {
			0
		},
		strength_level,
		// WM8, WM8a: the target's clothes multiply the roll after its terms, before the events and the hit call read it
		damage_number: damage_number_of(world, swinger, held, strike, index, rng) * armour_factor,
		delta: distance_factor(reached.distance as f32, held.script.max_range),
		// a swing's critical and floor multipliers, and a critical stomp's doubled health lost; a shove's damage is ignored
		damage_multiplier: if strike.is_shove() {
			1.0
		} else {
			damage_multiplier(&SwingMultipliers {
				critical,
				on_the_floor: floor_swing,
				weapon_critical: held.script.critical_multiplier * sharpness_share(held.sharpness),
			})
		},
		held_in_both_hands: held.in_both_hands,
		remote: false,
		ignore_damage: strike.is_shove(),
		knocks_down: critical && !strike.is_stomp(),
	};
	let result = damage_applied(&report, swinger, target);
	let close_kill = is_close_kill(held, strike);
	HitOutcome {
		adds_recent_hit: result.adds_recent_hit,
		killed: health_after(target.info.health, result.health_loss) <= 0.0,
		endurance_cost: hit_endurance(world, swinger, held, (result.damage_applied, report.damage_number, strike, close_kill)),
		noises: noises_of_hit(swinger, rng, noise_kind(strike, close_kill)),
		// pzr:dev D1573 the chance that the knife stays is the one of a zombie that is not attacking whatever the zombie does: the shorter chance of an attacking zombie (1 in 3 + 2 x (level + 1)) is not applied
		knife_stays: close_kill && knife_stays_in_zombie(skill_level, false, rng),
		report,
	}
}

/// WW8: the Maintenance experience the weapon check of one hit of a swing earns (none for a shove or a stomp).
fn maintenance_of_hit(
	held: &Held,
	strike: Strike,
	rng: &mut WorldRng,
) -> Option<f32> {
	if !strike.is_swing() {
		return None;
	}
	let draws = MaintenanceDraws {
		skip: rng.unit_f64(),
		award: rng.unit_f64(),
	};
	maintenance_experience(
		&MaintenanceInputs {
			condition_lower_chance_one_in: held.script.condition_lower_chance_one_in,
			no_maintenance_xp: held.script.no_maintenance_xp,
			two_handed_in_one_hand: held.script.two_handed && !held.in_both_hands,
		},
		draws,
	)
}

fn noise_kind(strike: Strike, close_kill: bool) -> HitNoiseKind {
	match strike {
		Strike::Stomp { .. } => HitNoiseKind::FloorShove,
		_ if close_kill => HitNoiseKind::CloseKill,
		_ => HitNoiseKind::Ordinary,
	}
}

fn hit_weapon(script: &WeaponScript) -> HitWeapon {
	HitWeapon {
		kind: HitKind::Melee,
		two_handed: script.two_handed,
		push_back: script.push_back,
		small_blade: script.skill == WeaponSkill::SmallBlade,
		axe: script.skill == WeaponSkill::Axe,
	}
}

/// WM6, WM7: the damage number of the target at place `index` of the list; a stomp's is its own (WM7 e).
fn damage_number_of(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	held: &Held,
	strike: Strike,
	index: usize,
	rng: &mut WorldRng,
) -> f32 {
	if let Strike::Stomp { bone, .. } = strike {
		return stomp_number(world, swinger, rng.unit_f64() as f32) * bone_damage_factor(bone, world.config);
	}
	// the roll of the bare hands' script like a swing's, the first target doubled: the stock's shove has no number of its own (1080 shoves)
	roll_of(swinger, held, index, rng)
}

/// WM7 (e): the number of a stomp, with the stomping power of the shoes worn.
fn stomp_number(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	draw: f32,
) -> f32 {
	stomp_damage_number(
		&StompInputs {
			strength_level: swinger.skills.level(Perk::Strength),
			shoe_stomp_power: shoe_stomp_power(world.items, swinger.container),
			endurance_level: swinger.moodles.level(MoodleType::Endurance),
			tired_level: swinger.moodles.level(MoodleType::Tired),
		},
		draw,
	)
}

/// The stomping power of the shoes the character wears, none with bare feet.
fn shoe_stomp_power(
	items: &ItemStore,
	container: ContainerId,
) -> Option<f32> {
	items
		.worn_at(container, SHOES_LOCATION)
		.map(|shoes| items.item(shoes).facts().stomp_power())
}

/// WM6, WM7: the damage number of the target at place `index` of the list.
fn roll_of(swinger: &Swinger<'_>, held: &Held, index: usize, rng: &mut WorldRng) -> f32 {
	let script = &held.script;
	let share = sharpness_share(held.sharpness);
	let inputs = RollInputs {
		min_damage: script.min_damage,
		max_damage: sharpened_maximum(script.min_damage, script.max_damage, share),
		two_handed_in_one_hand: script.two_handed && !held.in_both_hands,
		perk_level: held.perk_level,
		strength_level: swinger.skills.level(Perk::Strength),
		trait_factor: weight_trait_reduction(|name| {
			swinger.traits.is_some_and(|traits| traits.has(name))
		}),
		arm_pain: swinger.injuries.map_or(0.0, arm_pain_total),
		hit_index: index,
		panic_level: swinger.moodles.level(MoodleType::Panic),
		stress_level: swinger.moodles.level(MoodleType::Stress),
		endurance_level: swinger.moodles.level(MoodleType::Endurance),
		tired_level: swinger.moodles.level(MoodleType::Tired),
	};
	roll_damage(&inputs, rng.unit_f64() as f32)
}

/// The damage the zombie will take from the report: the attacker's side runs the same rule the zombies run, for its own endurance and experience.
fn damage_applied(
	report: &HitReport,
	swinger: &Swinger<'_>,
	target: &WorldTarget,
) -> pz_actors::combat::hit_on_zombie::HitResult {
	let direction = (swinger.place.y - target.place.y).atan2(swinger.place.x - target.place.x);
	hit_zombie(&ZombieHit {
		weapon: report.weapon,
		weapon_level: report.weapon_level,
		strength_level: report.strength_level,
		damage_number: report.damage_number,
		delta: report.delta,
		damage_multiplier: report.damage_multiplier,
		held_in_both_hands: report.held_in_both_hands,
		zombie_faces_attacker: zombie_faces_attacker(
			target.facing.0.to_degrees(),
			direction.to_degrees(),
		),
		recent_hits: target.info.recent_hits,
		remote: report.remote,
		ignore_damage: report.ignore_damage,
	})
}

fn cost_inputs(swinger: &Swinger<'_>, held: &Held) -> CostInputs {
	CostInputs {
		weight: held.weight,
		weapon_fatigue: fatigue_modifier(held.perk_level),
		character_fatigue: 1.0,
		endurance_mod: held.script.endurance_mod,
		two_handed_in_one_hand: held.script.two_handed && !held.in_both_hands,
		asthmatic: swinger
			.traits
			.is_some_and(|traits| traits.has(ASTHMATIC_TRAIT)),
	}
}

/// PA20 (1): paid at the collision moment even when nothing is hit; a weapon that does not use endurance costs none. A shove and a stomp pay the measured cost of
/// the bare hands.
fn swing_endurance(world: &Resources<'_>, swinger: &Swinger<'_>, held: &Held, strike: Strike) -> f32 {
	if !held.script.uses_endurance {
		return 0.0;
	}
	if strike.is_swing() {
		swing_cost(&cost_inputs(swinger, held), world.config)
	} else {
		shove_swing_cost()
	}
}

/// PA20 (2): paid for each character hit, by the share of the weapon's greatest damage the hit did, and a close kill a fifth. A shove and a stomp pay by the share
/// their damage number takes of the bare hands' greatest damage.
fn hit_endurance(
	world: &Resources<'_>,
	swinger: &Swinger<'_>,
	held: &Held,
	(applied, damage_number, strike, close_kill): (f32, f32, Strike, bool),
) -> f32 {
	if !held.script.uses_endurance {
		return 0.0;
	}
	if !strike.is_swing() {
		return shove_hit_cost(damage_number, held.script.max_damage, strike.is_stomp(), world.config);
	}
	let share = if close_kill {
		HitShare::CloseKill
	} else if applied > 0.0 {
		HitShare::Damage {
			applied,
			weapon_maximum: held.script.max_damage,
		}
	} else {
		HitShare::NoDamage
	};
	hit_cost(&cost_inputs(swinger, held), share, world.config)
}

/// PA18, N10: the noises of a melee hit on a character, made at the swinger's square: the hit's own (radius and volume the same number), then the sound the
/// weapon's hit makes.
fn noises_of_hit(swinger: &Swinger<'_>, rng: &mut WorldRng, kind: HitNoiseKind) -> Vec<NoiseMade> {
	let (x, y, level) = swinger.place.square();
	let follow_up = rng.below(FOLLOW_UP_ONE_IN);
	let loud = rng.below(LOUD_ONE_IN);
	let made = |radius, volume| NoiseMade {
		x,
		y,
		level,
		radius,
		volume,
	};
	let mut noises: Vec<NoiseMade> = hit_noises(kind, follow_up, loud)
		.into_iter()
		.map(|radius| made(radius, radius))
		.collect();
	noises.push(made(WEAPON_HIT_SOUND_RADIUS, WEAPON_HIT_SOUND_VOLUME));
	noises
}
