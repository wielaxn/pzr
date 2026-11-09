//! The bookkeeping gestures and chords need between events.

use std::collections::{BTreeMap, BTreeSet};

use pz_entities::hecs::Entity;

use crate::types::action::ActionDevice;
use crate::types::raw_event::RawInputEvent;
use crate::types::tracker::PhysicalInputTrackerKey;

/// When one physical input went down and came up, and what has come of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct PhysicalInputTimingState {
	pub press_start_time: f64,
	pub last_release_time: f64,
	pub tap_detected_time: f64,
	pub hold_triggered: bool,
	pub currently_pressed: bool,
	pub window: Option<Entity>,
}

/// Internal state of the gesture and chord systems.
#[derive(Debug, Default)]
pub struct ResourceInputTrackingState {
	/// Timing state per physical input and device.
	pub physical_input_tracker: BTreeMap<PhysicalInputTrackerKey, PhysicalInputTimingState>,
	/// Inputs suppressed by a higher priority action (a chord).
	pub suppressed_keys: BTreeSet<PhysicalInputTrackerKey>,
	/// Taps found this frame, with the window that received them.
	pub taps_this_tick: BTreeMap<ActionDevice, Option<Entity>>,
	pub double_taps_this_tick: BTreeMap<ActionDevice, Option<Entity>>,
	pub hold_starts_this_tick: BTreeMap<ActionDevice, Option<Entity>>,
	pub hold_stops_this_tick: BTreeMap<ActionDevice, Option<Entity>>,
	/// The newest state of each input processed from the raw queue this frame.
	pub latest_physical_states: BTreeMap<PhysicalInputTrackerKey, RawInputEvent>,
	/// The first press of each input in this frame, kept even when the input was let go again inside the frame, so a tap shorter than a frame
	/// still counts as a press of its action.
	pub presses_this_frame: BTreeMap<PhysicalInputTrackerKey, RawInputEvent>,
	/// The actions a chord holds down, so that a chord that ends releases its action and a plain key of the same action is left alone.
	pub held_by_chord: BTreeSet<ActionDevice>,
	/// Inputs a chord has taken this frame.
	pub consumed_inputs: BTreeSet<PhysicalInputTrackerKey>,
	/// The clock at the start of this frame's processing, in milliseconds.
	pub current_now_ms: f64,
	/// Where the frame began, for offsets inside it.
	pub current_tick_start_ms: f64,
}
