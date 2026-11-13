//! How each type of an FMOD argument is read for a trace.
//!
//! `input` gives the value of an argument the call reads (a number, a text, a handle, a struct passed by pointer); `output` gives the
//! value of a place the call wrote (an out handle, an out number, an out text). A type is one or the other, never both.
//!
//! SAFETY, for every `unsafe` read in this file: the pointers are the ones the caller passed to the call that was just made. They point at
//! the caller's locals, buffers and `CString`s, which live until the call returns and are read before the wrapper returns; out places were
//! written by FMOD or hold the zeros the caller put there. A null pointer is checked before a read.

use std::ffi::{c_char, c_int, c_uint, c_void};

use super::super::text_at;
use super::super::types::*;
use super::value::{Kind, Value};

/// Reading one argument type.
pub trait TraceArg: Copy {
	/// The value the call reads, none when this argument is a place the call writes.
	fn input(&self) -> Option<Value> {
		None
	}

	/// The value the call wrote, none when this argument is an input.
	fn output(&self) -> Option<Value> {
		None
	}
}

impl TraceArg for c_int {
	fn input(&self) -> Option<Value> {
		Some(Value::Int(i64::from(*self)))
	}
}

impl TraceArg for c_uint {
	fn input(&self) -> Option<Value> {
		Some(Value::Int(i64::from(*self)))
	}
}

impl TraceArg for f32 {
	fn input(&self) -> Option<Value> {
		Some(Value::Float(*self))
	}
}

impl TraceArg for ParameterId {
	fn input(&self) -> Option<Value> {
		Some(Value::ParameterId(*self))
	}
}

impl TraceArg for *const c_char {
	fn input(&self) -> Option<Value> {
		// SAFETY: a text argument is a NUL-terminated C string that lives through the call (module comment).
		Some(Value::Text(unsafe { text_at(*self) }))
	}
}

impl TraceArg for *mut c_char {
	fn output(&self) -> Option<Value> {
		if self.is_null() {
			return None;
		}
		// SAFETY: an out text is a buffer of zeros FMOD wrote a NUL-terminated string into; it is read up to its first NUL.
		Some(Value::Text(unsafe { text_at(self.cast_const()) }))
	}
}

impl TraceArg for *mut c_void {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_null()))
	}
}

impl TraceArg for *mut c_int {
	fn output(&self) -> Option<Value> {
		// SAFETY: an out number is a place the caller made (module comment).
		unsafe { self.as_ref() }.map(|value| Value::Int(i64::from(*value)))
	}
}

impl TraceArg for *mut c_uint {
	fn output(&self) -> Option<Value> {
		// SAFETY: as above.
		unsafe { self.as_ref() }.map(|value| Value::Int(i64::from(*value)))
	}
}

impl TraceArg for *mut f32 {
	fn output(&self) -> Option<Value> {
		// SAFETY: as above.
		unsafe { self.as_ref() }.map(|value| Value::Float(*value))
	}
}

impl TraceArg for *const Vector {
	fn input(&self) -> Option<Value> {
		// SAFETY: a vector passed by pointer lives through the call (module comment).
		Some(unsafe { self.as_ref() }.map_or(Value::Null, |vector| Value::Vector(*vector)))
	}
}

impl TraceArg for *const Attributes3d {
	fn input(&self) -> Option<Value> {
		// SAFETY: as above.
		Some(
			unsafe { self.as_ref() }
				.map_or(Value::Null, |attributes| Value::Attributes(*attributes)),
		)
	}
}

impl TraceArg for *const ReverbProperties {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_null()))
	}
}

impl TraceArg for *const ParameterId {
	fn input(&self) -> Option<Value> {
		// SAFETY: as above.
		Some(unsafe { self.as_ref() }.map_or(Value::Null, |id| Value::ParameterId(*id)))
	}
}

impl TraceArg for *const Guid {
	fn input(&self) -> Option<Value> {
		// SAFETY: as above.
		Some(unsafe { self.as_ref() }.map_or(Value::Null, |guid| Value::Guid(*guid)))
	}
}

impl TraceArg for *mut Guid {
	fn output(&self) -> Option<Value> {
		// SAFETY: an out id is a place the caller made.
		unsafe { self.as_ref() }.map(|guid| Value::Guid(*guid))
	}
}

impl TraceArg for *mut ParameterDescription {
	fn output(&self) -> Option<Value> {
		// SAFETY: an out description is a place the caller made; its name points at a text FMOD owns while the banks are loaded.
		let description = unsafe { self.as_ref() }?;
		Some(Value::Description(unsafe { text_at(description.name) }, description.id))
	}
}

impl TraceArg for *mut AdvancedSettings {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_null()))
	}
}

impl TraceArg for *mut SoundInfo {
	fn output(&self) -> Option<Value> {
		None
	}
}

impl TraceArg for *mut CreateSoundExInfo {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_null()))
	}
}

impl TraceArg for ChannelControlCallback {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_none()))
	}
}

impl TraceArg for StudioSystemCallback {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_none()))
	}
}

impl TraceArg for EventCallback {
	fn input(&self) -> Option<Value> {
		Some(pointer_or_null(self.is_none()))
	}
}

fn pointer_or_null(null: bool) -> Value {
	if null {
		Value::Null
	} else {
		Value::Pointer
	}
}

/// Handle arguments (a pointer to an object of FMOD) and out handles (a pointer to the place FMOD writes one).
macro_rules! handle_args {
	($($object:ident => $kind:expr),* $(,)?) => {
		$(
			impl TraceArg for *mut $object {
				fn input(&self) -> Option<Value> {
					Some(Value::Handle($kind, *self as usize))
				}
			}

			impl TraceArg for *mut *mut $object {
				fn output(&self) -> Option<Value> {
					// SAFETY: an out handle is a place the caller made; FMOD wrote the handle or the caller's null stays.
					let handle = unsafe { self.as_ref() }.copied()?;
					(!handle.is_null()).then(|| Value::Handle($kind, handle as usize))
				}
			}
		)*
	};
}

handle_args! {
	CoreSystem => Kind::CoreSystem,
	StudioSystem => Kind::StudioSystem,
	Bank => Kind::Bank,
	EventDescription => Kind::EventDescription,
	EventInstance => Kind::EventInstance,
	Bus => Kind::Bus,
	Vca => Kind::Vca,
	Sound => Kind::Sound,
	Channel => Kind::Channel,
	ChannelGroup => Kind::ChannelGroup,
	Reverb3d => Kind::Reverb,
	DspConnection => Kind::Other,
}
