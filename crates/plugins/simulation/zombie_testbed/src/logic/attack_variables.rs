//! The animation variables a zombie's lunge and attack set, so the action state machine plays the lunge and the bite nodes of the install's data
//! (spec `render/animation-state.md` AS-Z).
//!
//! The machine is data: the zombie action group leaves idle for the lunge node on `bLunge` and for the attack node on `bAttack` with the zombie facing its
//! target; the attack nodes are picked by `AttackOutcome` (`start` plays the bite's wind-up, `success` the bite that lands, `fail` the one that finds nothing)
//! and each ends by setting `ZombieBiteDone`. This module only says which variable the fight state stands for.

use pz_animation::AnimationVariables;
use pz_zombies::{AttackOutcome, FightState};

/// The kind of attack the nodes read.
const ATTACK_TYPE_BITE: &str = "bite";
/// How long the zombie has seen its target, in seconds: past the half second the wind-up node waits for. A lunging zombie has chased for longer.
const TARGET_SEEN_SECONDS: f32 = 1.0;
const OUTCOME_START: &str = "start";
const OUTCOME_SUCCESS: &str = "success";
const OUTCOME_FAIL: &str = "fail";

/// What the animation variables say about a zombie's lunge and attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackVariables {
	pub lunging: bool,
	/// The zombie is in the lunge state and has stopped (in contact, with no attack to make): the lunge node ends.
	pub stopped_lunging: bool,
	pub attacking: bool,
	pub outcome: &'static str,
	/// The bite is not over: `ZombieBiteDone` is held false until the outcome's node sets it at its end.
	pub bite_pending: bool,
}

impl AttackVariables {
	/// The variables of a zombie in `fight` whose latest attack came to `outcome`; `moved` says its place changed since the last step (a lunging
	/// zombie that has stopped in contact and does not attack stands, and plays idle).
	pub fn of(
		fight: FightState,
		outcome: AttackOutcome,
		moved: bool,
	) -> AttackVariables {
		let attacking = matches!(fight, FightState::Attacking { .. });
		let lunge = matches!(fight, FightState::Lunging { .. });
		AttackVariables {
			lunging: lunge && moved,
			stopped_lunging: lunge && !moved,
			attacking,
			outcome: match outcome {
				AttackOutcome::Pending => OUTCOME_START,
				AttackOutcome::Landed => OUTCOME_SUCCESS,
				AttackOutcome::Stopped(_) => OUTCOME_FAIL,
			},
			bite_pending: outcome == AttackOutcome::Pending,
		}
	}

	/// Writes the variables the zombie's action group and animation set read.
	// pzr:dev D1521 the machine is told the zombie lunges and attacks (the target seen for one second, the face-to-face flag, the bite's outcome from the fight's judgement); the original sets these from its own states
	pub fn write_to(
		&self,
		variables: &mut AnimationVariables,
	) {
		variables.set_flag("bLunge", self.lunging);
		variables.set_flag("bStopLunging", self.stopped_lunging);
		variables.set_flag("bAttack", self.attacking);
		variables.set_flag("isFacingTarget", self.lunging || self.attacking);
		variables.set_text("AttackType", ATTACK_TYPE_BITE);
		variables.set_text("AttackOutcome", self.outcome);
		variables.set_number("targetSeenTime", TARGET_SEEN_SECONDS);
		if self.bite_pending {
			variables.set_flag("ZombieBiteDone", false);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::Tick;
	use pz_zombies::BiteVerdict;

	fn lunging() -> FightState {
		FightState::Lunging {
			since: Tick(0),
		}
	}

	fn attacking() -> FightState {
		FightState::Attacking {
			since: Tick(0),
			until: Tick(79),
			plan: pz_zombies::logic::fight::state::AttackPlan::STANDING,
		}
	}

	// A lunging zombie asks for the lunge node and no attack; an attacking one for the attack, with the bite's wind-up until the bite is judged.
	#[test]
	fn the_lunge_and_the_attack_set_their_flags_and_the_outcome_follows_the_bite() {
		let lunge = AttackVariables::of(lunging(), AttackOutcome::Pending, true);
		assert!(lunge.lunging && !lunge.attacking);
		let wind_up = AttackVariables::of(attacking(), AttackOutcome::Pending, false);
		assert!(
			wind_up.attacking
				&& !wind_up.lunging
				&& wind_up.outcome == "start"
				&& wind_up.bite_pending
		);
		let landed = AttackVariables::of(attacking(), AttackOutcome::Landed, false);
		assert!(landed.outcome == "success" && !landed.bite_pending);
		let stopped =
			AttackVariables::of(attacking(), AttackOutcome::Stopped(BiteVerdict::Shoved), false);
		assert_eq!(stopped.outcome, "fail");
		let stopped_lunge = AttackVariables::of(lunging(), AttackOutcome::Pending, false);
		assert!(!stopped_lunge.lunging && stopped_lunge.stopped_lunging);
		let free = AttackVariables::of(FightState::Free, AttackOutcome::Landed, true);
		assert!(!free.lunging && !free.attacking);
	}
}
