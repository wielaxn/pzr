//! The input routing of the interface: where the pointer and the keys go in the tree (spec/ui/input.md). The rules are pure: they call the Lua
//! tables of the elements through [`InputCallbacks`] and list the events to fire.

pub mod button_routines;
pub mod callbacks;
pub mod double_click;
pub mod host_input;
pub mod key_bindings;
pub mod key_codes;
pub mod key_hooks;
pub mod keyboard_state;
pub mod mouse_pass;
pub mod mouse_state;
pub mod pointer_mode;
pub mod pointer_move;
pub mod root_pass;
pub mod routing;
pub mod text_editor;
pub mod wheel;

#[cfg(test)]
mod tests;
