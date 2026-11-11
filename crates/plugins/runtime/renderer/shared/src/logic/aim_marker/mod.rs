//! The aim marker: the ring on the ground at the aim point and the firearm reticle that replaces it (spec `spec/render/aim-ring.md`,
//! ledger `render.aimring.*`). Plain rules over plain data; the picture is laid by the GPU half of the view.
//!
//! - [`marker_kind`]: ring, reticle or none, from the aim state and the options.
//! - [`ring_rectangle`], [`pixel_rect`]: where the ring's picture lies and how the window cuts it.
//! - [`ring_alpha`], [`marker_colour`]: how strongly the ring is drawn and the colour of its pixels.
//! - [`arc_distance`], [`reticle_sprites`]: the reticle's arcs and its tiles.
//! - [`marker_sprite`], [`marker_draw`], [`plan_marker`]: the pictures of one frame's marker.
//! - [`load`]: reading the marker's pictures from the install at run time.

pub mod arc_distance;
pub mod load;
pub mod marker_colour;
pub mod marker_draw;
pub mod marker_kind;
pub mod marker_sprite;
pub mod pixel_rect;
pub mod plan_marker;
pub mod reticle_sprites;
pub mod ring_alpha;
pub mod ring_rectangle;

pub use arc_distance::{
	ARC_START_DISTANCE, NO_TARGET_HIT_CHANCE, approach_arc_distance, target_arc_distance,
};
pub use load::MarkerPictures;
pub use marker_colour::{blend_marker, marker_colour, marker_pixel};
pub use marker_draw::MarkerDraw;
pub use marker_kind::{MarkerKind, MarkerSituation, marker_kind};
pub use marker_sprite::{ArcSide, MarkerPicture, MarkerSprite, SpriteLook};
pub use pixel_rect::PixelRect;
pub use plan_marker::{MarkerInputs, plan_marker};
/// The stock's options the marker reads, re-exported so a view's tests need no dependency of their own.
pub use pz_options::AimMarkerOptions;
pub use reticle_sprites::{reticle_sprites, tile_side};
pub use ring_alpha::ring_alpha;
pub use ring_rectangle::{
	RING_PICTURE_HEIGHT, RING_PICTURE_WIDTH, picture_row_on_window, ring_rectangle,
};
