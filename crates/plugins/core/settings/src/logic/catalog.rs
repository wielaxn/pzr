//! The catalog of everything the settings can set, as text for people (`pz-client pzr settings list`): every switch with its kind, its
//! scope and its value in each built-in profile, every number with its starting value and range, every key action with its default keys.

use crate::logic::error::SettingsError;
use crate::logic::profile::{CLEAN_PROFILE, FAITHFUL_COSMETIC_PROFILE, FAITHFUL_PROFILE};
use crate::logic::registry::Registry;
use crate::logic::{ResolvedSettings, load};

/// The profiles whose values the catalog shows, in column order.
const PROFILE_COLUMNS: [&str; 3] = [FAITHFUL_PROFILE, FAITHFUL_COSMETIC_PROFILE, CLEAN_PROFILE];

/// The catalog of the registry: the switches, the numbers and the key actions, each section with the way to set it.
pub fn catalog_text(registry: &Registry) -> Result<String, SettingsError> {
	let mut text = switches_section(registry)?;
	text.push_str(&numbers_section(registry));
	text.push_str(&keys_section(registry));
	Ok(text)
}

fn switches_section(registry: &Registry) -> Result<String, SettingsError> {
	let by_profile: Vec<ResolvedSettings> = PROFILE_COLUMNS
		.iter()
		.map(|profile| load(registry, None, &[format!("profile={profile}")]))
		.collect::<Result<_, _>>()?;
	let mut text = format!(
		"Switches: --set SLUG=true|false, or [switches] in the settings file. Columns: slug, id, kind, scope, value under {}, description.\n",
		PROFILE_COLUMNS.join(" / ")
	);
	for switch in registry.switches() {
		let values: Vec<&str> = by_profile
			.iter()
			.map(|settings| {
				if settings.value(switch.slug) == Some(true) {
					"on"
				} else {
					"off"
				}
			})
			.collect();
		text.push_str(&format!(
			"  {slug}  {id}  {kind}  {scope}  {values}  {description}\n",
			slug = switch.slug,
			id = switch.registry_id,
			kind = switch.kind.name(),
			scope = switch.scope.name(),
			values = values.join(" / "),
			description = switch.description,
		));
	}
	Ok(text)
}

fn numbers_section(registry: &Registry) -> String {
	let mut text = String::from(
		"Numbers: --set number.NAME=VALUE, or [numbers] in the settings file. Columns: name, starting value, range, description.\n",
	);
	for number in registry.numbers() {
		text.push_str(&format!(
			"  {name}  {default}  {low}..{high}  {description}\n",
			name = number.name,
			default = number.default,
			low = number.range.0,
			high = number.range.1,
			description = number.description,
		));
	}
	text
}

fn keys_section(registry: &Registry) -> String {
	let mut text = String::from(
		"Keys: --set key.ACTION=KEY[,KEY] (an empty value unbinds), or [keys] in the settings file. Columns: action, default keys, description.\n",
	);
	for key in registry.keys() {
		text.push_str(&format!(
			"  {action}  {keys}  {description}\n",
			action = key.action,
			keys = key.default_keys.join(", "),
			description = key.description,
		));
	}
	if !registry.stock_keys().is_empty() {
		text.push_str(
			"Stock key actions: the keys are in the game's own file (Lua/keysB42.ini); --set key.ACTION=KEY[,KEY] binds one for a run. Columns: action, stock binding, description.\n",
		);
		for key in registry.stock_keys() {
			text.push_str(&format!(
				"  {action}  {binding}  {description}\n",
				action = key.action,
				binding = key.binding,
				description = key.description,
			));
		}
	}
	text
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::switch::{SwitchDecl, SwitchKind, SwitchScope};

	const SWITCHES: &[SwitchDecl] = &[SwitchDecl {
		registry_id: "Q901",
		slug: "quirk-alpha",
		namespace: "faithful.sim.alpha",
		kind: SwitchKind::Quirk,
		description: "Alpha.",
		scope: SwitchScope::ClientLocal,
		restart_required: false,
	}];

	#[test]
	fn the_catalog_shows_the_value_of_each_switch_under_each_profile() {
		let registry = Registry::new(&[SWITCHES]).expect("registry");
		let text = catalog_text(&registry).expect("catalog");
		let line = text.lines().find(|line| line.contains("quirk-alpha")).expect("the switch");
		assert!(line.contains("on / on / off"), "{line}");
		assert!(line.contains("Q901") && line.contains("quirk") && line.contains("client-local"));
	}
}
