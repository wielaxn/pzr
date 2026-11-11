//! Turning the draw list into steps the GPU can run: quads grouped by picture and clip state, and the changes of the clip as marks in the
//! stencil. Pure logic: nothing here touches the GPU, so the rules are tested without one.

pub mod clip_shape;
pub mod clip_state;
pub mod draw_state;
pub mod frame_plan;
pub mod step;
