//! The renderer core that needs no graphics card: scene files, the projection, sidecars, the squares and sprites
//! of the world as the map files place them, and the frame description a GPU view draws. Anything that touches
//! a GPU lives in `pz-render-vanilla` (and later the enhanced view).
//!
//! - [`projection`]: world to screen, the camera, sprite placement (spec `spec/render/projection.md`).
//! - [`scene`]: the scene file and its shots (docs/dev/tool-formats.md section 1).
//! - [`sidecar`]: the JSON next to every rendered picture.
//! - [`frame`]: the sprites and atlas of one picture, ready for a GPU view.
//! - [`gpu`]: the GPU device every view draws on.
//! - [`view`]: the interface a program uses to have the world drawn: the view trait, the description, the target.
//! - [`world`]: squares from the map files, the field of view and the levels drawn.
//! - [`sprites`]: sprite images and their depth levels, read from the packs.
//! - [`rules`]: one switch per faithful quirk of the stock picture.
//! - [`stopwatch`]: phase times for the client's timing log.

/// The settings crate, re-exported so a view or a harness can resolve the render switches without a dependency of its own.
pub use pz_settings as settings;

pub mod fast_hash;
pub mod frame;
pub mod gpu;
pub mod output;
pub mod projection;
pub mod rules;
pub mod scene;
pub mod sidecar;
pub mod sprites;
pub mod stopwatch;
pub mod switches;
pub mod view;
pub mod world;
