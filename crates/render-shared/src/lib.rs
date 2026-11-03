//! The renderer core that needs no graphics card: scene files, the projection, sidecars, the squares and sprites
//! of the world as the map files place them, and the frame description a GPU view draws. Anything that touches
//! a GPU lives in `pz-render-vanilla` (and later the enhanced view).
//!
//! - [`projection`]: world to screen, the camera, sprite placement (spec `spec/render/projection.md`).
//! - [`scene`]: the scene file and its shots (docs/dev/tool-formats.md section 1).
//! - [`sidecar`]: the JSON next to every rendered picture.
//! - [`frame`]: the sprites and atlas of one picture, ready for a GPU view.
//! - [`world`]: squares from the map files, the field of view and the levels drawn.
//! - [`sprites`]: sprite images and their depth levels, read from the packs.

pub mod frame;
pub mod output;
pub mod projection;
pub mod scene;
pub mod sidecar;
pub mod sprites;
pub mod world;
