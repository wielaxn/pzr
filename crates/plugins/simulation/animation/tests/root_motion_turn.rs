//! The movement the stock client reports for each update of the locomotion trace (`getDeferredMovement`, the world movement), against the
//! root motion of the recorded tracks, to fix the turn of the clip's movement by the body angle (animation-clips AC16, which gives the scale
//! but not the sign or the axis of the angle).

mod support;

use pz_animation::{ClipStore, RootMotion};
use pz_skeleton::{
	DeferredAxis, MotionScales, TrackMovement, root_motion_step, track_displacement,
};
use support::{locomotion_trace, media};

fn clips(media: &std::path::Path) -> ClipStore {
	pz_animation::install::load_clip_store(media, &["Bob"], 4).expect("the clips read")
}

/// The clip-frame movement between two consecutive rows, from the recorded tracks (their times and weights).
fn local_movement(
	clips: &ClipStore,
	before: &serde_json::Value,
	now: &serde_json::Value,
) -> [f32; 2] {
	let mut movements: Vec<(f32, TrackMovement)> = Vec::new();
	for track in now["tr"].as_array().unwrap() {
		let (name, time, weight) = (
			track[2].as_str().unwrap(),
			track[3].as_f64().unwrap() as f32,
			track[4].as_f64().unwrap() as f32,
		);
		let Some(previous) = before["tr"]
			.as_array()
			.unwrap()
			.iter()
			.find(|t| t[0] == track[0] && t[1] == track[1] && t[2] == track[2])
		else {
			continue;
		};
		let from = previous[3].as_f64().unwrap() as f32;
		let Some(clip) = clips.clip(name) else {
			continue;
		};
		let Some(root) = clip.track("Translation_Data") else {
			continue;
		};
		let displacement = track_displacement(clip, root, DeferredAxis::Y, from, time, time < from);
		movements.push((
			weight,
			TrackMovement {
				displacement,
				weight,
				uses_movement: true,
			},
		));
	}
	movements.sort_by(|a, b| a.0.total_cmp(&b.0));
	let ordered: Vec<TrackMovement> = movements.into_iter().map(|(_, movement)| movement).collect();
	root_motion_step(&ordered, MotionScales::default())
}

#[test]
fn the_recorded_tracks_give_the_recorded_movement_turned_by_the_body_angle() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let clips = clips(&media);
	let rows: Vec<&serde_json::Value> = trace.iter().filter(|row| row["who"] == "player").collect();
	let mut worst_length: f32 = 0.0;
	let mut worst_direction: f32 = 0.0;
	let mut compared = 0;
	let mut within = 0;
	for pair in rows.windows(2) {
		let (before, now) = (pair[0], pair[1]);
		let (Some(dm), true) = (now["dm"].as_array(), before["tag"] == now["tag"]) else {
			continue;
		};
		let dm = [dm[0].as_f64().unwrap() as f32, dm[1].as_f64().unwrap() as f32];
		let local = local_movement(&clips, before, now);
		let length = (local[0].hypot(local[1]), dm[0].hypot(dm[1]));
		if length.1 < 0.02 {
			continue;
		}
		let angle = (now["aa"].as_f64().unwrap() as f32).to_radians();
		let world = RootMotion {
			local,
			seconds: 1.0 / 60.0,
			..RootMotion::default()
		}
		.in_world(angle);
		compared += 1;
		let vector_error = (world[0] - dm[0]).hypot(world[1] - dm[1]);
		within += usize::from(vector_error <= 0.004);
		worst_length = worst_length.max((length.0 / length.1 - 1.0).abs());
		worst_direction = worst_direction.max((world[0] - dm[0]).hypot(world[1] - dm[1]));
	}
	eprintln!(
		"{compared} updates, {within} within 0.004 tile of the recorded movement; worst length error {:.1} %, worst vector error {worst_direction:.4} tile",
		worst_length * 100.0
	);
	assert!(compared > 500);
	// The few updates that differ are the first and last updates of a track, which the pairs of rows cannot align (a track that began or
	// ended between the two rows).
	assert!(within * 100 >= compared * 95, "{within} of {compared} updates agree");
}
