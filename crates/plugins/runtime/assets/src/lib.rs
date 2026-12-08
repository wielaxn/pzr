//! Assets: the install's image data, decoded when the renderer asks for it. So far texture packs (spec `spec/data/texture-packs.md`).
//!
//! - [`logic`]: the pack container with its pages and named sub-textures (C1 to C6), page images decoded to 8-bit straight-alpha RGBA
//!   with sub-textures cut out of them (D1 to D3), and the depth pictures of the tile sprites (`spec/render/draw-order.md` D1). Pure
//!   functions over bytes.
//! - [`ecs`]: [`AssetsPlugin`] and the [`TexturePacks`] resource it inserts.
//!
//! Nothing here uploads to a GPU; drawing (D4) belongs to the renderer.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::plugin::AssetsPlugin;
pub use ecs::resources::texture_packs::{SubTextureRef, TexturePacks};
pub use logic::bitmap_font_file::parse_bitmap_font;
pub use logic::builtin_font::{
	BUILTIN_FONT_NAMES, BUILTIN_SCALES, LINE_HEIGHT_AT_SCALE_1, builtin_bitmap_font, register_builtin_fonts,
};
pub use logic::depth_map::{
	DEPTH_CELL_HEIGHT, DEPTH_CELL_WIDTH, DepthPixels, DepthSize, DepthWindow, decode_depth_windows,
	depth_picture_size,
};
pub use logic::fallback_glyphs::add_fallback_glyphs;
pub use logic::font_list::parse_font_list;
pub use logic::font_loading::{
	find_install_file, language_has_font_list, load_font_set, load_normal_font,
};
pub use logic::image::{ImageError, RgbaImage, cut_sub_textures, decode_png, sub_texture_pixels};
pub use logic::interface_textures::{INTERFACE_PACKS, InterfaceTextures, LIVE_PICTURE_BASE, TextureSize};
pub use logic::texture_pack::{PackError, PackFile, PackPage, SubTexture, read_range, read_texture_pack};
pub use logic::tile_packs::TILE_PACKS;
pub use types::bitmap_font::BitmapFont;
pub use types::builtin_font_page::BuiltinFontPage;
pub use types::fallback_chain::{FallbackChain, FallbackGlyph};
pub use types::fallback_font::FallbackFont;
pub use types::font_entry::FontEntry;
pub use types::font_set::{DEFAULT_FONT, FontSet};
pub use types::glyph::Glyph;
pub use types::live_picture::{LivePicture, LivePictureFrame};
pub use types::loaded_font::LoadedFont;
pub use types::picture_id::PictureId;
pub use types::picture_source::PictureSource;
pub use types::resolved_texture::ResolvedTexture;
pub use types::texture_region::TextureRegion;
