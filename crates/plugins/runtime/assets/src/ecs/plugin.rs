//! The assets plugin: opens the tile packs of an install and keeps them as a resource.

use std::path::Path;

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::resources::texture_packs::TexturePacks;

/// Gives an app the [`TexturePacks`] resource.
///
/// The packs are read when the plugin value is made, as the settings plugin reads its file: the app has no start-up stage, and a pack that
/// cannot be read is reported through [`TexturePacks::problems`] rather than failing the build. Nothing changes the packs during a run, so
/// the plugin has no system.
pub struct AssetsPlugin {
	packs: TexturePacks,
}

impl AssetsPlugin {
	/// Reads the tile packs of the install at `install`.
	pub fn open(install: &Path) -> AssetsPlugin {
		AssetsPlugin::with_packs(TexturePacks::open(install))
	}

	/// Uses packs that are already read.
	pub fn with_packs(packs: TexturePacks) -> AssetsPlugin {
		AssetsPlugin {
			packs,
		}
	}
}

impl Plugin for AssetsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<TexturePacks>() {
			ctx.resources.insert(self.packs.clone());
		}
	}
}
