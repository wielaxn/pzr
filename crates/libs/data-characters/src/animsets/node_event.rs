//! An event of an animation node: something that happens at a moment of the clip (spec `spec/render/animation-state.md` AS19).

use pz_data::text_number::parse_decimal;
use pz_data::xml::Element;

/// When an event fires.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventTime {
	/// When the primary track starts or starts a new loop.
	Start,
	/// When the primary track loops or finishes, or an early-transition-out node fades out.
	End,
	/// A fraction of the clip, 0 to 1.
	Fraction(f32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeEvent {
	pub name: String,
	pub time: EventTime,
	pub parameter: String,
}

pub(super) fn read_node_event(element: &Element) -> NodeEvent {
	let text_of = |tag: &str| element.child(tag).map(|child| child.text.trim().to_owned());
	let fraction = text_of("m_TimePc")
		.and_then(|text| parse_decimal(&text))
		.unwrap_or(0.0) as f32;
	let time = match text_of("m_Time").as_deref() {
		Some(kind) if kind.eq_ignore_ascii_case("Start") => EventTime::Start,
		Some(kind) if kind.eq_ignore_ascii_case("End") => EventTime::End,
		_ => EventTime::Fraction(fraction),
	};
	NodeEvent {
		name: text_of("m_EventName").unwrap_or_default(),
		time,
		parameter: text_of("m_ParameterValue").unwrap_or_default(),
	}
}

/// AS19: the events sorted by their fraction (`Start` first, `End` last), equal times in file order.
pub(super) fn sort_by_time(events: &mut [NodeEvent]) {
	let key = |event: &NodeEvent| match event.time {
		EventTime::Start => -1.0,
		EventTime::Fraction(fraction) => fraction,
		EventTime::End => 2.0,
	};
	events.sort_by(|a, b| key(a).total_cmp(&key(b)));
}
