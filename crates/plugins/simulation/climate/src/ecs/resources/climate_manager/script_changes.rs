//! What a script sets on a copy of the manager reaches the simulation's own: the controls of the channels (admin and override values), the weather
//! period a trigger started with its events, the thunder, the colours the scripts fill in and the switches (weather generation, forced snow).
//! The natural values the manager works out stay the simulation's.

use super::ClimateManager;
use crate::puddles::puddle_values::PuddleId;
use crate::types::bool_channel::BoolChannel;
use crate::types::color_channel::ColorChannel;
use crate::types::float_channel::FloatChannel;

impl ClimateManager {
	/// Takes the changes a script made to `copy` (the Lua's copy of this manager): everything a script can set, but not what the climate works out.
	// pzr:dev D764 a script's change reaches the simulation's manager at its next climate stage, from a copy made at the stage before: a weather period or thunder cloud moves back to that stage's state, and the manager works it forward again at once
	pub fn adopt_script_changes(
		&mut self,
		copy: &ClimateManager,
	) {
		for (own, theirs) in self.floats.iter_mut().zip(&copy.floats) {
			adopt_float_controls(own, theirs);
		}
		adopt_bool_controls(&mut self.snow, &copy.snow);
		adopt_colour_controls(&mut self.global_light, &copy.global_light);
		adopt_colour_controls(&mut self.new_fog, &copy.new_fog);
		self.colors = copy.colors;
		self.season_colours.clone_from(&copy.season_colours);
		self.weather = copy.weather.clone();
		self.front = copy.front;
		self.period_overrides_applied = copy.period_overrides_applied;
		self.weather_events.extend(copy.weather_events.iter().copied());
		self.thunder = copy.thunder.clone();
		self.thunder_events.extend(copy.thunder_events.iter().copied());
		self.generation_enabled = copy.generation_enabled;
		self.force_snow = copy.force_snow;
		for id in PuddleId::ALL {
			let (own, theirs) = (self.puddles.float_mut(id), copy.puddles.float(id));
			own.set_admin_enabled(theirs.is_admin_enabled());
			own.set_admin_value(theirs.admin_value());
		}
	}
}

fn adopt_float_controls(
	own: &mut FloatChannel,
	theirs: &FloatChannel,
) {
	own.set_admin_enabled(theirs.is_admin_enabled());
	own.set_admin_value(theirs.admin_value());
	own.set_override_enabled(theirs.is_override_enabled());
	own.set_override(theirs.override_value(), theirs.override_share());
}

fn adopt_bool_controls(
	own: &mut BoolChannel,
	theirs: &BoolChannel,
) {
	own.set_admin_enabled(theirs.is_admin_enabled());
	own.set_admin_value(theirs.admin_value());
	own.set_override_enabled(theirs.is_override_enabled());
	own.set_override(theirs.override_value());
}

fn adopt_colour_controls(
	own: &mut ColorChannel,
	theirs: &ColorChannel,
) {
	own.set_admin_enabled(theirs.is_admin_enabled());
	*own.admin_value_mut() = theirs.admin_value();
	own.set_override_enabled(theirs.is_override_enabled());
	own.set_override(theirs.override_value(), theirs.override_share());
}
