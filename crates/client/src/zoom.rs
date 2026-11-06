//! The zoom factors a player can pick (spec `render.projection.zoom.001`, Z1): 0.25, 0.5, 0.75, 1.0, 1.25, 1.5,
//! 1.75, 2.0 and 2.5. A larger factor shows more of the world (zoomed out), a smaller one shows less (zoomed in).

/// The reachable zoom factors, smallest (closest) first.
pub const ZOOM_FACTORS: [f64; 9] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5];

/// A place in [`ZOOM_FACTORS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoomLevel(usize);

impl ZoomLevel {
	/// No zoom: factor 1.0.
	pub const NORMAL: ZoomLevel = ZoomLevel(3);

	/// The level whose factor is nearest to `factor`.
	pub fn nearest(factor: f64) -> ZoomLevel {
		let distance = |level: &usize| (ZOOM_FACTORS[*level] - factor).abs();
		let best = (0..ZOOM_FACTORS.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)));
		ZoomLevel(best.unwrap_or(Self::NORMAL.0))
	}

	/// The zoom factor of this level.
	pub fn factor(self) -> f64 {
		ZOOM_FACTORS[self.0]
	}

	/// One step closer (a smaller factor); stays at the closest level.
	pub fn zoomed_in(self) -> ZoomLevel {
		ZoomLevel(self.0.saturating_sub(1))
	}

	/// One step further away (a larger factor); stays at the furthest level.
	pub fn zoomed_out(self) -> ZoomLevel {
		ZoomLevel((self.0 + 1).min(ZOOM_FACTORS.len() - 1))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn normal_is_a_factor_of_one() {
		assert_eq!(ZoomLevel::NORMAL.factor(), 1.0);
	}

	#[test]
	fn stepping_in_goes_to_smaller_factors_and_stops_at_the_closest() {
		let mut level = ZoomLevel::NORMAL;
		let mut seen = vec![level.factor()];
		for _ in 0..6 {
			level = level.zoomed_in();
			seen.push(level.factor());
		}
		assert_eq!(seen, [1.0, 0.75, 0.5, 0.25, 0.25, 0.25, 0.25]);
	}

	#[test]
	fn stepping_out_visits_every_factor_up_to_two_and_a_half() {
		let mut level = ZoomLevel::NORMAL;
		let mut seen = Vec::new();
		for _ in 0..7 {
			level = level.zoomed_out();
			seen.push(level.factor());
		}
		assert_eq!(seen, [1.25, 1.5, 1.75, 2.0, 2.5, 2.5, 2.5]);
	}

	#[test]
	fn the_nearest_level_of_an_odd_factor() {
		assert_eq!(ZoomLevel::nearest(1.0), ZoomLevel::NORMAL);
		assert_eq!(ZoomLevel::nearest(1.9).factor(), 2.0);
		assert_eq!(ZoomLevel::nearest(10.0).factor(), 2.5);
		assert_eq!(ZoomLevel::nearest(0.0).factor(), 0.25);
	}
}
