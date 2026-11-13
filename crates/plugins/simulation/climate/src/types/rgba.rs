//! A colour with its alpha, each part 0 to 1.

/// Red, green, blue and alpha.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rgba {
	pub red: f32,
	pub green: f32,
	pub blue: f32,
	pub alpha: f32,
}

impl Rgba {
	pub fn new(
		red: f32,
		green: f32,
		blue: f32,
		alpha: f32,
	) -> Rgba {
		Rgba {
			red,
			green,
			blue,
			alpha,
		}
	}

	/// The colour a share of the way from this one to `other`.
	pub fn blend(
		self,
		other: Rgba,
		share: f32,
	) -> Rgba {
		let mix = |from: f32, to: f32| from + (to - from) * share;
		Rgba::new(
			mix(self.red, other.red),
			mix(self.green, other.green),
			mix(self.blue, other.blue),
			mix(self.alpha, other.alpha),
		)
	}
}
