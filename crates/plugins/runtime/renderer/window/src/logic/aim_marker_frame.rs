//! The aim marker of one frame, from what the frame knows: the player's aim state, the camera's pointer pair and zoom, the window and the
//! options (spec render.aimring.show.001, render.aimring.place.001).

use pz_options::AimMarkerOptions;
use pz_render_shared::aim_marker::{
	ARC_START_DISTANCE, MarkerInputs, MarkerKind, MarkerSituation, MarkerSprite,
	NO_TARGET_HIT_CHANCE, approach_arc_distance, marker_kind, plan_marker, target_arc_distance,
};
use pz_render_shared::ecs::resources::played_body::PlayedBody;

/// What one frame gives the marker.
pub struct FrameAim<'a> {
	pub body: &'a PlayedBody,
	/// The camera's pointer pair as it publishes it.
	pub pointer: (f32, f32),
	pub zoom: f32,
	pub window: (u32, u32),
	pub options: &'a AimMarkerOptions,
}

/// The pointer pair in whole pixels. The camera's pair is whole already; a fraction is cut toward zero.
pub fn pointer_pixels(pointer: (f32, f32)) -> (i32, i32) {
	(pointer.0 as i32, pointer.1 as i32)
}

/// The situation the marker kind is chosen from. The client has no dead player and no paused game yet, so both are false here.
pub fn situation_of(
	body: &PlayedBody,
	options: &AimMarkerOptions,
) -> MarkerSituation {
	MarkerSituation {
		aiming: body.aiming,
		dead: false,
		paused: false,
		aimed_firearm: body.aimed_firearm,
		iso_cursor: options.iso_cursor,
	}
}

/// The sprites of the frame's marker. `arc_distance` is where the reticle's arcs stood in the last frame: it moves a tenth of the way to the
/// distance the hit chance asks for while the reticle is up, and goes back to its start when the reticle is gone.
pub fn marker_for_frame(
	aim: &FrameAim<'_>,
	arc_distance: &mut f32,
) -> Vec<MarkerSprite> {
	let situation = situation_of(aim.body, aim.options);
	*arc_distance = if marker_kind(situation) == MarkerKind::Reticle {
		approach_arc_distance(*arc_distance, wanted_arc_distance(aim))
	} else {
		ARC_START_DISTANCE
	};
	plan_marker(MarkerInputs {
		situation,
		pointer: pointer_pixels(aim.pointer),
		zoom: aim.zoom,
		options: aim.options,
		arc_distance: *arc_distance,
	})
}

fn wanted_arc_distance(aim: &FrameAim<'_>) -> f32 {
	// pzr:dev D115 until the combat plugin gives a hit chance the reticle uses the stock's no-target chance of 0, so its arcs stand at their widest; reticleMode 1 spreads by the hit chance as mode 0 does
	let chance = aim.body.hit_chance.unwrap_or(NO_TARGET_HIT_CHANCE);
	target_arc_distance(aim.options.max_crosshair_offset, aim.window.0, chance)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::aim_marker::{MarkerPicture, SpriteLook};

	const WINDOW: (u32, u32) = (1280, 720);

	fn aiming_body() -> PlayedBody {
		PlayedBody {
			aiming: true,
			..PlayedBody::default()
		}
	}

	fn sprites(
		body: &PlayedBody,
		options: &AimMarkerOptions,
		arcs: &mut f32,
	) -> Vec<MarkerSprite> {
		let aim = FrameAim {
			body,
			pointer: (900.0, 299.0),
			zoom: 1.0,
			window: WINDOW,
			options,
		};
		marker_for_frame(&aim, arcs)
	}

	#[test]
	fn a_frame_with_the_aim_flag_carries_the_ring_at_the_pair() {
		let mut arcs = ARC_START_DISTANCE;
		let planned = sprites(&aiming_body(), &AimMarkerOptions::default(), &mut arcs);
		assert_eq!(planned.len(), 1);
		assert_eq!(planned[0].picture, MarkerPicture::Ring);
		assert_eq!((planned[0].rect.left, planned[0].rect.top), (836, 171));
		assert_eq!(
			planned[0].look,
			SpriteLook::Inverse {
				alpha: 0.5
			}
		);
	}

	#[test]
	fn a_frame_without_the_flag_carries_nothing() {
		let mut arcs = ARC_START_DISTANCE;
		assert!(
			sprites(&PlayedBody::default(), &AimMarkerOptions::default(), &mut arcs).is_empty()
		);
	}

	#[test]
	fn the_reticle_moves_its_arcs_a_tenth_of_the_way_a_frame_and_the_chance_sets_the_goal() {
		let pistol = PlayedBody {
			aimed_firearm: true,
			hit_chance: Some(50.0),
			..aiming_body()
		};
		let options = AimMarkerOptions::default();
		let mut arcs = ARC_START_DISTANCE;
		sprites(&pistol, &options, &mut arcs);
		assert!((arcs - (60.0 + (34.5 - 60.0) * 0.1)).abs() < 1e-4);
		for _ in 0..200 {
			sprites(&pistol, &options, &mut arcs);
		}
		assert!((arcs - 34.5).abs() < 0.01);
	}

	#[test]
	fn the_three_measured_firearms_settle_at_their_steady_distances() {
		let options = AimMarkerOptions::default();
		for (chance, steady) in [(47.5, 36.0), (45.8, 37.0), (11.9, 57.0)] {
			let firearm = PlayedBody {
				aimed_firearm: true,
				hit_chance: Some(chance),
				..aiming_body()
			};
			let mut arcs = ARC_START_DISTANCE;
			for _ in 0..300 {
				sprites(&firearm, &options, &mut arcs);
			}
			assert_eq!(arcs.round(), steady, "chance {chance}");
		}
	}

	#[test]
	fn with_no_chance_given_the_arcs_go_to_the_widest_spread() {
		let pistol = PlayedBody {
			aimed_firearm: true,
			..aiming_body()
		};
		let options = AimMarkerOptions::default();
		let mut arcs = ARC_START_DISTANCE;
		for _ in 0..200 {
			sprites(&pistol, &options, &mut arcs);
		}
		assert!((arcs - 64.0).abs() < 0.01);
	}

	#[test]
	fn the_arcs_start_again_from_sixty_when_the_aim_is_let_go() {
		let mut arcs = 36.0;
		sprites(&PlayedBody::default(), &AimMarkerOptions::default(), &mut arcs);
		assert_eq!(arcs, ARC_START_DISTANCE);
	}
}
