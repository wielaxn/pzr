//! Movement stage: a run or sprint that a low fence stops becomes a vault (player-traversal TF7, TF8, TV2, TV6).

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::logic::body_parts::{BodyPart, Injuries};
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::logic::perks::Perk;
use pz_actors::placement::{Facing, Position};
use pz_actors::{LocalPlayer, Skills};
use pz_collision::{Collided, FenceBlock};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::components::Locomotion;
use crate::ecs::handoffs::{FenceBlocks, Gaits, VaultStart, VaultStarts};
use crate::logic::gait::Gait;
use crate::logic::vault::{
	StumbleInputs, faces_the_fence, gait_vaults, held_inside_column, stumble_chance_percent,
	stumbles, vault_outcome,
};
use crate::types::VaultTravel;

const CLUMSY: &str = "base:clumsy";
const GRACEFUL: &str = "base:graceful";
const VERY_UNDERWEIGHT: &str = "base:veryunderweight";
const OBESE: &str = "base:obese";
const OVERWEIGHT: &str = "base:overweight";

type VaultParts<'a> = (
	Entity,
	&'a Locomotion,
	&'a Facing,
	&'a mut Position,
	&'a mut Collided,
	&'a Moodles,
	Option<&'a Skills>,
	Option<&'a KnownTraits>,
	Option<&'a Injuries>,
	&'a LocalPlayer,
);

/// A player that runs or sprints at a low fence, faces it and has a safe square beyond starts the vault in this update: the update's move
/// stays as the collision made it (the component into the fence cancelled, the other applied), the coordinate along the fence is held inside
/// its column, the step counts as no collision (the character is going over, not stopped), and the animation plugin is handed the vault to
/// start the climb state.
pub fn player_vault_start(
	blocks: In<FenceBlocks>,
	gaits: In<Gaits>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut starts: Out<VaultStarts>,
	mut players: Query<VaultParts<'_>>,
) {
	for (entity, block) in &blocks.0 {
		let mut view = players.view();
		let Some((_, locomotion, facing, position, collided, moodles, skills, traits, injuries, _)) =
			view.get_mut(*entity)
		else {
			continue;
		};
		let gait =
			gaits.0.iter().find(|(asked, _)| asked == entity).and_then(|(_, choice)| choice.gait);
		let Some(gait) = gait.filter(|gait| can_vault(locomotion, facing, block, *gait)) else {
			continue;
		};
		let inputs = StumbleInputs {
			sprinting: gait == Gait::Sprint,
			endurance_level: moodles.level(MoodleType::Endurance),
			drunk_level: moodles.level(MoodleType::Drunk),
			heavy_load_level: moodles.level(MoodleType::HeavyLoad),
			clumsy: traits.is_some_and(|held| held.has(CLUMSY)),
			graceful: traits.is_some_and(|held| held.has(GRACEFUL)),
			very_underweight: traits.is_some_and(|held| held.has(VERY_UNDERWEIGHT)),
			obese: traits.is_some_and(|held| held.has(OBESE)),
			overweight: traits.is_some_and(|held| held.has(OVERWEIGHT)),
			fitness_level: skills.map_or(0, |skills| skills.level(Perk::Fitness)),
			lower_torso_pain: injuries
				.map_or(0.0, |injuries| injuries.part(BodyPart::TorsoLower).additional_pain),
		};
		let mut rng = WorldRng::for_stream(
			seed.phase_seed(time.ticks(), SimStage::Movement),
			entity.to_bits().get(),
		);
		let chance = stumble_chance_percent(&inputs);
		let outcome = vault_outcome(&block.far, || stumbles(chance, &mut rng));
		hold_along_the_fence(position, block);
		*collided = Collided::default();
		starts.0.push((
			*entity,
			VaultStart {
				travel: VaultTravel {
					side: block.side,
				},
				outcome,
				gait,
			},
		));
	}
}

/// TF7, TV31: the character is free to move, not already in a vault, runs or sprints, faces the fence and has a safe square beyond.
fn can_vault(
	locomotion: &Locomotion,
	facing: &Facing,
	block: &FenceBlock,
	gait: Gait,
) -> bool {
	!locomotion.movement_ignored
		&& locomotion.vault.is_none()
		&& gait_vaults(Some(gait))
		&& faces_the_fence(facing.0, block.side)
		&& block.far.is_safe()
}

/// TV4 b: the coordinate across the vault's axis is held inside its column.
fn hold_along_the_fence(
	position: &mut Position,
	block: &FenceBlock,
) {
	match block.side {
		pz_collision::Side::North | pz_collision::Side::South => {
			position.x = held_inside_column(position.x);
		}
		pz_collision::Side::West | pz_collision::Side::East => {
			position.y = held_inside_column(position.y);
		}
	}
}
