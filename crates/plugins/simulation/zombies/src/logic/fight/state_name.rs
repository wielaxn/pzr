//! The name the game reports for a zombie's state (spec `sim/zombie-crowd.md` "Lua-visible API").

use super::state::FightState;
use crate::logic::mind::ZombieState;

/// The state name of a zombie in `fight` that its chase says is `chase`. Empty for a state the specs name no class for.
pub fn reported_state_name(
	fight: FightState,
	chase: ZombieState,
) -> &'static str {
	match fight {
		FightState::Lunging {
			..
		} => "LungeState",
		FightState::Attacking {
			..
		} => "AttackState",
		FightState::StaggeredBack {
			..
		} => "StaggerBackState",
		FightState::Eating {
			..
		} => "ZombieEatBodyState",
		FightState::Recovering {
			..
		} => "ZombieIdleState",
		FightState::Free => chase_state_name(chase),
		FightState::Falling {
			..
		}
		| FightState::Lying {
			..
		}
		| FightState::GettingUp {
			..
		}
		| FightState::Dead => "",
	}
}

fn chase_state_name(chase: ZombieState) -> &'static str {
	match chase {
		ZombieState::Idle => "ZombieIdleState",
		ZombieState::WalkToward => "WalkTowardState",
		ZombieState::PathFind => "PathFindState",
		_ => "",
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::Tick;

	#[test]
	fn the_fight_names_win_over_the_chase_names() {
		let lunging = FightState::Lunging {
			since: Tick(0),
		};
		assert_eq!(reported_state_name(lunging, ZombieState::WalkToward), "LungeState");
		assert_eq!(reported_state_name(FightState::Free, ZombieState::WalkToward), "WalkTowardState");
		assert_eq!(reported_state_name(FightState::Free, ZombieState::Idle), "ZombieIdleState");
		assert_eq!(reported_state_name(FightState::Dead, ZombieState::Idle), "");
	}
}
