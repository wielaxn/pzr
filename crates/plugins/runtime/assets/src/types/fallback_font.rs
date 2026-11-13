use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use super::loaded_font::LoadedFont;
use crate::logic::font_loading::load_font;
use crate::logic::interface_textures::InterfaceTextures;

/// One font of a fallback chain: its files are known when the chain is made, and the description file is read the first time a glyph is asked
/// of it. The CJK fonts are large (over a million characters of text each), and most runs never draw a character that needs one.
#[derive(Debug)]
pub struct FallbackFont {
	install: PathBuf,
	textures: Arc<InterfaceTextures>,
	description: PathBuf,
	image: Option<PathBuf>,
	loaded: OnceLock<LoadedFont>,
}

impl FallbackFont {
	/// A font of the install that is not read yet.
	pub fn new(
		install: PathBuf,
		textures: Arc<InterfaceTextures>,
		description: PathBuf,
		image: Option<PathBuf>,
	) -> FallbackFont {
		FallbackFont {
			install,
			textures,
			description,
			image,
			loaded: OnceLock::new(),
		}
	}

	/// A font that is already read (for a chain made from fonts in memory).
	pub fn already_read(font: LoadedFont) -> FallbackFont {
		FallbackFont {
			install: PathBuf::new(),
			textures: Arc::default(),
			description: PathBuf::new(),
			image: None,
			loaded: OnceLock::from(font),
		}
	}

	/// The font, read on the first call.
	pub fn font(&self) -> &LoadedFont {
		self.loaded.get_or_init(|| {
			load_font(&self.install, &self.textures, &self.description, self.image.as_deref())
		})
	}
}
