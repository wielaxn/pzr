//! The render rules for one zoom factor.

use pz_render_shared::rules::RenderRules;

/// How close to a whole number the magnification of a zoomed-in picture has to be to count as whole.
const WHOLE_MAGNIFICATION_SLACK: f64 = 1e-6;

/// Whether the picture is shown at a whole number of window pixels to a source pixel (zoom 1, 0.5, 0.25): every source pixel is then
/// copied to the same number of window pixels and nearest neighbour is as clean as it can be.
fn is_whole_magnification(zoom: f64) -> bool {
	let magnification = 1.0 / zoom;
	zoom <= 1.0 && (magnification - magnification.round()).abs() < WHOLE_MAGNIFICATION_SLACK
}

/// The rules a picture of `zoom` is put through the final pass with. A picture scaled by nearest neighbour at a ratio that is not a whole
/// number (zoomed out, or zoomed in by 4/3 at 0.75) takes whichever source pixel the camera puts under each window pixel, some
/// of them twice and some not at all, and that pattern crawls over the picture while the camera moves: it shimmers. The stock filter
/// averages the source pixels and does not. So the profile's choice for the sharp square pixels of `fix-zoom-filter` stands only at the
/// zoom levels with a whole magnification, where the stock reads nearest as well.
pub fn rules_for_zoom(
	rules: &RenderRules,
	zoom: f64,
) -> RenderRules {
	let mut rules = *rules;
	if !is_whole_magnification(zoom) {
		// pzr:fix Q113 outside the zoom levels with a whole magnification the stock's averaging filter is used in every profile, because the nearest-neighbour read shimmers while the camera moves (shimmer.py --all-levels)
		rules.zoom_filter_is_the_stocks = true;
	}
	rules
}

#[cfg(test)]
mod tests {
	use super::*;

	fn nearest_everywhere() -> RenderRules {
		RenderRules {
			zoom_filter_is_the_stocks: false,
			..RenderRules::FAITHFUL
		}
	}

	#[test]
	fn zoomed_out_the_stock_filter_is_used_even_when_the_profile_asks_for_nearest() {
		for zoom in [1.25, 1.5, 1.75, 2.0, 2.5] {
			assert!(
				rules_for_zoom(&nearest_everywhere(), zoom).zoom_filter_is_the_stocks,
				"zoom {zoom}"
			);
		}
	}

	#[test]
	fn three_quarters_is_a_ratio_of_four_to_three_and_uses_the_stock_filter() {
		assert!(rules_for_zoom(&nearest_everywhere(), 0.75).zoom_filter_is_the_stocks);
	}

	#[test]
	fn at_zoom_one_and_at_whole_magnifications_the_profile_choice_stands() {
		for zoom in [0.25, 0.5, 1.0] {
			assert!(
				!rules_for_zoom(&nearest_everywhere(), zoom).zoom_filter_is_the_stocks,
				"zoom {zoom}"
			);
			assert!(
				rules_for_zoom(&RenderRules::FAITHFUL, zoom).zoom_filter_is_the_stocks,
				"zoom {zoom}"
			);
		}
	}

	#[test]
	fn no_other_rule_changes() {
		let rules = nearest_everywhere();
		let zoomed = rules_for_zoom(&rules, 2.0);
		assert_eq!(
			RenderRules {
				zoom_filter_is_the_stocks: false,
				..zoomed
			},
			rules
		);
	}
}
