//! When the events of a node fire (animation-state AS19 to AS21).

use pz_data_characters::animsets::{EventTime, NodeEvent};

use crate::types::{TrackStep, VariableValue};

/// The events of a node that fire in an update where its primary track went from `step.from` to `step.to` of a clip `duration` seconds
/// long: `Start` when the node started or the track looped, `End` when it looped or finished (or, for a node that fades out early, came within its fall time of the end), and a fraction event when the track's
/// fraction crossed it, across the loop point too.
pub fn events_fired<'a>(
	events: &'a [NodeEvent],
	step: &TrackStep,
	duration: f32,
) -> Vec<&'a NodeEvent> {
	if duration <= 0.0 || !step.primary || step.leaving {
		return Vec::new();
	}
	let (from, to) = (step.from / duration, step.to / duration);
	events.iter().filter(|event| fires(event.time, step, from, to)).collect()
}

fn fires(
	time: EventTime,
	step: &TrackStep,
	from: f32,
	to: f32,
) -> bool {
	match time {
		EventTime::Start => step.node_started || step.wrapped,
		EventTime::End => step.end_reached,
		EventTime::Fraction(at) if step.wrapped => at > from || at <= to,
		EventTime::Fraction(at) => at > from && at <= to,
	}
}

/// What a `SetVariable` event's parameter `name=value` sets: a flag for `true` and `false`, a number, or a text. `None` for a parameter
/// that is not of that form, and for the `$GrappledTarget.` prefix, which sets a variable on another character (not built yet).
pub fn variable_assignment(parameter: &str) -> Option<(String, VariableValue)> {
	let (name, value) = parameter.split_once('=')?;
	let (name, value) = (name.trim(), value.trim());
	if name.is_empty() || name.starts_with('$') {
		return None;
	}
	let parsed = match value.to_ascii_lowercase().as_str() {
		"true" => VariableValue::Flag(true),
		"false" => VariableValue::Flag(false),
		_ => value
			.parse::<f32>()
			.map_or_else(|_| VariableValue::Text(value.to_owned()), VariableValue::Number),
	};
	Some((name.to_owned(), parsed))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn step(
		from: f32,
		to: f32,
		wrapped: bool,
	) -> TrackStep {
		TrackStep {
			layer: 0,
			state: "movement".into(),
			node: 0,
			primary: true,
			node_started: false,
			finished: false,
			end_reached: wrapped,
			ended: false,
			leaving: false,
			priority: 5,
			clip: "Bob_Walk".into(),
			from,
			to,
			wrapped,
			weight: 1.0,
			root_bone_weight: 1.0,
			deferred_bone: "Translation_Data".into(),
			deferred_axis: "Y".into(),
			use_deferred_movement: true,
			use_deferred_rotation: false,
			deferred_rotation_scale: 1.0,
			reversed: false,
		}
	}

	fn footsteps() -> Vec<NodeEvent> {
		[0.2, 0.65]
			.iter()
			.map(|at| NodeEvent {
				name: "Footstep".into(),
				time: EventTime::Fraction(*at),
				parameter: "walk".into(),
			})
			.collect()
	}

	#[test]
	fn a_fraction_event_fires_in_the_update_that_crosses_it() {
		let events = footsteps();
		// A clip of 1 second: the footsteps are at 0.2 s and 0.65 s.
		assert_eq!(events_fired(&events, &step(0.19, 0.21, false), 1.0).len(), 1);
		assert_eq!(events_fired(&events, &step(0.21, 0.23, false), 1.0).len(), 0);
		assert_eq!(events_fired(&events, &step(0.64, 0.66, false), 1.0).len(), 1);
	}

	#[test]
	fn a_loop_does_not_lose_an_event_at_the_start_of_the_clip() {
		let events = footsteps();
		// 0.99 to 0.01 across the loop point crosses no footstep; 0.64 to 0.21 (a big step) crosses both ends.
		assert_eq!(events_fired(&events, &step(0.99, 0.01, true), 1.0).len(), 0);
		assert_eq!(events_fired(&events, &step(0.99, 0.21, true), 1.0).len(), 1);
	}

	#[test]
	fn leaving_nodes_and_secondary_tracks_fire_nothing() {
		let events = footsteps();
		let mut leaving = step(0.19, 0.21, false);
		leaving.leaving = true;
		assert!(events_fired(&events, &leaving, 1.0).is_empty());
		let mut secondary = step(0.19, 0.21, false);
		secondary.primary = false;
		assert!(events_fired(&events, &secondary, 1.0).is_empty());
	}

	#[test]
	fn set_variable_parameters_are_read_by_type() {
		assert_eq!(
			variable_assignment("BlockMovement=true"),
			Some(("BlockMovement".into(), VariableValue::Flag(true)))
		);
		assert_eq!(
			variable_assignment("Speed=0.5"),
			Some(("Speed".into(), VariableValue::Number(0.5)))
		);
		assert_eq!(
			variable_assignment("Mode = fast"),
			Some(("Mode".into(), VariableValue::Text("fast".into())))
		);
		assert_eq!(variable_assignment("$GrappledTarget.Hit=true"), None);
		assert_eq!(variable_assignment("nothing"), None);
	}
}
