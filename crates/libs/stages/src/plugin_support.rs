//! What several plugins do alike when they are built.

use pz_entities::PluginCtx;

/// Inserts `value` as a resource unless the host inserted one of the type before the plugin was built (a host's own value wins).
pub fn insert_unless_present<T: Send + Sync + 'static>(
	ctx: &mut PluginCtx<'_>,
	value: T,
) {
	if !ctx.resources.contains::<T>() {
		ctx.resources.insert(value);
	}
}
