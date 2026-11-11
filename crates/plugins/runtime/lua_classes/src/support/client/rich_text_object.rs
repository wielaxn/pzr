//! What a text object (`TextDrawObject`) holds and how it is read and laid out against the client's fonts and textures
//! (spec/ui/fonts-and-text.md F22 to F25).

use std::rc::Rc;
use std::sync::Arc;

use pz_assets::{LoadedFont, ResolvedTexture};
use pz_ui::Quad;
use pz_ui::logic::rich_text::layout::{Layout, Sources, layout};
use pz_ui::logic::rich_text::parse::{Parsed, parse};
use pz_ui::logic::rich_text::quads::{DrawCall, Pictures, draw_rich_text};
use pz_ui::logic::rich_text::settings::RichTextSettings;

use super::ClientState;

/// A text object: how it reads, the string it was given, what that string came to, and the room it takes.
#[derive(Clone, Debug, Default)]
pub struct RichTextObject {
	pub settings: RichTextSettings,
	pub original: String,
	pub parsed: Parsed,
	pub layout: Layout,
	pub enabled: bool,
	pub custom_tag: String,
	pub draw_background: bool,
}

/// The default of the switch that turns the object on (F22).
const ENABLED_AT_START: bool = true;

impl RichTextObject {
	/// A new object with the settings given (F22).
	pub fn new(settings: RichTextSettings) -> RichTextObject {
		RichTextObject {
			settings,
			enabled: ENABLED_AT_START,
			..RichTextObject::default()
		}
	}

	/// `ReadString`: reads the tags of the string and lays the parts out.
	pub fn read_string(
		&mut self,
		state: &ClientState,
		text: &str,
	) {
		self.original = text.to_string();
		self.parsed = parse(text, &self.settings, &|name| image_size(state, name).is_some());
		self.calculate(state);
	}

	/// `calculateDimensions`: lays the parts out again with the settings now in force.
	pub fn calculate(
		&mut self,
		state: &ClientState,
	) {
		let font = |name: &str| state.fonts.borrow().font(name);
		let size = |name: &str| image_size(state, name);
		self.layout = layout(
			&self.parsed.parts,
			&self.settings,
			&Sources {
				font: &font,
				image_size: &size,
			},
		);
	}

	/// The text without its tags: the text parts in order.
	pub fn unformatted(&self) -> String {
		self.parsed
			.parts
			.iter()
			.filter_map(|part| match part {
				pz_ui::logic::rich_text::parse::Part::Text {
					text,
					..
				} => Some(text.as_str()),
				_ => None,
			})
			.collect()
	}

	/// The quads of the object drawn at a position with an alpha (F24).
	pub fn quads(
		&self,
		state: &ClientState,
		x: f64,
		y: f64,
		alpha: f64,
		outlined: bool,
	) -> Vec<Quad> {
		let font = |name: &str| -> Option<Arc<LoadedFont>> { state.fonts.borrow().font(name) };
		let texture = |name: &str| -> Option<Rc<ResolvedTexture>> {
			let mut textures = state.textures.borrow_mut();
			let object = textures.object_for(name)?;
			textures.texture(object)
		};
		let (width, height) = state.screen.get();
		let call = DrawCall {
			x,
			y,
			alpha,
			screen: (width as i32, height as i32),
			backdrop: self.draw_background,
			outlined,
		};
		draw_rich_text(
			&self.layout,
			&self.settings,
			&Pictures {
				font: &font,
				texture: &texture,
			},
			call,
		)
	}
}

/// The size of the texture a name stands for, when the install has it.
fn image_size(
	state: &ClientState,
	name: &str,
) -> Option<(i32, i32)> {
	let mut textures = state.textures.borrow_mut();
	let object = textures.object_for(name)?;
	let size = textures.size(object)?;
	Some((size.width, size.height))
}
