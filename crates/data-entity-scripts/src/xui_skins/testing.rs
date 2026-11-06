//! An invented skin config for tests: the style variable types the invented skins use. Used by the tests of this crate
//! and, through the `testing` feature, by the tests of `pz-content`, which read skins together with entities.

/// An `xuiConfig` block that declares the variables of the invented skins.
pub const CONFIG: &str = "xuiConfig P { String { styleBar, styleButton, } Double { width, height, } \
    Boolean { enabled, } Color { backgroundColor, borderColor, } FontType { font, } }";
