//! The picture behind the title screen (spec/ui/boot-and-flow.md B6, spec/audio/ui.md UA6): the still picture of the title with the lightning flash that
//! follows the music's `Lightning` marker. This is the stock's picture for a client that plays no video (the option `doVideoEffects` off, or no video
//! runtime: spec/ui/video.md VD20); when the video plays (`title_video.rs`) this picture and its flash are not drawn.
//!
//! The picture is four pieces of the install's `media/ui` laid in a 1920 by 1080 plane and scaled by the screen's height over 1080; each piece has a
//! lit twin that the flash fades in (found by fitting the pieces to the stock's menu pictures, `ui_flow` harness).

use pz_lua_classes::support::client::ClientState;
use pz_ui::logic::draw::texture_plain::{ScaledCall, draw_texture_scaled};
use pz_ui::{ElementPlace, Tint, UiFrame};

/// The height of the plane the pieces are laid in.
const PLANE_HEIGHT: f64 = 1080.0;
/// One piece: the picture, where its top left sits in the plane and the size it is drawn at. The two narrow pieces are drawn as wide as the others.
struct Piece {
	dark: &'static str,
	lit: &'static str,
	x: f64,
	y: f64,
	width: f64,
	height: f64,
}

const PIECES: [Piece; 4] = [
	Piece {
		dark: "media/ui/Title.png",
		lit: "media/ui/Title_lightning.png",
		x: 0.0,
		y: 0.0,
		width: 1024.0,
		height: 1024.0,
	},
	Piece {
		dark: "media/ui/Title2.png",
		lit: "media/ui/Title_lightning2.png",
		x: 1024.0,
		y: 0.0,
		width: 1024.0,
		height: 1024.0,
	},
	Piece {
		dark: "media/ui/Title3.png",
		lit: "media/ui/Title_lightning3.png",
		x: 0.0,
		y: 1024.0,
		width: 1024.0,
		height: 56.0,
	},
	Piece {
		dark: "media/ui/Title4.png",
		lit: "media/ui/Title_lightning4.png",
		x: 1024.0,
		y: 1024.0,
		width: 1024.0,
		height: 56.0,
	},
];

/// The flash after a `Lightning` marker: nothing for the first `FLASH_DELAY_S`, a rise to full over `FLASH_RISE_S`, a fall back over `FLASH_FALL_S`.
// pzr:dev D246 the lightning flash's shape is fitted to three pictures of the stock (mean brightness 0.1294, 0.2209 at the peak, back by 1.7 s); the title screen's own rule is not specified
const FLASH_DELAY_S: f64 = 0.1;
const FLASH_RISE_S: f64 = 0.5;
const FLASH_FALL_S: f64 = 1.1;

/// The state of the picture: when the last flash began.
#[derive(Clone, Debug, Default)]
pub struct TitleBackground {
	flash_started_ms: Option<f64>,
}

impl TitleBackground {
	/// The music reported its `Lightning` marker at `now_ms`.
	pub fn lightning_marker(
		&mut self,
		now_ms: f64,
	) {
		self.flash_started_ms = Some(now_ms);
	}

	/// How much of the lit picture shows at `now_ms`, 0 to 1.
	pub fn flash_alpha(
		&self,
		now_ms: f64,
	) -> f64 {
		let Some(started) = self.flash_started_ms else {
			return 0.0;
		};
		let seconds = (now_ms - started) / 1000.0 - FLASH_DELAY_S;
		if seconds <= 0.0 {
			0.0
		} else if seconds < FLASH_RISE_S {
			seconds / FLASH_RISE_S
		} else {
			(1.0 - (seconds - FLASH_RISE_S) / FLASH_FALL_S).max(0.0)
		}
	}
}

/// The draw list of the picture for a frame at `now_ms`: the dark pieces, and over them the lit ones at the flash's alpha.
pub fn draw_title_background(
	client: &ClientState,
	background: &TitleBackground,
	now_ms: f64,
) -> UiFrame {
	let mut frame = UiFrame::default();
	let scale = f64::from(client.screen.get().1) / PLANE_HEIGHT;
	let flash = background.flash_alpha(now_ms);
	for piece in &PIECES {
		push_piece(client, &mut frame, piece.dark, piece, scale, 1.0);
		if flash > 0.0 {
			push_piece(client, &mut frame, piece.lit, piece, scale, flash);
		}
	}
	frame
}

fn push_piece(
	client: &ClientState,
	frame: &mut UiFrame,
	name: &str,
	piece: &Piece,
	scale: f64,
	alpha: f64,
) {
	let Some(object) = client.textures.borrow_mut().object_for(name) else {
		return;
	};
	let Some(texture) = client.textures.borrow().texture(object) else {
		return;
	};
	let call = ScaledCall {
		x: piece.x * scale,
		y: piece.y * scale,
		width: piece.width * scale,
		height: piece.height * scale,
		tint: Tint::white(alpha),
		skips_off_screen: false,
	};
	if let Some(quad) = draw_texture_scaled(&ElementPlace::WINDOW, &texture, call) {
		frame.push_quad(quad);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_flash_rises_peaks_and_ends() {
		let mut background = TitleBackground::default();
		assert_eq!(background.flash_alpha(1000.0), 0.0);
		background.lightning_marker(1000.0);
		assert_eq!(background.flash_alpha(1050.0), 0.0);
		assert!(background.flash_alpha(1350.0) > 0.4);
		assert!((background.flash_alpha(1000.0 + 600.0) - 1.0).abs() < 1e-9);
		assert_eq!(background.flash_alpha(1000.0 + 2000.0), 0.0);
	}
}
