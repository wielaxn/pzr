//! The rules that turn the Lua's draw calls into quads: whole-pixel cuts, colour bytes, the placement of rectangles, textures, lines and text
//! (spec/ui/drawing.md D1 to D29, spec/ui/fonts-and-text.md F7 to F13). Each function is one rule; the calls themselves are made by the Lua
//! classes of the host.

pub mod colour;
pub mod cut;
pub mod overlays;
pub mod player_viewport;
pub mod quad_builder;
pub mod rectangle;
pub mod shapes;
pub mod skip;
pub mod text_measure;
pub mod text_quads;
pub mod text_wrap;
pub mod texture_fitted;
pub mod texture_partial;
pub mod texture_pieces;
pub mod texture_plain;

#[cfg(test)]
mod test_texture;
