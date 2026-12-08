//! The painter of the interface: turns the draw list of one interface frame (the quads and clip changes the Lua's draw calls made, from
//! `pz-ui`) into pixels on a texture, as the last pass after the world's passes (spec/ui/render-stage.md G6, G7).
//!
//! - [`plan`]: pure logic: the clip as the draw list leaves it (nesting is intersection; an unpaired set leaks into later frames) and the batches
//!   of quads by picture and clip state; tested without a GPU.
//! - [`vertex`]: the six vertices of a quad.
//! - [`pipelines`], [`pictures`], [`painter`]: the GPU half: one render pass with a stencil for the clip, the pictures uploaded from the install
//!   when first drawn, and [`UiPainter`], which draws a frame onto a texture or onto a new picture that is read back.
//! - [`screen`]: [`UiScreen`], a picture painted frame after frame and read back (harnesses, tests, captures).

pub mod painter;
pub mod pictures;
pub mod pipelines;
pub mod plan;
pub mod screen;
pub mod vertex;

pub use painter::{Background, ModelSource, NoModels, PaintReport, UiPainter};
pub use screen::UiScreen;

// What a program that only hands draw lists to the painter needs, so it depends on this crate alone.
pub use pz_assets::{InterfaceTextures, decode_png};
pub use pz_ui::{DrawItem, ElementId, HostEvent, HostInput, PointerMode, UiFrame, model_element, os_pointer_visible};
