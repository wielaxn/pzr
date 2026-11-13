//! The frames of the client: the interface update, the interface render and the main menu's frame, in the order of spec/ui/boot-and-flow.md B7
//! and spec/ui/render-stage.md G7. The element rules themselves are `pz-ui`'s; this module calls them over the Lua tables and fires the events
//! that belong to each stage.

mod display_size;
mod fire;
mod frame_report;
mod input_step;
mod interface_render;
mod interface_update;
mod menu_frame;
mod overlays;

pub(crate) use display_size::follow_display;
pub use frame_report::FrameReport;
pub(crate) use input_step::{fire_key_events, process_text_queue, sample_devices};
pub use interface_render::render_interface;
pub use interface_update::{UpdateResult, begin_frame, update_interface};
pub use menu_frame::run_menu_frame;
