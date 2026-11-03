//! Runtime decoding of the install's image data. So far: texture packs (spec `spec/data/texture-packs.md`).
//!
//! - [`texture_pack`]: the pack container, its pages and named sub-textures (C1 to C6).
//! - [`depth_map`]: the depth pictures of the tile sprites (spec `spec/render/draw-order.md` D1).
//! - [`image`]: page images decoded to 8-bit straight-alpha RGBA and sub-textures cut out of them (D1 to D3).
//!
//! Nothing here uploads to a GPU; drawing (D4) belongs to the renderer.

pub mod depth_map;
pub mod image;
pub mod texture_pack;

pub use depth_map::{DEPTH_CELL_HEIGHT, DEPTH_CELL_WIDTH, DepthMap, decode_depth_map};
pub use image::{ImageError, RgbaImage, decode_png, sub_texture_pixels};
pub use texture_pack::{PackError, PackPage, SubTexture, read_texture_pack};
