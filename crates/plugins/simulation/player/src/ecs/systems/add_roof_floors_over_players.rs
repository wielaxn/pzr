//! World stage: a player standing over a room adds the roof floors above it, once per room (spec `spec/render/cutaway.md` C31).

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::{Query, Res, ResMut};
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::roof_floors::plan_roof_floors;
use pz_world::{SquarePos, Terrain};

/// Records the roof floors that each player's square calls for. The rule is the world's (`pz_world::roof_floors`); this system only says
/// where the players are. A room that already has its mark waiting in the recorded edits is not planned twice.
pub fn add_roof_floors_over_players(
	terrain: Res<Terrain>,
	mut commands: ResMut<WorldCommands>,
	mut players: Query<(&Position, &LocalPlayer)>,
) {
	for (position, _) in players.iter() {
		let (x, y, z) = position.square();
		let Some(plan) = plan_roof_floors(&*terrain.view(), SquarePos::new(x, y, z)) else {
			continue;
		};
		let mark = WorldEdit::FixRoofRoom {
			room: plan.room,
		};
		if commands.edits().contains(&mark) {
			continue;
		}
		plan.edits.into_iter().for_each(|edit| commands.record(edit));
	}
}
