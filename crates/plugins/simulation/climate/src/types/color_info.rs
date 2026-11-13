//! A climate colour: how it looks outside and how it looks indoors.

use super::rgba::Rgba;

/// The exterior and interior colour of one climate colour (`ClimateColorInfo`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorInfo {
	pub exterior: Rgba,
	pub interior: Rgba,
}

impl ColorInfo {
	/// The colour a share of the way from this one to `other`, outside and inside alike.
	pub fn blend(
		self,
		other: ColorInfo,
		share: f32,
	) -> ColorInfo {
		ColorInfo {
			exterior: self.exterior.blend(other.exterior, share),
			interior: self.interior.blend(other.interior, share),
		}
	}
}
