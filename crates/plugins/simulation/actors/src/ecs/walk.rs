//! The local player of a single-player game: the character a direction walks, one step each tick.

use pz_entities::{Plugin, PluginCtx, Query, Res, Time};
use pz_stages::{SimStage, insert_unless_present};

use crate::logic::placement::Position;
use crate::logic::walk::walk_step;

/// Marks the character the walk intent moves.
#[derive(Debug, Clone, Copy)]
pub struct LocalPlayer;

/// The direction the local player is asked to walk in, in the world's axes (east, south), of length 1 or 0 for standing. The host sets it
/// before it runs the ticks owed.
#[derive(Debug, Clone, Copy, Default)]
pub struct WalkIntent {
	pub direction: (f64, f64),
}

/// Gives an app the walk intent and the system that moves the local player by it, in the Movement stage.
pub struct WalkPlugin;

impl Plugin for WalkPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, WalkIntent::default());
		ctx.add_system(SimStage::Movement, walk_player);
	}
}

/// Movement stage: the local player takes a step of this tick in the direction asked.
pub fn walk_player(
	intent: Res<WalkIntent>,
	time: Res<Time>,
	mut players: Query<(&mut Position, &LocalPlayer)>,
) {
	let (east, south) = walk_step(intent.direction, time.delta());
	for (position, _) in players.iter() {
		position.x += east;
		position.y += south;
	}
}
