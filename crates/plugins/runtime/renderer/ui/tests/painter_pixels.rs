//! The painter on a real device: flat quads over a cleared picture, the clip as a stencil (nesting, clearing, the leak into the next frame), and
//! the blend (spec/ui/drawing.md D6, D9, D30). A test is skipped with a message when no Vulkan adapter, not even a software one, can be opened.

use pz_assets::InterfaceTextures;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiPainter;
use pz_ui::{ClipEdit, DrawItem, PixelRect, Quad, UiFrame};

const SIZE: (u32, u32) = (160, 120);
const BLACK: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

fn device() -> Option<GpuContext> {
	match GpuContext::open(AdapterPreference::Automatic) {
		Ok(context) => Some(context),
		Err(why) => {
			eprintln!("skipped: no GPU adapter ({why})");
			None
		}
	}
}

fn rectangle(
	x: f32,
	y: f32,
	width: f32,
	height: f32,
	colour: [u8; 4],
) -> DrawItem {
	DrawItem::Quad(Quad {
		corners: [[x, y], [x + width, y], [x + width, y + height], [x, y + height]],
		uvs: [[0.0; 2]; 4],
		colour,
		picture: None,
	})
}

fn clip(
	x: i32,
	y: i32,
	width: i32,
	height: i32,
) -> DrawItem {
	DrawItem::Clip(ClipEdit::Rectangle(PixelRect {
		x,
		y,
		width,
		height,
	}))
}

fn pixel(
	picture: &pz_render_shared::output::Picture,
	x: u32,
	y: u32,
) -> [u8; 3] {
	let at = ((y * picture.width + x) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

fn paint(
	painter: &mut UiPainter,
	items: Vec<DrawItem>,
) -> pz_render_shared::output::Picture {
	painter
		.paint_to_picture(
			&UiFrame {
				items,
			},
			&InterfaceTextures::default(),
			SIZE,
			BLACK,
		)
		.expect("the picture is read back")
}

/// D6 and D33: a quad with whole-pixel corners covers exactly the pixels between them.
#[test]
fn a_flat_quad_covers_the_pixels_between_its_corners() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let picture = paint(&mut painter, vec![rectangle(10.0, 20.0, 30.0, 10.0, [255, 0, 0, 255])]);
	assert_eq!(pixel(&picture, 10, 20), [255, 0, 0]);
	assert_eq!(pixel(&picture, 39, 29), [255, 0, 0]);
	assert_eq!(pixel(&picture, 40, 29), [0, 0, 0]);
	assert_eq!(pixel(&picture, 39, 30), [0, 0, 0]);
	assert_eq!(pixel(&picture, 9, 20), [0, 0, 0]);
}

/// D6: a negative width gives a quad that runs backwards and covers the pixels from x + w to x - 1.
#[test]
fn a_mirrored_quad_covers_the_pixels_before_its_origin() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let picture = paint(&mut painter, vec![rectangle(130.0, 10.0, -20.0, 10.0, [255, 0, 0, 255])]);
	assert_eq!(pixel(&picture, 110, 10), [255, 0, 0]);
	assert_eq!(pixel(&picture, 129, 19), [255, 0, 0]);
	assert_eq!(pixel(&picture, 130, 10), [0, 0, 0]);
	assert_eq!(pixel(&picture, 109, 10), [0, 0, 0]);
}

/// D9 as measured: white at alpha 0.5 (byte 127) over black is 127; over the same colour again it is 190 (within one of the formula with the byte alpha).
#[test]
fn a_half_transparent_quad_blends_over_what_is_there() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let picture = paint(
		&mut painter,
		vec![
			rectangle(0.0, 0.0, 10.0, 10.0, [255, 255, 255, 127]),
			rectangle(0.0, 0.0, 5.0, 10.0, [255, 255, 255, 127]),
		],
	);
	let once = pixel(&picture, 7, 5)[0];
	let twice = pixel(&picture, 2, 5)[0];
	assert!((i32::from(once) - 127).abs() <= 1, "once {once}");
	assert!((i32::from(twice) - 190).abs() <= 1, "twice {twice}");
}

