//! The view the player's could-see and can-see flags were last worked out from.

/// Where the played character looked from, which way and how wide his cone was at the renewal the flags that stand come from: the view of about 90 ms
/// before the picture (spec `spec/render/vision-smooth.md` VS1). A picture of a played game works its flags out from it, so the lit squares, the seen
/// memory and the cut-aways follow the look a little late and in steps, as the stock's lighting thread's do. Scenes carry none: their player's flags
/// are worked out from his place and facing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlaggedView {
	/// The place the flags were worked out from, east and south.
	pub position: (f64, f64),
	/// The direction he looked in, a unit vector on the map (east, south).
	pub axis: (f64, f64),
	/// The cone value of the view, in degrees.
	pub cone_degrees: f64,
}
