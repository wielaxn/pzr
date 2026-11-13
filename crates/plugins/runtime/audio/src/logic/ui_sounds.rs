//! The interface sounds the engine plays itself, and the volume group handles it touches when the screens change (spec/audio/ui.md UA21 to UA24).
//! The sounds the shipped Lua plays go through `playUISound` by their names and are not listed here.

/// The click that ends the loading screen.
pub const CLICK_TO_START_SOUND: &str = "UIClickToStart";

/// The click of the engine's own buttons (the speed controls), played when a pressed button is released, before it tells its listener.
pub const ENGINE_BUTTON_SOUND: &str = "UIActivateButton";
