//! The tagged text object the interface draws (spec/ui/fonts-and-text.md F22 to F25): a string read for its square-bracket tags into parts of one
//! colour and font, laid out in lines, measured and drawn.
//!
//! - [`parse`]: the tags and the words, as parts.
//! - [`layout`]: the parts in lines under the per-line limit, and the size of the object.
//! - [`quads`]: the quads of a drawn object.

pub mod layout;
pub mod parse;
pub mod quads;
pub mod settings;
