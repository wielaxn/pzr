//! One picture of the marker laid on the window: which install picture, where, and how it is blended.

use super::pixel_rect::PixelRect;

/// The side of the centre an arc stands on; the number is the last digit of the arc picture's file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArcSide {
	Left = 0,
	Up = 1,
	Right = 2,
	Down = 3,
}

/// A picture of the install the marker is made of. Loaded at run time and never copied into the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkerPicture {
	/// The pole and ellipse of the ring.
	Ring,
	/// One arc of a set of the reticle (`crosshairTextureIndex`).
	Arc {
		set: u32,
		side: ArcSide,
	},
	/// The centre circle (`targetReticle`).
	CentreCircle {
		index: u32,
	},
	/// The filled aim disc (`aimCircle`).
	AimDisc {
		index: u32,
	},
}

impl MarkerPicture {
	/// The picture's file below the install.
	pub fn install_path(&self) -> String {
		match self {
			MarkerPicture::Ring => "media/ui/isocursor.png".to_owned(),
			MarkerPicture::Arc {
				set,
				side,
			} => format!("media/ui/Reticle/crosshair{set}{}.png", *side as u32),
			MarkerPicture::CentreCircle {
				index,
			} => format!("media/ui/Reticle/targetReticle{index:02}.png"),
			MarkerPicture::AimDisc {
				index,
			} => format!("media/ui/Reticle/aimCircle{index:02}.png"),
		}
	}
}

/// How a sprite is put on the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpriteLook {
	/// The ring's colour rule (opposite of the world picture, or white on grey) at this alpha; only the picture's mask (alpha above 0.1) is drawn.
	Inverse {
		alpha: f32,
	},
	/// White, with the picture's own alpha, over the screen.
	White,
}

/// One picture on the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkerSprite {
	pub picture: MarkerPicture,
	pub rect: PixelRect,
	pub look: SpriteLook,
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_pictures_are_the_install_files_of_the_marker() {
		assert_eq!(MarkerPicture::Ring.install_path(), "media/ui/isocursor.png");
		let arc = MarkerPicture::Arc {
			set: 1,
			side: ArcSide::Right,
		};
		assert_eq!(arc.install_path(), "media/ui/Reticle/crosshair12.png");
		let circle = MarkerPicture::CentreCircle {
			index: 3,
		};
		assert_eq!(circle.install_path(), "media/ui/Reticle/targetReticle03.png");
		let disc = MarkerPicture::AimDisc {
			index: 17,
		};
		assert_eq!(disc.install_path(), "media/ui/Reticle/aimCircle17.png");
	}
}
