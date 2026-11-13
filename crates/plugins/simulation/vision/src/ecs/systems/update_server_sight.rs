//! The dedicated server's could-see block for each connected player.

use pz_entities::{Query, Res};
use pz_world::Terrain;

use crate::ecs::components::player_square::PlayerSquare;
use crate::ecs::resources::map_loading::MapLoading;
use crate::logic::server::ServerSight;

/// Recalculates the block of every connected player who has moved to another square or level since the last time, and none while the
/// map is loading (spec `spec/sim/vision.md` S2, S3).
pub fn update_server_sight(
	terrain: Res<Terrain>,
	loading: Res<MapLoading>,
	mut players: Query<(&PlayerSquare, &mut ServerSight)>,
) {
	for (square, sight) in players.iter() {
		sight.update(&*terrain.view(), square.0, loading.0);
	}
}
