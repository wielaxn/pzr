//! The pick of the played character's pointer: the view of its camera and the square it stands on, handed to the candidate search.

use pz_world::SquarePos;

use super::candidates::{Candidate, candidates_at};
use crate::support::host::Host;
use crate::support::target::Target;
use crate::support::world_view::{FIRST_LOCAL_PLAYER, WorldView};

/// The objects under the screen point for the first player, the best first; empty when no game runs.
pub fn pick_at(
	host: &Host,
	point: (f32, f32),
) -> Vec<Candidate> {
	let Some(view) = WorldView::of_player(host, FIRST_LOCAL_PLAYER) else {
		return Vec::new();
	};
	let Some(player) = host.client().local_player.get().map(Target::Player) else {
		return Vec::new();
	};
	let position = host.position(player);
	let square = SquarePos::new(position[0].floor() as i32, position[1].floor() as i32, position[2].floor() as i32);
	candidates_at(host, &view, point, (square, position))
}
