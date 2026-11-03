//! The hair, beard and hair colour a character gets when it is dressed in an outfit. spec: data.hair.styles.001
//! C1 to C7 (statistical; the draws come from the caller's generator).
//!
//! - [`chances`]: the `text:number;...` lists and the draw from one.
//! - [`definitions`]: the Lua tables that restrict styles and set the preferred ones per outfit.
//! - [`chooser`]: the draws.

pub mod chances;
pub mod chooser;
pub mod definitions;

pub use chooser::{HairChooser, HairColour, HeadLook};
pub use definitions::{HairOutfitDefinitions, HaircutRestriction, OutfitHairRow};
