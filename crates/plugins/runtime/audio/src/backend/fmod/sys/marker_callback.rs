//! The callback FMOD calls for the timeline markers of the music event (spec/audio/ui.md UA4, UA6).
//!
//! FMOD's callback is a plain C function with no context argument, so the markers it reports go to one queue of this module; the audio thread
//! takes them out once per update. Only the music event registers the callback.

use std::ffi::{c_uint, c_void};
use std::sync::{Mutex, PoisonError};

use super::text_at;
use super::types::{EventInstance, FmodResult, RESULT_OK};

/// The event types the stock asks to hear about: the instance destroyed (2) and a timeline marker (2048), the raw mask of the measured call.
pub const EVENT_MASK: c_uint = 2050;

/// The event type of a timeline marker.
const TIMELINE_MARKER: c_uint = 2048;

/// One marker the event passed: its name and its place in the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineMarker {
	/// The marker's name (`Lightning`).
	pub name: String,
	/// Where in the timeline it is, in milliseconds.
	pub position_ms: i32,
}

/// The documented layout of a timeline marker's properties.
#[repr(C)]
struct MarkerProperties {
	name: *const std::ffi::c_char,
	position: i32,
}

static MARKERS: Mutex<Vec<TimelineMarker>> = Mutex::new(Vec::new());

/// Takes the markers reported since the last call.
pub fn take_markers() -> Vec<TimelineMarker> {
	std::mem::take(&mut *MARKERS.lock().unwrap_or_else(PoisonError::into_inner))
}

/// FMOD calls this for the events asked for.
///
/// # Safety
/// FMOD calls it with the event type it asked for and, for a timeline marker, `parameters` pointing at the documented properties
/// structure, which lives through the call.
pub unsafe extern "C" fn on_event(
	kind: c_uint,
	_instance: *mut EventInstance,
	parameters: *mut c_void,
) -> FmodResult {
	if kind != TIMELINE_MARKER || parameters.is_null() {
		return RESULT_OK;
	}
	// SAFETY: for a timeline marker FMOD passes its properties structure, valid for the call (the function's comment).
	let properties = unsafe { &*parameters.cast::<MarkerProperties>() };
	// SAFETY: the name is a NUL-terminated text FMOD owns for the call; it is copied here.
	let name = unsafe { text_at(properties.name) };
	MARKERS.lock().unwrap_or_else(PoisonError::into_inner).push(TimelineMarker {
		name,
		position_ms: properties.position,
	});
	RESULT_OK
}
