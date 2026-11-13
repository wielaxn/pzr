//! Reading the Lua table of an action into the engine action's settings (spec timed-actions TA1).

use pz_actors::ActionSettings;
use pz_lua::{Table, Value};

/// Reads the fields once, including those the table has through its classes. A field that is absent, or not of the kind expected, keeps the
/// engine's own default.
pub fn read_settings(table: &Table) -> ActionSettings {
	let defaults = ActionSettings::default();
	ActionSettings {
		max_time: number(table, "maxTime").unwrap_or(defaults.max_time),
		stop_on_walk: flag(table, "stopOnWalk").unwrap_or(defaults.stop_on_walk),
		stop_on_run: flag(table, "stopOnRun").unwrap_or(defaults.stop_on_run),
		stop_on_aim: flag(table, "stopOnAim").unwrap_or(defaults.stop_on_aim),
		calories_modifier: number(table, "caloriesModifier")
			.map_or(defaults.calories_modifier, |modifier| modifier as f32),
		use_progress_bar: flag(table, "useProgressBar").unwrap_or(defaults.use_progress_bar),
		force_progress_bar: flag(table, "forceProgressBar").unwrap_or(defaults.force_progress_bar),
		looped: flag(table, "loopedAction").unwrap_or(defaults.looped),
		allowed_while_dragging_corpses: flag(table, "allowedWhileDraggingCorpses")
			.unwrap_or(defaults.allowed_while_dragging_corpses),
	}
}

fn number(
	table: &Table,
	name: &str,
) -> Option<f64> {
	match table.get_str(name) {
		Ok(Value::Number(number)) => Some(number),
		_ => None,
	}
}

fn flag(
	table: &Table,
	name: &str,
) -> Option<bool> {
	match table.get_str(name) {
		Ok(Value::Bool(flag)) => Some(flag),
		_ => None,
	}
}
