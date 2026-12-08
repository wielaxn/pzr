//! Zombies stage (fight): the name the game reports for each zombie's state is brought up to date, for the Lua API.

use pz_actors::StateName;
use pz_entities::{Query, Res, Time};

use crate::ecs::fight_clock::fight_clock;
use crate::logic::fight::state::Fight;
use crate::logic::fight::state_name::reported_state_name;
use crate::logic::mind::Mind;
use crate::logic::tunables::ZombieTunables;

/// Writes each zombie's reported state name into its [`StateName`].
pub fn publish_state_names(
	time: Res<Time>,
	tunables: Res<ZombieTunables>,
	mut zombies: Query<(&Fight, &Mind, &mut StateName)>,
) {
	let clock = fight_clock(&time);
	let pathfind_ticks = clock.after(tunables.follow.no_route_pathfind_s).0 - clock.now.0;
	for (fight, mind, name) in zombies.iter() {
		*name = StateName(reported_state_name(fight.0, mind.state(clock.now, pathfind_ticks)));
	}
}
