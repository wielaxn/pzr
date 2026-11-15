//! Net stage (the end of the tick): notes the flags of the played character's view over the flag log's box.

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::{Query, Res, ResMut, Time};
use pz_player::Aiming;
use pz_vision::ecs::components::viewer::Viewer;
use pz_vision::{SeenMemory, SightField};
use pz_world::SquarePos;

use crate::ecs::resources::flag_samples::FlagSamples;
use crate::types::flag_sample::{FlagBox, FlagSample, SquareFlags};

/// The flags, the seen mark and the squares of the box for one viewer.
fn flags_over(
	area: &FlagBox,
	viewer: &Viewer,
	field: &SightField,
	memory: &SeenMemory,
) -> Vec<SquareFlags> {
	area.squares()
		.map(|(x, y)| SquareFlags {
			can_see: field.can_see(x, y),
			could_see: field.could_see(x, y),
			seen: memory.is_seen(viewer.0.player, SquarePos::new(x, y, area.level)),
		})
		.collect()
}

/// Notes the played character after the tick: its place, look, aim and the flags and seen marks of the box. The box is on the level of the field (the level
/// the character stands on at the renewal of the flags).
pub fn sample_player_flags(
	time: Res<Time>,
	memory: Res<SeenMemory>,
	mut samples: ResMut<FlagSamples>,
	mut players: Query<(&Position, &Viewer, &SightField, Option<&Aiming>, &LocalPlayer)>,
) {
	let update = time.ticks() + 1;
	for (position, viewer, field, aiming, _) in players.iter() {
		let area = FlagBox {
			level: field.level(),
			..samples.area
		};
		let squares = flags_over(&area, viewer, field, &memory);
		samples.waiting.push(FlagSample {
			update,
			place: (position.x, position.y, position.level),
			look: (viewer.0.look.x, viewer.0.look.y),
			aiming: aiming.is_some_and(|aiming| aiming.0),
			squares,
		});
	}
}
