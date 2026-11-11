//! How a character looks when it is created: the clothes it wears in an outfit and the hair, beard and hair colour
//! it gets. These are random draws over the appearance files that `pz-data-appearance` reads, so they live with the
//! characters, not with the file readers. spec: data.clothing.outfits.001, data.hair.styles.001.
//!
//! - [`assembly`]: the meshes and texture layers a dressed character is drawn with (pure).
//! - [`dressing`]: wearing an outfit (statistical; the draws come from the caller's generator).
//! - [`install_world`]: the appearance files and item scripts of an install, read for dressing.
//! - [`hair_choice`]: the hair, beard and hair colour drawn for an outfit (statistical).
//!
//! The tables that the game's Lua fills (body locations, default clothing, hair definitions) are inputs of both;
//! the Lua runtime will fill them when it exists.

pub mod assembly;
pub mod dressing;
pub mod hair_choice;
pub mod install_world;

#[cfg(test)]
mod tests;
