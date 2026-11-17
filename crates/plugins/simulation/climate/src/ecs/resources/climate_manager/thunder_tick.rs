//! Thunder at each update: clouds start with a storm stage and strike while it lasts (spec weather WP21).

use super::ClimateManager;
use crate::thunder::thunder_event::ThunderEvent;
use crate::thunder::thunder_storm::StormStart;
use crate::weather_period::stage_kind::StageKind;

impl ClimateManager {
	/// A stage has just begun: a storm stage and a tropical storm stage start their thunder clouds.
	// pzr:dev D762 the clouds aim by the map and players the loop hands in (none by default), and a strike makes an event only: no sky flash and no sound
	pub(super) fn start_thunder_for_stage(
		&mut self,
		age_hours: f64,
	) {
		let Some(stage) = self.weather.current_stage().copied() else {
			return;
		};
		let tropical = stage.kind == StageKind::TropicalStorm;
		if !stage.kind.is_storm() && !tropical {
			return;
		}
		let start = StormStart {
			tropical,
			front_strength: self.weather.front_strength(),
			wind_angle_degrees: self.weather.wind_angle_degrees(),
			start_age_hours: age_hours,
			stage_hours: stage.length_hours,
		};
		let world = self.thunder_world.clone();
		self.thunder.start_clouds(&start, &world);
	}

	/// One update of the game world: the clouds move and strike. `seconds` is the update's game time at speed 1.
	pub fn update_thunder(
		&mut self,
		age_hours: f64,
		seconds: f32,
	) {
		let events = self.thunder.update(age_hours, seconds);
		self.thunder_events.extend(events);
	}

	/// `stopAllClouds`: every thunder cloud ends.
	pub fn stop_thunder(&mut self) {
		self.thunder.stop_all();
	}

	/// `triggerThunderEvent`: an event by hand (the admin's `thunder` and `lightning`).
	pub fn trigger_thunder_event(
		&mut self,
		event: ThunderEvent,
	) {
		self.thunder_events.push(event);
	}
}
