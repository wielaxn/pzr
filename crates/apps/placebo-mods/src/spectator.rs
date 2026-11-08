//! The spectator mod: after the Vision stage it reads every position and every zombie's mind and keeps a report of its own. It writes no
//! component and no resource of the simulation, so the state of a run does not change whether it is in or not.

use pz_actors::placement::Position;
use pz_entities::{Plugin, PluginCtx, Query, ResMut};
use pz_stages::SimStage;
use pz_zombies::{Goal, Mind, Phase, ZombieStats};

/// What the spectator saw of the zombies in the latest tick, and how many ticks it has watched.
#[derive(Debug, Default, PartialEq)]
pub struct ZombieSightings {
	/// Ticks watched.
	pub ticks: u64,
	/// Zombies seen in the latest tick.
	pub zombies: usize,
	/// Of those, the ones walking.
	pub walking: usize,
	/// Of those, the ones going to a spot a sound drew them to.
	pub drawn_by_sound: usize,
}

/// Where everything stood in the latest tick: the number of placed things and the middle of them.
#[derive(Debug, Default, PartialEq)]
pub struct CrowdCentre {
	/// Ticks watched.
	pub ticks: u64,
	/// Things with a position.
	pub placed: usize,
	/// The mean east-west and north-south place.
	pub centre: (f64, f64),
}

/// Adds the two spectating systems to the Audio stage, the stage after the Vision stage.
pub struct SpectatorPlugin;

impl Plugin for SpectatorPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(ZombieSightings::default());
		ctx.resources.insert(CrowdCentre::default());
		// pzr:ext D028 a spectator mod reads positions and zombie minds after the Vision stage and writes only its own report
		ctx.add_system(SimStage::Audio, watch_zombies);
		ctx.add_system(SimStage::Audio, watch_crowd);
	}
}

/// Counts the zombies by what they are doing.
pub fn watch_zombies(
	mut zombies: Query<(&Mind, &ZombieStats)>,
	mut seen: ResMut<ZombieSightings>,
) {
	let (mut total, mut walking, mut drawn) = (0, 0, 0);
	for (mind, _) in zombies.iter() {
		total += 1;
		walking += usize::from(mind.phase == Phase::Walking);
		drawn += usize::from(matches!(mind.goal, Goal::Spot { .. }));
	}
	seen.ticks += 1;
	seen.zombies = total;
	seen.walking = walking;
	seen.drawn_by_sound = drawn;
}

/// Works out the middle of everything that has a position.
pub fn watch_crowd(
	mut placed: Query<&Position>,
	mut crowd: ResMut<CrowdCentre>,
) {
	let (mut count, mut x, mut y) = (0usize, 0.0, 0.0);
	for position in placed.iter() {
		count += 1;
		x += position.x;
		y += position.y;
	}
	crowd.ticks += 1;
	crowd.placed = count;
	crowd.centre = if count == 0 {
		(0.0, 0.0)
	} else {
		(x / count as f64, y / count as f64)
	};
}
