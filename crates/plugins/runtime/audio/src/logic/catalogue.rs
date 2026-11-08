//! What the loaded sound banks hold: events with their facts, buses, volume handles, shared parameters and counts.

use std::collections::{BTreeSet, HashMap};

/// The path prefix of an event; the sound scripts name an event without it.
pub const EVENT_PATH_PREFIX: &str = "event:/";

/// What kind of value a parameter takes. The numbers are the public FMOD Studio parameter kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterKind {
	/// The game sets the value.
	GameControlled,
	/// Distance from the listener, set automatically.
	Distance,
	/// Angle inside the event's cone, set automatically.
	EventConeAngle,
	/// Orientation of the event, set automatically.
	EventOrientation,
	/// Direction to the listener, set automatically.
	Direction,
	/// Vertical angle to the listener, set automatically.
	Elevation,
	/// Orientation of the listener, set automatically.
	ListenerOrientation,
	/// Speed of the event, set automatically.
	Speed,
	/// Absolute speed of the event, set automatically.
	SpeedAbsolute,
	/// Distance as a share of the event's range, set automatically.
	DistanceNormalized,
	/// A kind this build does not know.
	Other(i32),
}

impl ParameterKind {
	/// The kind for the number FMOD reports.
	pub fn from_raw(raw: i32) -> ParameterKind {
		match raw {
			0 => ParameterKind::GameControlled,
			1 => ParameterKind::Distance,
			2 => ParameterKind::EventConeAngle,
			3 => ParameterKind::EventOrientation,
			4 => ParameterKind::Direction,
			5 => ParameterKind::Elevation,
			6 => ParameterKind::ListenerOrientation,
			7 => ParameterKind::Speed,
			8 => ParameterKind::SpeedAbsolute,
			9 => ParameterKind::DistanceNormalized,
			other => ParameterKind::Other(other),
		}
	}
}

/// The flag bits of a parameter (public FMOD Studio parameter flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParameterFlags(pub u32);

impl ParameterFlags {
	const READ_ONLY: u32 = 1;
	const AUTOMATIC: u32 = 2;
	const GLOBAL: u32 = 4;
	const DISCRETE: u32 = 8;
	const LABELED: u32 = 16;

	/// The game cannot set it.
	pub fn is_read_only(self) -> bool {
		self.0 & Self::READ_ONLY != 0
	}

	/// FMOD sets it by itself from the listener and the event.
	pub fn is_automatic(self) -> bool {
		self.0 & Self::AUTOMATIC != 0
	}

	/// One value shared by every event, set on the whole system.
	pub fn is_global(self) -> bool {
		self.0 & Self::GLOBAL != 0
	}

	/// Takes whole numbers only.
	pub fn is_discrete(self) -> bool {
		self.0 & Self::DISCRETE != 0
	}

	/// Its values have names.
	pub fn is_labeled(self) -> bool {
		self.0 & Self::LABELED != 0
	}
}

/// One parameter of an event, or one global parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterInfo {
	/// Its name.
	pub name: String,
	/// What kind of value it takes.
	pub kind: ParameterKind,
	/// Its flag bits.
	pub flags: ParameterFlags,
	/// Lowest value.
	pub minimum: f32,
	/// Highest value.
	pub maximum: f32,
	/// Value before anyone sets it.
	pub default: f32,
}

/// The facts the banks state about one event.
#[derive(Debug, Clone, PartialEq)]
pub struct EventInfo {
	/// Its path, such as `event:/UI/Click`.
	pub path: String,
	/// Positional (heard from a place) rather than flat on the screen.
	pub is_3d: bool,
	/// Ends by itself rather than looping or running until stopped.
	pub is_one_shot: bool,
	/// A mix state rather than a sound.
	pub is_snapshot: bool,
	/// Streamed from the bank file.
	pub is_stream: bool,
	/// Can wait at a sustain point until told to go on.
	pub has_sustain_point: bool,
	/// Length in milliseconds (the longest, for a looping event).
	pub length_ms: i32,
	/// Distance up to which it is at full volume, when it has a range.
	pub min_distance: f32,
	/// Distance beyond which it is not heard, when it has a range.
	pub max_distance: f32,
	/// Its parameters in the order the bank lists them.
	pub parameters: Vec<ParameterInfo>,
}

impl EventInfo {
	/// A flat (2D) event that ends by itself after the given time, with no parameters.
	pub fn one_shot(
		path: &str,
		length_ms: i32,
	) -> EventInfo {
		EventInfo {
			path: path.to_owned(),
			is_3d: false,
			is_one_shot: true,
			is_snapshot: false,
			is_stream: false,
			has_sustain_point: false,
			length_ms,
			min_distance: 0.0,
			max_distance: 0.0,
			parameters: Vec::new(),
		}
	}

	/// A flat (2D) event that loops until stopped, with no parameters.
	pub fn looping(path: &str) -> EventInfo {
		EventInfo {
			is_one_shot: false,
			length_ms: 0,
			..EventInfo::one_shot(path, 0)
		}
	}
}

