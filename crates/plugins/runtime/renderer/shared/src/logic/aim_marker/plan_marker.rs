//! The marker of one frame: the sprites to lay over the window, from the aim state, the pointer pair, the zoom and the options.

use pz_options::AimMarkerOptions;

use super::marker_kind::{MarkerKind, MarkerSituation, marker_kind};
use super::marker_sprite::{MarkerPicture, MarkerSprite, SpriteLook};
use super::reticle_sprites::reticle_sprites;
use super::ring_alpha::ring_alpha;
use super::ring_rectangle::ring_rectangle;

/// What one frame's marker is made from.
#[derive(Debug, Clone, Copy)]
pub struct MarkerInputs<'a> {
	pub situation: MarkerSituation,
	/// The camera's pointer pair, in window pixels.
	pub pointer: (i32, i32),
	pub zoom: f32,
	pub options: &'a AimMarkerOptions,
	/// Where the reticle's arcs are in this frame.
	pub arc_distance: f32,
}

/// The sprites of the frame's marker, in drawing order; none when no marker is drawn. spec: aim-ring AR1, AR14.
pub fn plan_marker(inputs: MarkerInputs<'_>) -> Vec<MarkerSprite> {
	match marker_kind(inputs.situation) {
		MarkerKind::None => Vec::new(),
		MarkerKind::Ring => ring_sprite(&inputs).into_iter().collect(),
		MarkerKind::Reticle => {
			reticle_sprites(inputs.options, inputs.pointer, inputs.zoom, inputs.arc_distance)
		}
	}
}

fn ring_sprite(inputs: &MarkerInputs<'_>) -> Option<MarkerSprite> {
	let alpha = ring_alpha(inputs.options.iso_cursor)?;
	Some(MarkerSprite {
		picture: MarkerPicture::Ring,
		rect: ring_rectangle(inputs.pointer, inputs.zoom),
		look: SpriteLook::Inverse {
			alpha,
		},
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn inputs(
		options: &AimMarkerOptions,
		aimed_firearm: bool,
	) -> MarkerInputs<'_> {
		MarkerInputs {
			situation: MarkerSituation {
				aiming: true,
				dead: false,
				paused: false,
				aimed_firearm,
				iso_cursor: options.iso_cursor,
			},
			pointer: (900, 299),
			zoom: 1.0,
			options,
			arc_distance: 36.0,
		}
	}

	#[test]
	fn a_bat_in_hand_plans_one_ring_sprite_and_no_reticle_picture() {
		let options = AimMarkerOptions::default();
		let sprites = plan_marker(inputs(&options, false));
		assert_eq!(sprites.len(), 1);
		assert_eq!(sprites[0].picture, MarkerPicture::Ring);
		assert_eq!(sprites[0].rect.left, 836);
	}

	#[test]
	fn a_firearm_in_hand_plans_the_reticle_and_no_ring_pixel() {
		let options = AimMarkerOptions::default();
		let sprites = plan_marker(inputs(&options, true));
		assert!(!sprites.is_empty());
		assert!(sprites.iter().all(|sprite| sprite.picture != MarkerPicture::Ring));
	}
}
