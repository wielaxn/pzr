//! The vision polygon: the faint shadow cast from the player's exact position behind what blocks his sight and outside his view cone
//! (`spec/render/vision-darkening.md` VD7). Track P (see `ported/mod.rs`). It lies on the floors of the player's level only: the floor pixels the
//! shadow covers are darkened by a fixed fraction, the edge of the shadow is hard, drawn at half the window's resolution.
//!
//! - [`geometry`]: the shadow triangles on the map, from the player's place, the sight-blocking edges and squares and the cone.
//! - [`casters`]: what blocks sight in an area of a level, read from the world.
//! - [`cast`]: the polygon cast for one camera and one look, for a pass of a host that shows a held canvas.
//! - [`raster`]: the triangles drawn into a half-resolution coverage mask over the window.

pub mod casters;
pub mod cast;
pub mod geometry;
pub mod raster;

pub use cast::{Looker, PolygonPicture, cast_polygon, cone_of_look, polygon_for_view, polygon_for_view_looking, polygon_triangles};
pub use casters::ShadowCasters;
pub use geometry::{Cone, Triangle, shadow_triangles};
pub use raster::VisionShadow;

/// The strength of the polygon's black per step of the client option `viewConeOpacity`: a stock capture pair (polygon on and off, lighting off in both)
/// gives 0.922 of the picture's brightness inside the shadow at the default 3, which the final pass's contrast makes of 1 - 3 x 0.022.
pub const ALPHA_PER_OPACITY_STEP: f32 = 0.022;
/// The option's default (0 to 5, a file-only option).
pub const DEFAULT_VIEW_CONE_OPACITY: f32 = 3.0;