/// D30 as measured: nested clips are the intersection, a clear returns to the outer clip, and the last clear turns the test off.
#[test]
fn nested_clips_intersect_and_a_clear_restores_the_outer_clip() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let white = [255, 255, 255, 255];
	let everything = rectangle(0.0, 0.0, 160.0, 120.0, white);
	let picture = paint(
		&mut painter,
		vec![
			clip(20, 20, 60, 60),
			clip(50, 50, 60, 60),
			everything,
			DrawItem::Clip(ClipEdit::Clear),
			rectangle(0.0, 100.0, 160.0, 10.0, [255, 0, 0, 255]),
			rectangle(0.0, 0.0, 160.0, 10.0, [0, 0, 255, 255]),
			DrawItem::Clip(ClipEdit::Clear),
			rectangle(0.0, 110.0, 160.0, 10.0, [0, 255, 0, 255]),
		],
	);
	// The intersection (50..80)^2 is white; the rest of either rectangle is not.
	assert_eq!(pixel(&picture, 50, 50), white[..3]);
	assert_eq!(pixel(&picture, 79, 79), white[..3]);
	assert_eq!(pixel(&picture, 80, 79), [0, 0, 0]);
	assert_eq!(pixel(&picture, 49, 60), [0, 0, 0]);
	// After one clear the outer clip (20..80)^2 is back: the red bar at row 100 is outside it, the blue bar at row 0 too.
	assert_eq!(pixel(&picture, 30, 105), [0, 0, 0]);
	assert_eq!(pixel(&picture, 30, 5), [0, 0, 0]);
	// After the last clear nothing is clipped.
	assert_eq!(pixel(&picture, 30, 115), [0, 255, 0]);
}

/// D30: inside the outer clip but outside the inner one, a draw after the inner clear is visible again.
#[test]
fn a_draw_after_the_inner_clear_is_inside_the_outer_clip_only() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let picture = paint(
		&mut painter,
		vec![
			clip(20, 20, 60, 60),
			clip(50, 50, 60, 60),
			DrawItem::Clip(ClipEdit::Clear),
			rectangle(0.0, 0.0, 160.0, 120.0, [255, 255, 255, 255]),
			DrawItem::Clip(ClipEdit::Clear),
		],
	);
	assert_eq!(pixel(&picture, 25, 25), [255, 255, 255]);
	assert_eq!(pixel(&picture, 79, 79), [255, 255, 255]);
	assert_eq!(pixel(&picture, 80, 80), [0, 0, 0]);
	assert_eq!(pixel(&picture, 15, 25), [0, 0, 0]);
}

/// D30 as measured: a set that is never cleared draws its own frame, and then every later frame is black, until a balanced pair runs.
#[test]
fn an_unpaired_clip_blacks_out_the_following_frames_until_a_balanced_pair() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let red = [255, 0, 0, 255];
	let first =
		paint(&mut painter, vec![clip(60, 40, 40, 40), rectangle(0.0, 0.0, 160.0, 120.0, red)]);
	assert_eq!(pixel(&first, 70, 50), [255, 0, 0]);
	assert_eq!(pixel(&first, 10, 10), [0, 0, 0]);
	let second = paint(&mut painter, vec![rectangle(0.0, 0.0, 160.0, 120.0, red)]);
	assert!(
		second.rgba.as_chunks::<4>().0.iter().all(|p| p[..3] == [0, 0, 0]),
		"the leaked clip should hide everything"
	);
	let balanced = paint(&mut painter, vec![clip(0, 0, 10, 10), DrawItem::Clip(ClipEdit::Clear)]);
	assert!(balanced.rgba.as_chunks::<4>().0.iter().all(|p| p[..3] == [0, 0, 0]));
	let restored = paint(&mut painter, vec![rectangle(0.0, 0.0, 160.0, 120.0, red)]);
	assert_eq!(pixel(&restored, 100, 100), [255, 0, 0]);
}

