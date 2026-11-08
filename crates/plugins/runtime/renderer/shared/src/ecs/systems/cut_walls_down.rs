//! Plan: replaces the sprites of cut walls by their cut-down versions.

use pz_entities::{In, Out, ResMut};

use crate::ecs::handoffs::{DoorsRepainted, WallsCut};
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::frame::cut_walls_down as cut_down;
use crate::sprites::SpriteLibrary;

/// A wall the cut-away rules cut shows its cut-down picture. The lists of the kept plain squares have no cut walls, so only the made lists pass here.
pub fn cut_walls_down(
	repainted: In<DoorsRepainted>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	cut: Out<WallsCut>,
) {
	let mut raws = repainted.take();
	cut_down(&mut raws, &mut library);
	times.0.lap("cut walls");
	cut.put(raws);
}
