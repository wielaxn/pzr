//! The reticle's pictures and where they lie (spec render.aimring.reticle.001, AR16, AR18).

use pz_options::AimMarkerOptions;

use super::marker_sprite::{ArcSide, MarkerPicture, MarkerSprite, SpriteLook};
use super::pixel_rect::PixelRect;
use super::ring_alpha::ring_alpha;

/// The side of each reticle tile at zoom 1: the aim picture's size (256) over 16. spec: aim-ring AR16.
const TILE_SIDE: f32 = 16.0;

/// The tile's side in pixels: fixed, unless the option `reticleCameraZoom` makes it follow the picture of the world. spec: aim-ring AR18.
pub fn tile_side(
	options: &AimMarkerOptions,
	zoom: f32,
) -> i32 {
	if options.reticle_camera_zoom {
		return (TILE_SIDE / zoom).floor() as i32;
	}
	TILE_SIDE as i32
}

/// The sprites of the reticle round the pointer pair, the arcs `arc_distance` pixels from the centre: the aim disc (with its option), the
/// centre circle (with its option), then the four arcs.
pub fn reticle_sprites(
	options: &AimMarkerOptions,
	pointer: (i32, i32),
	zoom: f32,
	arc_distance: f32,
) -> Vec<MarkerSprite> {
	let side = tile_side(options, zoom);
	let centre = pointer_tile(pointer, side);
	let mut sprites = Vec::new();
	if options.show_aim_texture
		&& let Some(alpha) = ring_alpha(options.iso_cursor)
	{
		sprites.push(MarkerSprite {
			picture: MarkerPicture::AimDisc {
				index: options.aim_texture_index,
			},
			rect: centre,
			look: SpriteLook::Inverse {
				alpha,
			},
		});
	}
	if options.show_reticle_texture {
		sprites.push(white_sprite(
			MarkerPicture::CentreCircle {
				index: options.reticle_texture_index,
			},
			centre,
		));
	}
	sprites.extend(arc_sprites(options.crosshair_texture_index, centre, arc_distance));
	sprites
}

/// The tile centred on the pointer pair.
fn pointer_tile(
	pointer: (i32, i32),
	side: i32,
) -> PixelRect {
	PixelRect {
		left: pointer.0 - side / 2,
		top: pointer.1 - side / 2,
		width: side,
		height: side,
	}
}

fn arc_sprites(
	set: u32,
	centre: PixelRect,
	distance: f32,
) -> impl Iterator<Item = MarkerSprite> {
	let away = distance.round() as i32;
	[
		(ArcSide::Left, (-away, 0)),
		(ArcSide::Up, (0, -away)),
		(ArcSide::Right, (away, 0)),
		(ArcSide::Down, (0, away)),
	]
	.into_iter()
	.map(move |(side, (across, down))| {
		white_sprite(
			MarkerPicture::Arc {
				set,
				side,
			},
			PixelRect {
				left: centre.left + across,
				top: centre.top + down,
				..centre
			},
		)
	})
}

fn white_sprite(
	picture: MarkerPicture,
	rect: PixelRect,
) -> MarkerSprite {
	MarkerSprite {
		picture,
		rect,
		look: SpriteLook::White,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const POINTER: (i32, i32) = (900, 299);

	fn rect_of(
		sprites: &[MarkerSprite],
		picture: MarkerPicture,
	) -> (i32, i32, i32) {
		let sprite = sprites.iter().find(|s| s.picture == picture).expect("the sprite is there");
		(sprite.rect.left, sprite.rect.top, sprite.rect.width)
	}

	fn arc(side: ArcSide) -> MarkerPicture {
		MarkerPicture::Arc {
			set: 0,
			side,
		}
	}

	#[test]
	fn the_circle_and_four_arcs_stand_round_the_pair_at_the_distance() {
		let sprites = reticle_sprites(&AimMarkerOptions::default(), POINTER, 1.0, 36.0);
		assert_eq!(sprites.len(), 5);
		let circle = MarkerPicture::CentreCircle {
			index: 0,
		};
		assert_eq!(rect_of(&sprites, circle), (892, 291, 16));
		assert_eq!(rect_of(&sprites, arc(ArcSide::Left)), (856, 291, 16));
		assert_eq!(rect_of(&sprites, arc(ArcSide::Right)), (928, 291, 16));
		assert_eq!(rect_of(&sprites, arc(ArcSide::Up)), (892, 255, 16));
		assert_eq!(rect_of(&sprites, arc(ArcSide::Down)), (892, 327, 16));
	}

	#[test]
	fn the_centre_circle_is_left_out_with_its_option_off() {
		let options = AimMarkerOptions {
			show_reticle_texture: false,
			..AimMarkerOptions::default()
		};
		assert_eq!(reticle_sprites(&options, POINTER, 1.0, 36.0).len(), 4);
	}

	#[test]
	fn the_aim_disc_is_drawn_with_the_rings_alpha_when_its_option_is_on() {
		let options = AimMarkerOptions {
			show_aim_texture: true,
			..AimMarkerOptions::default()
		};
		let sprites = reticle_sprites(&options, POINTER, 1.0, 36.0);
		assert_eq!(sprites.len(), 6);
		assert_eq!(
			sprites[0].look,
			SpriteLook::Inverse {
				alpha: 0.5
			}
		);
	}

	#[test]
	fn the_tiles_follow_the_zoom_only_with_the_camera_zoom_option() {
		let off = AimMarkerOptions::default();
		let on = AimMarkerOptions {
			reticle_camera_zoom: true,
			..AimMarkerOptions::default()
		};
		assert_eq!(tile_side(&off, 0.25), 16);
		assert_eq!(tile_side(&on, 0.25), 64);
		assert_eq!(tile_side(&on, 1.0), 16);
	}
}
