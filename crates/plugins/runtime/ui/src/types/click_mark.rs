/// Where and when an element's left-down routine last ran: the first half of a double click (spec/ui/input.md I5, I12).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClickMark {
	/// The position of the click relative to the element, in pixels.
	pub x: f32,
	pub y: f32,
	/// The clock time of the click in milliseconds.
	pub time_ms: f64,
}
