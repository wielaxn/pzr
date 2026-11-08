//! What the run was asked for, read by the presentation systems.

use pz_entities::hecs::Entity;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::ViewStart;

use crate::logic::options::Options;

/// The options, the rules the pictures are made under, the scene's start and the window entity.
pub struct ClientSetup {
	pub options: Options,
	pub rules: RenderRules,
	pub start: ViewStart,
	pub window: Entity,
}
