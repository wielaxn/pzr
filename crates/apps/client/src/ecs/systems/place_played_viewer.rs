//! Vision stage: the played character's viewer stands where the character stands.

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::Query;
use pz_vision::ecs::components::viewer::Viewer;

/// Puts the place and level of the played character into its viewer before the view is remembered (the look is the animation's, written by
/// the animation plugin).
pub fn place_played_viewer(mut players: Query<(&Position, &mut Viewer, &LocalPlayer)>) {
	for (position, viewer, _) in players.iter() {
		viewer.0.position.x = position.x;
		viewer.0.position.y = position.y;
		viewer.0.level = position.level;
	}
}
