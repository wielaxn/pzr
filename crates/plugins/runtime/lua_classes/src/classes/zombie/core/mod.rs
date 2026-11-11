//! The classes of the package `zombie.core`, one file per class.

#[path = "Color.rs"]
pub mod color;
#[path = "Colors.rs"]
pub mod colors;
#[path = "Core.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod core;
#[path = "fonts/mod.rs"]
pub mod fonts;
#[path = "ImmutableColor.rs"]
pub mod immutable_color;
#[path = "Language.rs"]
pub mod language;
#[path = "math/mod.rs"]
pub mod math;
#[path = "PerformanceSettings.rs"]
pub mod performance_settings;
#[path = "skinnedmodel/mod.rs"]
pub mod skinnedmodel;
#[path = "SpriteRenderer.rs"]
pub mod sprite_renderer;
#[path = "textures/mod.rs"]
pub mod textures;
#[path = "Translator.rs"]
pub mod translator;
