//! Plan: gives the doors and gates in the middle of their swing the picture of their model at the time of the clip.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{DoorsSwung, SquareEntries, SquaresLoaded};
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::frame::{Entry, swing_doors as swing};
use crate::sprites::SpriteLibrary;

/// A door that a toggle set swinging is drawn from its model at the clip's time (object-animations.md OA4); the doors at rest keep the pictures they
/// have. The squares of a swinging door are made for the picture, never kept, so they are among the made lists.
// The scheduler takes a system's inputs as parameters (up to eight), so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn swing_doors(
	loaded: In<SquaresLoaded>,
	entries: In<SquareEntries>,
	snapshot: Res<Snapshot>,
	request: Res<RenderRequest>,
	context: Res<RenderContext>,
	mut library: ResMut<SpriteLibrary>,
	mut times: ResMut<PhaseTimes>,
	swung: Out<DoorsSwung>,
) {
	let mut raws = loaded.take();
	let request = request.current();
	if !request.object_swings.is_empty() {
		let world = snapshot
			.handle()
			.read()
			.expect("the host does not change the world while a picture is made");
		let render_world = context.world_of(&*world, request);
		let made_places: Vec<_> = entries.with(|entries| {
			entries
				.iter()
				.filter(|(_, _, entry)| matches!(entry, Entry::Made(..)))
				.map(|(_, place, _)| *place)
				.collect()
		});
		swing(&mut raws, &made_places, &request.object_swings, &mut library, &render_world);
	}
	times.0.lap("swing doors");
	swung.put(raws);
}
