//! How strongly the ring is drawn (spec render.aimring.alpha.001, AR12).

/// The alpha of each value of the option `iso_cursor` from 1 up; the value 0 draws no ring. spec: aim-ring AR12, measured to the third decimal.
const ALPHA_OF_OPTION_VALUE: [f32; 6] = [0.05, 0.10, 0.15, 0.30, 0.50, 0.75];

/// The ring's alpha for the option's value, or nothing when the ring is off (value 0 or a value past the table).
pub fn ring_alpha(iso_cursor: u32) -> Option<f32> {
	let index = usize::try_from(iso_cursor.checked_sub(1)?).ok()?;
	ALPHA_OF_OPTION_VALUE.get(index).copied()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_option_values_give_the_measured_alphas() {
		let alphas: Vec<Option<f32>> = (0..=6).map(ring_alpha).collect();
		assert_eq!(
			alphas,
			[None, Some(0.05), Some(0.1), Some(0.15), Some(0.3), Some(0.5), Some(0.75)]
		);
	}

	#[test]
	fn a_value_past_the_table_draws_nothing() {
		assert_eq!(ring_alpha(7), None);
	}
}