/// How much the loaded banks hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CatalogueCounts {
	/// Banks loaded.
	pub banks: usize,
	/// Events in all banks, counting an event that two banks hold twice.
	pub events: usize,
	/// Events that are mix states.
	pub snapshots: usize,
	/// Events that have no path (they can only be reached by an identifier).
	pub pathless_events: usize,
	/// Buses of the mix.
	pub buses: usize,
	/// User-volume handles of the mix.
	pub vcas: usize,
	/// Path strings held by the strings bank.
	pub strings: usize,
	/// Parameters shared by all events.
	pub global_parameters: usize,
}

/// The events, mix handles and shared parameters the loaded banks hold.
#[derive(Debug, Clone, Default)]
pub struct EventCatalogue {
	events: HashMap<String, EventInfo>,
	buses: BTreeSet<String>,
	vcas: BTreeSet<String>,
	global_parameters: Vec<ParameterInfo>,
	counts: CatalogueCounts,
}

impl EventCatalogue {
	/// An empty catalogue.
	pub fn new() -> EventCatalogue {
		EventCatalogue::default()
	}

	/// A catalogue of the given events, for tests and for backends that know events without banks.
	pub fn from_events(events: impl IntoIterator<Item = EventInfo>) -> EventCatalogue {
		let mut catalogue = EventCatalogue::new();
		for event in events {
			catalogue.record_event(Some(event));
		}
		catalogue
	}

	/// The facts of an event given by its path.
	pub fn event(
		&self,
		path: &str,
	) -> Option<&EventInfo> {
		self.events.get(path)
	}

	/// Whether the banks hold the event a sound script names (the script leaves out the `event:/` prefix).
	pub fn has_script_event(
		&self,
		script_event: &str,
	) -> bool {
		self.events.contains_key(&format!("{EVENT_PATH_PREFIX}{script_event}"))
	}

	/// How many of the named script events the banks hold.
	pub fn count_script_events_present<'a>(
		&self,
		names: impl IntoIterator<Item = &'a str>,
	) -> usize {
		names.into_iter().filter(|name| self.has_script_event(name)).count()
	}

	/// Every event with a path, in no particular order.
	pub fn events(&self) -> impl Iterator<Item = &EventInfo> {
		self.events.values()
	}

	/// Paths of the buses, sorted.
	pub fn bus_paths(&self) -> impl Iterator<Item = &str> {
		self.buses.iter().map(String::as_str)
	}

	/// Paths of the user-volume handles, sorted.
	pub fn vca_paths(&self) -> impl Iterator<Item = &str> {
		self.vcas.iter().map(String::as_str)
	}

	/// The parameters shared by all events.
	pub fn global_parameters(&self) -> &[ParameterInfo] {
		&self.global_parameters
	}

	/// How much the banks hold.
	pub fn counts(&self) -> CatalogueCounts {
		self.counts
	}

	/// Notes one event of a bank; an event without a path is counted but cannot be looked up.
	pub(crate) fn record_event(
		&mut self,
		event: Option<EventInfo>,
	) {
		self.counts.events += 1;
		let Some(event) = event else {
			self.counts.pathless_events += 1;
			return;
		};
		if event.is_snapshot {
			self.counts.snapshots += 1;
		}
		self.events.insert(event.path.clone(), event);
	}

	/// Notes one loaded bank and the path strings it holds.
	pub(crate) fn record_bank(
		&mut self,
		strings: usize,
	) {
		self.counts.banks += 1;
		self.counts.strings += strings;
	}

	/// Notes one bus of the mix.
	pub(crate) fn record_bus(
		&mut self,
		path: String,
	) {
		self.counts.buses += 1;
		self.buses.insert(path);
	}

	/// Notes one user-volume handle of the mix.
	pub(crate) fn record_vca(
		&mut self,
		path: String,
	) {
		self.counts.vcas += 1;
		self.vcas.insert(path);
	}

	/// Sets the shared parameters.
	pub(crate) fn set_global_parameters(
		&mut self,
		parameters: Vec<ParameterInfo>,
	) {
		self.counts.global_parameters = parameters.len();
		self.global_parameters = parameters;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn script_events_are_found_by_adding_the_event_prefix() {
		let catalogue = EventCatalogue::from_events([EventInfo::one_shot("event:/UI/Click", 100)]);
		assert!(catalogue.has_script_event("UI/Click"));
		assert!(!catalogue.has_script_event("UI/Missing"));
		let names = ["UI/Click", "UI/Missing", "UI/Click"];
		assert_eq!(catalogue.count_script_events_present(names), 2);
	}

	#[test]
	fn an_event_without_a_path_is_counted_but_cannot_be_looked_up() {
		let mut catalogue = EventCatalogue::new();
		catalogue.record_event(None);
		catalogue.record_event(Some(EventInfo::one_shot("event:/A", 1)));
		let counts = catalogue.counts();
		assert_eq!((counts.events, counts.pathless_events), (2, 1));
		assert_eq!(catalogue.events().count(), 1);
	}

	#[test]
	fn parameter_kinds_and_flags_follow_the_public_numbers() {
		assert_eq!(ParameterKind::from_raw(5), ParameterKind::Elevation);
		assert_eq!(ParameterKind::from_raw(42), ParameterKind::Other(42));
		let flags = ParameterFlags(1 | 4);
		assert!(flags.is_read_only() && flags.is_global());
		assert!(!flags.is_automatic() && !flags.is_discrete() && !flags.is_labeled());
	}
}
