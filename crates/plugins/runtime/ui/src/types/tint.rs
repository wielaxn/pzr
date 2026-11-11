/// The colour a draw call gives: red, green, blue and alpha as numbers from 0 to 1 (spec/ui/drawing.md D8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
	pub red: f64,
	pub green: f64,
	pub blue: f64,
	pub alpha: f64,
}

impl Tint {
	pub const fn new(
		red: f64,
		green: f64,
		blue: f64,
		alpha: f64,
	) -> Tint {
		Tint {
			red,
			green,
			blue,
			alpha,
		}
	}

	/// White with the given alpha: the tint of the draw calls that take only an alpha.
	pub const fn white(alpha: f64) -> Tint {
		Tint::new(1.0, 1.0, 1.0, alpha)
	}
}
