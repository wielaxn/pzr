//! The interface plugin. The shipped interface Lua builds every window, button and list as an element of an engine-owned tree; this crate
//! owns that tree. It holds the pure part: the elements with their state, the child lists, the root list with its deferred changes, the
//! absolute positions, hit tests, and the frame: the update (tick gate, root reorder, resize pass) and the render order, which call the
//! Lua table of each element through [`ElementCallbacks`] (spec/ui/element-tree.md, rules T1 to T25, T30 to T33). The drawing and the input
//! routing are the steps that follow (roadmap, interface steps U2 to U4).
//!
//! The crate is laid out like the other plugins: `logic` is the pure part, `types` the plain data.

pub mod logic;
pub mod types;

pub use logic::render::{render_element, render_roots};
pub use logic::resize::run_resize_pass;
pub use logic::root_order::{OBJECT_TOOLTIP_CLASS, ParentedRoot, reorder_roots};
pub use logic::tree::UiTree;
pub use logic::update::{begin_update, update_element, update_interface, update_roots};
pub use types::anchors::Anchors;
pub use types::click_mark::ClickMark;
pub use types::clip_edit::ClipEdit;
pub use types::draw_item::DrawItem;
pub use types::element::Element;
pub use types::element_callbacks::ElementCallbacks;
pub use types::element_id::ElementId;
pub use types::element_place::ElementPlace;
pub use types::fade_counter::FadeCounter;
pub use types::frame_clock::FrameClock;
pub use types::host_event::HostEvent;
pub use types::model_picture::{model_element, model_picture};
pub use types::overlay_state::OverlayState;
pub use types::pixel_rect::PixelRect;
pub use types::quad::Quad;
pub use types::redraw_clock::RedrawClock;
pub use types::tint::Tint;
pub use types::transition::Transition;
pub use types::ui_frame::UiFrame;

pub use logic::input::button_routines::{Outside, Phase, Side};
pub use logic::input::callbacks::{CallbackResult, InputCallbacks};
pub use logic::input::host_input::{HostInput, InputSample};
pub use logic::input::key_bindings::{HeldKeys, KeyBinding, KeyBindings};
pub use logic::input::key_hooks::{KeyEdge, offer_key};
pub use logic::input::keyboard_state::{KEYBOARD_SIZE, KeyTransition, KeyboardState};
pub use logic::input::mouse_pass::{MouseConsumed, UiEvent, route_mouse};
pub use logic::input::mouse_state::{MOUSE_BUTTON_COUNT, MOUSE_KEY_BASE, MouseSample, MouseState};
pub use logic::input::pointer_mode::{
	PointerMode, confine_to_window, engine_draws_pointer, os_pointer_visible, pointer_mode,
};
pub use logic::input::routing::Routing;
pub use logic::input::text_editor::{Modifiers, TextCallback, TextEditor};
pub use types::text_entry_event::TextEntryEvent;
