//! `ItemCodeOnCreate.onCreateGasMask`: a gas mask, respirator or breathing apparatus gets its filter and a used share (spec: sim/item-oncreate.md OC17).

use pz_lua::{Exception, Value};

use super::draw::{below, hook_item, set_mod_data, set_mod_text};
use crate::support::builder::Ctx;

const FILTER_TYPE_KEY: &str = "filterType";
const TANK_TYPE_KEY: &str = "tankType";
const USED_DELTA_KEY: &str = "usedDelta";
/// The used share is a number of thousandths from 0 to 999: it never reaches 1.
const USED_STEPS: usize = 1000;

/// What kind of filter an item with a tag takes, in the order the tags are tried; the tank of breathing apparatus is a tank, not a filter.
const FILTERS: [(&str, &str, &str); 4] = [
	("base:gasmask", FILTER_TYPE_KEY, "GasmaskFilter"),
	("base:respirator", FILTER_TYPE_KEY, "RespiratorFilters"),
	("base:improvisedgasmask", FILTER_TYPE_KEY, "RagFilter"),
	("base:scba", TANK_TYPE_KEY, "Oxygen_Tank"),
];

pub fn on_create_gas_mask(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let filter = {
		let world = c.host.world()?;
		let items = world.items();
		let facts = items.item(item.id).facts();
		FILTERS.iter().find(|(tag, _, _)| facts.has_tag(tag)).copied()
	};
	if let Some((_, key, value)) = filter {
		set_mod_text(c, item.id, key, value)?;
	}
	let used = (below(c, USED_STEPS) as f32) / USED_STEPS as f32;
	set_mod_data(c, item.id, USED_DELTA_KEY, &Value::Number(f64::from(used)))?;
	c.host.world_mut()?.items_mut().item_mut(item.id).creation_mut().set_used_delta(used);
	Ok(())
}
