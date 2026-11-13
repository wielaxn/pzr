//! What one argument of an FMOD call looks like in a trace line, before handle labels are given.

use super::super::types::{Attributes3d, Guid, ParameterId, Vector};

/// The kinds of FMOD object a trace labels, and the word the label starts with (`inst#3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
	CoreSystem,
	StudioSystem,
	Bank,
	EventDescription,
	EventInstance,
	Bus,
	Vca,
	Sound,
	Channel,
	ChannelGroup,
	Reverb,
	Other,
}

impl Kind {
	/// The label's word.
	pub fn word(self) -> &'static str {
		match self {
			Kind::CoreSystem => "sys",
			Kind::StudioSystem => "studio",
			Kind::Bank => "bank",
			Kind::EventDescription => "desc",
			Kind::EventInstance => "inst",
			Kind::Bus => "bus",
			Kind::Vca => "vca",
			Kind::Sound => "snd",
			Kind::Channel => "ch",
			Kind::ChannelGroup => "grp",
			Kind::Reverb => "rev",
			Kind::Other => "obj",
		}
	}
}

/// One argument or output of a call.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
	Int(i64),
	Float(f32),
	Text(String),
	/// An object of FMOD: its kind and address (labelled when written).
	Handle(Kind, usize),
	Vector(Vector),
	Attributes(Attributes3d),
	ParameterId(ParameterId),
	Guid(Guid),
	/// A parameter description FMOD filled: its name and id.
	Description(String, ParameterId),
	/// A pointer that is not null and whose content is not traced.
	Pointer,
	Null,
}
