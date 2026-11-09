//! What lasts from picture to picture besides the sprites: the client-file tables, the squares kept, the rules.

use std::path::Path;
use std::sync::Arc;

use pz_world::WorldView;

use crate::rules::RenderRules;
use crate::types::picture_request::PictureRequest;
use crate::world::trees::mask::TreeMask;
use crate::world::{RenderTables, RenderWorld, SquareFactsCache};

/// The tables of the install's client files, the cut-away facts and plain lists of squares kept from picture to picture, and the rules
/// the pictures are made under (`RenderRules::default()` is the faithful profile).
pub struct RenderContext {
	pub tables: RenderTables,
	pub kept_squares: SquareFactsCache,
	pub rules: RenderRules,
	/// The stock's see-through picture of the tree fade, read from the install.
	pub tree_mask: Option<Arc<TreeMask>>,
}

impl RenderContext {
	/// Reads the tables of an install.
	pub fn open(install: &Path) -> RenderContext {
		RenderContext {
			tables: RenderTables::open(install),
			kept_squares: SquareFactsCache::default(),
			rules: RenderRules::default(),
			tree_mask: TreeMask::open(install),
		}
	}

	/// The world as the renderer reads it for this request: squares kept when the request keeps them, the doors it draws open, and
	/// the rule for translucent objects.
	pub fn world_of<'a>(
		&'a self,
		view: &'a dyn WorldView,
		request: &'a PictureRequest,
	) -> RenderWorld<'a> {
		let mut world = RenderWorld::new(view, &self.tables);
		if request.keeps_squares {
			world = world.with_facts_cache(&self.kept_squares);
		}
		if let Some(open_doors) = &request.open_doors {
			world = world.with_open_doors(open_doors);
		}
		world.with_translucent_objects_ordinary(self.rules.translucent_objects_are_ordinary)
	}
}
