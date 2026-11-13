//! The title screen's video (spec/ui/video.md VD11, VD12, VD20): `title_screen_background.bik` fitted to the window at 16 to 9 and centred over a black
//! fill, looping at the file's rate from its first draw; when the menu is left it fades to black over 250 ms and is closed.

use pz_lua_classes::support::client::ClientState;
use pz_ui::logic::draw::texture_plain::{ScaledCall, draw_texture_scaled};
use pz_ui::{ElementPlace, Tint, UiFrame};

const TITLE_VIDEO: &str = "title_screen_background.bik";
const TITLE_VIDEO_SIZE: (u32, u32) = (1920, 1080);
/// The picture is fitted at this aspect: 16 wide to 9 high.
const ASPECT_WIDTH: f32 = 16.0;
const ASPECT_HEIGHT: f32 = 9.0;
/// The black overlay that fades in when the menu is left reaches full black after this long.
const FADE_OUT_MS: f64 = 250.0;
const OPTION_DO_VIDEO_EFFECTS: &str = "doVideoEffects";
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Where the video is in its life.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Life {
	/// Not asked for yet.
	#[default]
	NotOpened,
	/// Open and drawn at every frame of the menu: the texture object of the video.
	Playing(usize),
	/// The menu was left at this time; the video fades out.
	Leaving(usize, f64),
	/// Closed, or never available: the still picture is drawn (VD20).
	Done,
}

/// The title video's state in the machine.
#[derive(Clone, Debug, Default)]
pub struct TitleVideo {
	life: Life,
}

impl TitleVideo {
	/// The draw list of the video for a frame of the menu, or none when the still picture is to be drawn: the option is off, the runtime is missing
	/// or the file does not open (VD20). The first call asks for the video.
	pub fn menu_frame(
		&mut self,
		client: &ClientState,
		now_ms: f64,
	) -> Option<UiFrame> {
		if !client.options.borrow().flag(OPTION_DO_VIDEO_EFFECTS) {
			return None;
		}
		if self.life == Life::NotOpened {
			self.life = open_title_video(client).map_or(Life::Done, Life::Playing);
		}
		match self.life {
			Life::Playing(object) => Some(draw_video(client, object, now_ms, 1.0)),
			_ => None,
		}
	}

	/// The menu was left.
	pub fn leave(
		&mut self,
		now_ms: f64,
	) {
		if let Life::Playing(object) = self.life {
			self.life = Life::Leaving(object, now_ms);
		}
	}

	/// The texture object of the title video while it still exists, so that the loading screen's closing of the Lua's videos leaves it alone.
	pub fn object(&self) -> Option<usize> {
		match self.life {
			Life::Playing(object) | Life::Leaving(object, _) => Some(object),
			_ => None,
		}
	}

	/// The draw list while the video fades out after the menu was left: the video keeps playing under a black overlay that grows to full black in
	/// 250 ms, then the video is closed. None when no video is fading.
	pub fn leaving_frame(
		&mut self,
		client: &ClientState,
		now_ms: f64,
	) -> Option<UiFrame> {
		let Life::Leaving(object, started_ms) = self.life else {
			return None;
		};
		let black = ((now_ms - started_ms) / FADE_OUT_MS).clamp(0.0, 1.0);
		if black >= 1.0 {
			client.video.borrow_mut().close(object);
			self.life = Life::Done;
			return None;
		}
		Some(draw_video(client, object, now_ms, 1.0 - black))
	}
}

fn open_title_video(client: &ClientState) -> Option<usize> {
	let install = client.install.borrow().clone()?;
	let mut video = client.video.borrow_mut();
	let object = video.open_video(
		&install,
		&mut client.textures.borrow_mut(),
		TITLE_VIDEO,
		TITLE_VIDEO_SIZE,
	);
	for note in video.take_notes() {
		client.log_line(note);
	}
	object
}

/// The video's rectangle: the window fitted at 16 to 9 and centred, whole pixels (VD11).
fn fitted_rectangle(screen: (u32, u32)) -> (f64, f64, f64, f64) {
	let (window_width, window_height) = (screen.0 as i32, screen.1 as i32);
	let scale = (window_width as f32 / ASPECT_WIDTH).min(window_height as f32 / ASPECT_HEIGHT);
	let width = (scale * ASPECT_WIDTH) as i32;
	let height = (scale * ASPECT_HEIGHT) as i32;
	let x = (window_width - width) / 2;
	let y = (window_height - height) / 2;
	(f64::from(x), f64::from(y), f64::from(width), f64::from(height))
}

/// One frame of the video: the clock is asked for the frame of this draw, then the current picture is drawn at the fitted rectangle. The black
/// fill behind it is the cleared window; an alpha below 1 lets that black show through, which is the fade of VD11.
fn draw_video(
	client: &ClientState,
	object: usize,
	now_ms: f64,
	alpha: f64,
) -> UiFrame {
	let mut frame = UiFrame::default();
	if let Some(clip) = client.video.borrow().clip(object) {
		clip.tick(now_ms / MILLISECONDS_PER_SECOND);
	}
	let Some(texture) = client.textures.borrow().texture(object) else {
		return frame;
	};
	let (x, y, width, height) = fitted_rectangle(client.screen.get());
	let call = ScaledCall {
		x,
		y,
		width,
		height,
		tint: Tint::white(alpha),
		skips_off_screen: false,
	};
	if let Some(quad) = draw_texture_scaled(&ElementPlace::WINDOW, &texture, call) {
		frame.push_quad(quad);
	}
	frame
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_picture_is_fitted_at_sixteen_to_nine_and_centred() {
		assert_eq!(fitted_rectangle((1280, 720)), (0.0, 0.0, 1280.0, 720.0));
		assert_eq!(fitted_rectangle((1920, 1080)), (0.0, 0.0, 1920.0, 1080.0));
		assert_eq!(fitted_rectangle((1000, 800)), (0.0, 119.0, 1000.0, 562.0));
	}
}
