//! The quads of a drawn text object (spec/ui/fonts-and-text.md F24).
//!
//! The object is aligned against the position by its horizontal mode, each line by its own width; it is not drawn when it lies more than 20 pixels
//! outside the screen. A part is drawn at its line's left end plus the widths of the parts before it, and `line height / 2 - part height / 2` below
//! the line's top. With an outline each text part is first drawn four times in the outline colour, one pixel off in each diagonal direction. A coloured
//! part uses the colour of its tag with the draw's alpha, other text the object's own colour.

use std::rc::Rc;
use std::sync::Arc;

use pz_assets::{LoadedFont, ResolvedTexture};

use super::layout::{Layout, Line, Placed};
use super::parse::Part;
use super::settings::{Alignment, RichTextSettings};
use crate::logic::draw::quad_builder::rectangle_quad;
use crate::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use crate::logic::draw::texture_plain::{ScaledCall, draw_texture_scaled};
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// How far outside the screen the object may lie and still be drawn (F24).
const OFF_SCREEN_MARGIN: i32 = 20;
/// The offsets of the four outline copies of a text part (F24).
const OUTLINE_OFFSETS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)];
/// The alpha of the black backdrop behind an object (F24).
const BACKDROP_ALPHA: f64 = 0.4;
/// The channel range the colours of a text object are written in.
const CHANNEL_MAX: f64 = 255.0;

/// A draw of a laid out object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawCall {
	pub x: f64,
	pub y: f64,
	/// The alpha of the draw, 0 to 1.
	pub alpha: f64,
	/// The window size, for the rule that leaves an object off the screen out.
	pub screen: (i32, i32),
	/// Whether a black backdrop is drawn first.
	pub backdrop: bool,
	/// Whether each text part is drawn in the outline colour first.
	pub outlined: bool,
}

/// What the drawing asks the host for: the font of a name and the texture of a name.
pub struct Pictures<'a> {
	pub font: &'a dyn Fn(&str) -> Option<Arc<LoadedFont>>,
	pub texture: &'a dyn Fn(&str) -> Option<Rc<ResolvedTexture>>,
}

/// The quads of a drawn object.
pub fn draw_rich_text(
	layout: &Layout,
	settings: &RichTextSettings,
	pictures: &Pictures<'_>,
	call: DrawCall,
) -> Vec<Quad> {
	let top = call.y as i32;
	if is_outside_screen(layout, settings.alignment, call.x as i32, top, call.screen) {
		return Vec::new();
	}
	let mut quads = Vec::new();
	if call.backdrop {
		quads.extend(backdrop(layout, settings.alignment, call));
	}
	let mut line_top = f64::from(top);
	for line in &layout.lines {
		let left = line_left(settings.alignment, call.x, line.width);
		quads.extend(draw_line(line, left, line_top, settings, pictures, call));
		line_top += f64::from(line.height);
	}
	quads
}

/// The left end of a line aligned against `x` by its own width (F24).
fn line_left(
	alignment: Alignment,
	x: f64,
	width: i32,
) -> f64 {
	match alignment {
		Alignment::Left => x,
		Alignment::Centre => x - f64::from(width / 2),
		Alignment::Right => x - f64::from(width),
	}
}

/// F24: the object is not drawn when it is more than 20 pixels outside the screen on any side.
fn is_outside_screen(
	layout: &Layout,
	alignment: Alignment,
	x: i32,
	top: i32,
	screen: (i32, i32),
) -> bool {
	let left = line_left(alignment, f64::from(x), layout.width) as i32;
	left + layout.width < -OFF_SCREEN_MARGIN
		|| left > screen.0 + OFF_SCREEN_MARGIN
		|| top + layout.height < -OFF_SCREEN_MARGIN
		|| top > screen.1 + OFF_SCREEN_MARGIN
}

fn backdrop(
	layout: &Layout,
	alignment: Alignment,
	call: DrawCall,
) -> Option<Quad> {
	let colour =
		crate::logic::draw::colour::colour_bytes(Tint::new(0.0, 0.0, 0.0, BACKDROP_ALPHA))?;
	let left = line_left(alignment, call.x, layout.width) as f32;
	let top = call.y as f32;
	Some(rectangle_quad(
		left,
		top,
		left + layout.width as f32,
		top + layout.height as f32,
		colour,
		None,
	))
}

fn draw_line(
	line: &Line,
	left: f64,
	top: f64,
	settings: &RichTextSettings,
	pictures: &Pictures<'_>,
	call: DrawCall,
) -> Vec<Quad> {
	let mut quads = Vec::new();
	let mut pen = left;
	for placed in &line.parts {
		let part_top = top + f64::from(line.height / 2 - placed.height / 2);
		quads.extend(draw_part(placed, (pen, part_top), settings, pictures, call));
		pen += f64::from(placed.width);
	}
	quads
}

fn draw_part(
	placed: &Placed,
	at: (f64, f64),
	settings: &RichTextSettings,
	pictures: &Pictures<'_>,
	call: DrawCall,
) -> Vec<Quad> {
	let alpha = call.alpha;
	match &placed.part {
		Part::Text {
			text,
			font,
			colour,
		} => {
			let Some(font) = (pictures.font)(font) else {
				return Vec::new();
			};
			let tint = unit_tint(colour.unwrap_or(settings.default_colour), alpha);
			let mut quads = Vec::new();
			let outline = settings.outline;
			if call.outlined {
				let outline_tint = Tint::new(
					f64::from(outline[0]) / CHANNEL_MAX,
					f64::from(outline[1]) / CHANNEL_MAX,
					f64::from(outline[2]) / CHANNEL_MAX,
					f64::from(outline[3]) / CHANNEL_MAX * alpha,
				);
				for (dx, dy) in OUTLINE_OFFSETS {
					quads.extend(text_at(&font, text, (at.0 + dx, at.1 + dy), outline_tint));
				}
			}
			quads.extend(text_at(&font, text, at, tint));
			quads
		}
		Part::Image {
			name,
			tint,
			..
		} => {
			let Some(texture) = (pictures.texture)(name) else {
				return Vec::new();
			};
			let tint = unit_tint(tint.unwrap_or([255; 3]), alpha);
			draw_texture_scaled(
				&ElementPlace::WINDOW,
				&texture,
				ScaledCall {
					x: at.0,
					y: at.1,
					width: f64::from(placed.width),
					height: f64::from(placed.height),
					tint,
					skips_off_screen: false,
				},
			)
			.into_iter()
			.collect()
		}
		Part::LineBreak => Vec::new(),
	}
}

fn text_at(
	font: &LoadedFont,
	text: &str,
	at: (f64, f64),
	tint: Tint,
) -> Vec<Quad> {
	let call = TextCall {
		x: at.0,
		y: at.1,
		tint,
		anchor: TextAnchor::Left,
		skips_off_screen: false,
	};
	draw_text(&ElementPlace::WINDOW, font, text, call)
}

/// A colour of channels 0 to 255 with an alpha as a tint.
fn unit_tint(
	rgb: [u8; 3],
	alpha: f64,
) -> Tint {
	Tint::new(
		f64::from(rgb[0]) / CHANNEL_MAX,
		f64::from(rgb[1]) / CHANNEL_MAX,
		f64::from(rgb[2]) / CHANNEL_MAX,
		alpha,
	)
}
