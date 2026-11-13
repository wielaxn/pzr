//! The order of tied outline points of every node file: one draw per node file, from a stream of its own (animation-state AS39 c).

use pz_core::WorldRng;

use crate::ecs::resources::idle_blend_variant::IdleBlendVariant;
use crate::types::TieRule;

/// Keeps the tie draws apart from every stream the world seed gives to gameplay: derived, any fixed number does it.
const TIE_STREAM_SALT: u64 = 0x1d1e_b1e4_d5ee_d001;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// The tie rule of each node file for one game: the pin of the setting, or a draw per node file from the world seed's own stream.
#[derive(Debug, Clone, Copy)]
pub struct NodeTies {
	pub variant: IdleBlendVariant,
	pub world_seed: u64,
}

impl NodeTies {
	/// The rule for the node file `node` of the state `state` of the animation set `set`. A node file keeps its draw for as long as the
	/// world seed and the pin stay the same, which is the original's "kept until the game is closed".
	pub fn rule(
		&self,
		set: &str,
		state: &str,
		node: &str,
	) -> TieRule {
		match self.variant {
			IdleBlendVariant::X => TieRule::FarthestFirst,
			IdleBlendVariant::Y => TieRule::NearestFirst,
			// pzr:dev D313 the order of tied outline points is drawn from the world seed with a stream of its own (the original draws it per program start)
			IdleBlendVariant::Random => TieRule::Drawn(self.drawn_seed(set, state, node)),
		}
	}

	fn drawn_seed(
		&self,
		set: &str,
		state: &str,
		node: &str,
	) -> u64 {
		let file = [set, state, node].iter().fold(FNV_OFFSET, |hash, part| {
			// the parts are joined by a separator no name holds, so "a" + "bc" and "ab" + "c" differ
			part.bytes()
				.chain([0])
				.fold(hash, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME))
		});
		WorldRng::for_stream(self.world_seed ^ TIE_STREAM_SALT, file).next_u64()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn ties(
		variant: IdleBlendVariant,
		world_seed: u64,
	) -> NodeTies {
		NodeTies {
			variant,
			world_seed,
		}
	}

	#[test]
	fn a_pin_gives_its_rule_whatever_the_seed() {
		for seed in [0, 1, 99] {
			assert_eq!(
				ties(IdleBlendVariant::X, seed).rule("player", "idle", "Idle"),
				TieRule::FarthestFirst
			);
			assert_eq!(
				ties(IdleBlendVariant::Y, seed).rule("player", "idle", "Idle"),
				TieRule::NearestFirst
			);
		}
	}

	#[test]
	fn a_node_file_keeps_its_draw_and_each_file_has_its_own() {
		let random = ties(IdleBlendVariant::Random, 5);
		let idle = random.rule("player", "idle", "Idle");
		assert_eq!(idle, random.rule("player", "idle", "Idle"));
		assert_ne!(idle, random.rule("player", "idle", "Sneak"));
		assert_ne!(idle, random.rule("player", "sneak", "Idle"));
		assert_ne!(idle, ties(IdleBlendVariant::Random, 6).rule("player", "idle", "Idle"));
	}
}
