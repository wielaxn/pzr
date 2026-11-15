//! The meshes and textures of the models floor items show, kept from picture to picture.

use crate::floor_items::ItemModels;

/// The models read so far.
#[derive(Debug, Default)]
pub struct ItemModelCache(pub ItemModels);
