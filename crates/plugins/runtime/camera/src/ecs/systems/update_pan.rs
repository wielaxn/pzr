//! Update stage, third step (O1): the pan moves toward what the chosen input asks for, or back to the centre (P2, P3, P7).

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{ChosenPan, PanMoved, SampledInput};
use crate::ecs::resources::pan_memory::PanMemory;
use crate::logic::pan_motion::{PanState, approach_fraction, return_fraction};
use crate::logic::pan_source::PanCommand;
use crate::logic::pan_vehicle::approach_length;
use crate::logic::rules::CameraRules;
use crate::logic::zoom_state::ZoomState;

pub fn update_pan(
	sampled: In<SampledInput>,
	chosen: In<ChosenPan>,
	rules: Res<CameraRules>,
	zoom: Res<ZoomState>,
	mut memory: ResMut<PanMemory>,
	mut moved: Out<PanMoved>,
) {
	let input = sampled.value();
	// pzr:quirk Q280 faithful.camera.pan-clock the length of an update is the wall clock in whole milliseconds; the clean profile uses the frame's exact time
	let seconds = memory.clock.update_seconds(rules.pan_clock(), input.now_ms, input.frame_seconds);
	apply_command(&mut memory.state, *chosen.value(), zoom.reported(), seconds);
	memory.previous_aim_input = input.aim_held;
	moved.0 = Some(memory.state.shown());
}

/// One update of the pan under `command`, at the shown `zoom`, `seconds` long.
pub fn apply_command(
	state: &mut PanState,
	command: PanCommand,
	zoom: f32,
	seconds: f32,
) {
	match command {
		PanCommand::ApproachFraction {
			target,
		} => state.approach(target, approach_fraction(zoom, seconds)),
		PanCommand::ReturnToCentre {
			strength,
		} => state.return_toward_centre((return_fraction(seconds) * strength).clamp(0.0, 1.0)),
		PanCommand::ApproachAtSpeed {
			target,
			near_picture_edge,
		} => state.approach_at_speed(target, approach_length(zoom, seconds, near_picture_edge)),
	}
}
