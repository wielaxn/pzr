//! Movement stage: the player's height after its move: on the floor or a stairs, carried up or down a level, falling and landing
//! (player-traversal TF1, TF2, TF3, TV23, TV24; player-locomotion PL-M4).

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::logic::perks::Perk;
use pz_actors::placement::Position;
use pz_actors::{Inventory, LocalPlayer, Skills};
use pz_collision::{floor_is_natural, floor_under};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, ResMut, Time};
use pz_items::inventory::ItemStore;
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::Terrain;

use crate::ecs::components::{Height, Locomotion};
use crate::ecs::handoffs::{FallReport, FallReports};
use crate::ecs::resources::hand_requests::{HandDropCause, HandRequest, HandRequests};
use crate::logic::fall::{landing_class, severity};
use crate::logic::landing_loss::{LandingInputs, landing_loss_request, weight_trait_factor};
use crate::logic::vertical::{FallEvent, vertical_step};
use crate::types::{Landing, LandingClass};

type HeightParts<'a> = (
	Entity,
	&'a mut Position,
	&'a mut Height,
	&'a Locomotion,
	Option<&'a Skills>,
	Option<&'a KnownTraits>,
	Option<&'a Inventory>,
	&'a LocalPlayer,
);

/// After the move of the update, the height of each player in a world: it stands on the highest floor or stairs surface under its place
/// (the position's level follows the height, so a stairs' top leads up to the level above and a stairwell's opening down onto the stairs),
/// starts to fall when the surface is further below, and falls under the acceleration until it lands. A player that vaults or climbs is not
/// moved; a player with no floor to be found under it stays where it is. The falls that matter to the animation are handed on. A landing harder than
/// a light one asks for the items of both hands to be dropped (weapon-equip WE16; specified, not measured: the fall probe carried nothing).
pub fn player_height(
	time: Res<Time>,
	terrain: Option<Res<Terrain>>,
	items: Option<Res<ItemStore>>,
	seed: Res<WorldSeedNumber>,
	mut reports: Out<FallReports>,
	mut hand_requests: ResMut<HandRequests>,
	mut players: Query<HeightParts<'_>>,
) {
	let Some(terrain) = terrain else {
		return;
	};
	let world = terrain.view();
	for (entity, position, height, locomotion, skills, traits, inventory, _) in players.iter() {
		if locomotion.vault.is_some() || locomotion.climbing {
			continue;
		}
		let place = (position.x, position.y);
		let z = f64::from(position.level) + height.above_level;
		let step = vertical_step(z, height.fall, time.delta(), |at, tolerance| {
			floor_under(&*world, place, at, tolerance)
		});
		let level = step.z.floor();
		position.level = level as i32;
		height.above_level = step.z - level;
		height.fall = step.fall;
		let report = match step.event {
			Some(FallEvent::Airborne {
				speed,
			}) => Some(FallReport::Airborne {
				severity: severity(speed),
			}),
			Some(FallEvent::Landed {
				impact_speed,
			}) => {
				let mut rng = WorldRng::for_stream(
					seed.phase_seed(time.ticks(), SimStage::Movement),
					entity.to_bits().get(),
				);
				let inputs = landing_inputs(
					skills,
					traits,
					load_fraction(items.as_deref(), inventory),
					floor_is_natural(&*world, place, position.level),
				);
				let class = landing_class(impact_speed);
				if class != LandingClass::Light {
					hand_requests.0.push(HandRequest::DropHands {
						player: entity,
						cause: HandDropCause::HardLanding,
					});
				}
				Some(FallReport::Landed(Landing {
					impact_speed,
					class,
					loss_request: landing_loss_request(impact_speed, &inputs, &mut rng),
				}))
			}
			None => None,
		};
		reports.0.extend(report.map(|report| (entity, report)));
	}
}

/// TF3 step 2: the carried weight over the carrying limit; an inventory that cannot be read counts as empty (nothing is carried).
fn load_fraction(
	items: Option<&ItemStore>,
	inventory: Option<&Inventory>,
) -> f64 {
	let Some((items, inventory)) = items.zip(inventory) else {
		return 0.0;
	};
	let limit = items.max_weight(inventory.container);
	if limit <= 0.0 {
		return 0.0;
	}
	f64::from(items.carried_weight(inventory.container) / limit)
}

const OBESE: &str = "base:obese";
const EMACIATED: &str = "base:emaciated";
const OVERWEIGHT: &str = "base:overweight";
const VERY_UNDERWEIGHT: &str = "base:veryunderweight";

fn landing_inputs(
	skills: Option<&Skills>,
	traits: Option<&KnownTraits>,
	load_fraction: f64,
	natural_floor: bool,
) -> LandingInputs {
	let has = |name: &str| traits.is_some_and(|held| held.has(name));
	LandingInputs {
		load_fraction,
		natural_floor,
		nimble_level: skills.map_or(0, |skills| skills.level(Perk::Nimble)),
		fitness_level: skills.map_or(0, |skills| skills.level(Perk::Fitness)),
		weight_trait_factor: weight_trait_factor(
			has(OBESE) || has(EMACIATED),
			has(OVERWEIGHT) || has(VERY_UNDERWEIGHT),
		),
	}
}
