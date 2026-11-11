use super::bitmap_font::BitmapFont;
use super::resolved_texture::ResolvedTexture;

/// A font with its page images known to the picture table: what drawing text needs.
#[derive(Clone, Debug, Default)]
pub struct LoadedFont {
	pub font: BitmapFont,
	/// The texture of each page, by page number (a font page can be a sub-texture of an interface pack, whose frame is cut down to its
	/// trimmed picture); a page whose file is missing has none.
	pub pages: Vec<Option<ResolvedTexture>>,
}