/// D30: suspend turns the clip off for what follows, resume puts it back.
#[test]
fn a_suspended_clip_lets_everything_through() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let white = [255, 255, 255, 255];
	let picture = paint(
		&mut painter,
		vec![
			clip(60, 40, 40, 40),
			DrawItem::Clip(ClipEdit::Suspend),
			rectangle(0.0, 0.0, 20.0, 20.0, white),
			DrawItem::Clip(ClipEdit::Resume),
			rectangle(0.0, 20.0, 20.0, 20.0, white),
			DrawItem::Clip(ClipEdit::Clear),
		],
	);
	assert_eq!(pixel(&picture, 5, 5), [255, 255, 255]);
	assert_eq!(pixel(&picture, 5, 25), [0, 0, 0]);
}

/// D33 as measured: a pixel whose centre is exactly on the left or top edge of a quad is covered, on the right or bottom edge it is not (the
/// half-pixel destination of a sub-texture, the sheared edge of a line).
#[test]
fn a_pixel_centre_on_the_left_or_top_edge_is_covered_and_on_the_right_or_bottom_edge_is_not() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let picture =
		paint(&mut painter, vec![rectangle(10.5, 20.5, 10.0, 10.0, [255, 255, 255, 255])]);
	assert_eq!(pixel(&picture, 10, 20), [255, 255, 255], "left and top edge");
	assert_eq!(pixel(&picture, 19, 29), [255, 255, 255], "last covered pixel");
	assert_eq!(pixel(&picture, 20, 25), [0, 0, 0], "right edge");
	assert_eq!(pixel(&picture, 15, 30), [0, 0, 0], "bottom edge");
	assert_eq!(pixel(&picture, 9, 25), [0, 0, 0]);
}

/// D22 as measured: the horizontal line (20,20)-(120,20) of thickness 1 is the quad (21,19), (121,19), (119,21), (19,21); it covers row 19 from
/// column 20 to 119 and row 20 from column 19 to 118, a hundred pixels each (a pixel centre on the slanted left edge is covered).
#[test]
fn a_sheared_line_quad_covers_the_pixels_the_oracle_measured() {
	let Some(context) = device() else {
		return;
	};
	let mut painter = UiPainter::new(&context);
	let line = DrawItem::Quad(Quad {
		corners: [[21.0, 19.0], [121.0, 19.0], [119.0, 21.0], [19.0, 21.0]],
		uvs: [[0.0; 2]; 4],
		colour: [255, 255, 255, 255],
		picture: None,
	});
	// The same on a window of the usual size, where the vertex arithmetic has less room.
	let picture = painter
		.paint_to_picture(
			&UiFrame {
				items: vec![line],
			},
			&InterfaceTextures::default(),
			(1280, 720),
			BLACK,
		)
		.expect("the picture is read back");
	let row = |y: u32| -> (u32, u32) {
		let lit: Vec<u32> =
			(0..picture.width).filter(|x| pixel(&picture, *x, y)[0] > 128).collect();
		(*lit.first().unwrap_or(&0), *lit.last().unwrap_or(&0))
	};
	assert_eq!(row(19), (20, 119));
	assert_eq!(row(20), (19, 118));
}

/// G12 as measured: with the interface drawn into a picture of its own at `uiRenderFPS` 10 and a game at 60 frames a second, the interface is drawn
/// 10 times in 60 frames, and the frames between show the picture of the last redraw.
#[test]
fn a_throttled_screen_shows_the_last_redraw_between_redraws() {
	let Some(context) = device() else {
		return;
	};
	let mut screen = pz_render_ui::UiScreen::new(&context, (32, 32));
	let mut shades = Vec::new();
	for frame in 0..60u8 {
		let shade = frame.saturating_mul(4);
		let items = vec![rectangle(0.0, 0.0, 32.0, 32.0, [shade, shade, shade, 255])];
		screen.paint_throttled(
			&UiFrame {
				items,
			},
			&InterfaceTextures::default(),
			60.0,
			10.0,
		);
		shades.push(screen.read_back().expect("read back").rgba[0]);
	}
	// The first redraw is due after the accumulator has grown to the interval, the sixth frame; the screen is blank until then.
	let mut changes = shades.clone();
	changes.dedup();
	assert_eq!(changes.len() - 1, 10, "{shades:?}");
	assert!(shades[..5].iter().all(|shade| *shade == 0));
	assert_eq!(shades[5], shades[10]);
}
