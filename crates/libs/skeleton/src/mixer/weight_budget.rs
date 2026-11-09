use super::limits::MIN_BONE_CONTRIBUTION;

/// Shares the unit budget of one bone among the weights of the tracks that play on it (spec animation-clips AC12).
///
/// `weights` are in mixing order (lowest first) and the budget goes to the last one first, so a higher layer takes weight from the ones
/// below it. A weight of [`MIN_BONE_CONTRIBUTION`] or less is skipped. Each share is the weight or what is left of the budget, whichever is
/// smaller. The shares are written to `shares` (same length, 0 for a skipped entry) and the budget that nobody took is returned: the part
/// of the bone's pose that comes from the previous update.
pub fn share_budget(weights: &[f32], shares: &mut [f32]) -> f32 {
	let mut budget = 1.0f32;
	for (weight, share) in weights.iter().zip(shares.iter_mut()).rev() {
		if *weight <= MIN_BONE_CONTRIBUTION {
			*share = 0.0;
			continue;
		}
		*share = weight.min(budget);
		budget = (budget - weight).max(0.0);
	}
	budget
}

#[cfg(test)]
mod tests {
	use super::*;

	fn share(weights: &[f32]) -> (Vec<f32>, f32) {
		let mut shares = vec![0.0; weights.len()];
		let leftover = share_budget(weights, &mut shares);
		(shares, leftover)
	}

	#[test]
	fn the_highest_entry_is_served_first() {
		let (shares, leftover) = share(&[0.8, 0.6]);
		assert!((shares[1] - 0.6).abs() < 1e-6);
		assert!((shares[0] - 0.4).abs() < 1e-6);
		assert_eq!(leftover, 0.0);
	}

	#[test]
	fn what_nobody_takes_is_left_for_the_previous_pose() {
		let (shares, leftover) = share(&[0.25, 0.5]);
		assert_eq!(shares, [0.25, 0.5]);
		assert!((leftover - 0.25).abs() < 1e-6);
	}

	#[test]
	fn faint_weights_are_skipped() {
		let (shares, leftover) = share(&[0.0005, 0.001, 0.3]);
		assert_eq!(shares, [0.0, 0.0, 0.3]);
		assert!((leftover - 0.7).abs() < 1e-6);
	}

	#[test]
	fn shares_and_leftover_always_add_up_to_one_and_never_exceed_a_weight() {
		// A fixed pseudo-random walk over weight lists (a linear congruential generator, so the test needs no crate).
		let mut state = 0x2545_f491u32;
		let mut next = || {
			state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
			(state >> 8) as f32 / (1u32 << 24) as f32
		};
		for _ in 0..2000 {
			let count = 1 + (next() * 8.0) as usize;
			let weights: Vec<f32> = (0..count)
				.map(|_| if next() < 0.2 { 0.0 } else { next() * 1.5 })
				.collect();
			let (shares, leftover) = share(&weights);
			let total: f32 = shares.iter().sum::<f32>() + leftover;
			assert!(
				(total - 1.0).abs() < 1e-5,
				"{weights:?} -> {shares:?} + {leftover}"
			);
			assert!((0.0..=1.0).contains(&leftover));
			for (share, weight) in shares.iter().zip(&weights) {
				assert!(*share <= *weight + 1e-6);
			}
			// Order: an entry gets what its weight asks for or what the entries above it left, whichever is smaller.
			for lower in 0..count {
				let above: f32 = weights[lower + 1..]
					.iter()
					.filter(|w| **w > MIN_BONE_CONTRIBUTION)
					.sum();
				let expected = if weights[lower] > MIN_BONE_CONTRIBUTION {
					weights[lower].min((1.0 - above).max(0.0))
				} else {
					0.0
				};
				assert!(
					(shares[lower] - expected).abs() < 1e-5,
					"{weights:?} -> {shares:?}"
				);
			}
		}
	}

	#[test]
	fn a_lower_entry_gets_nothing_once_a_higher_one_takes_the_whole_budget() {
		let (shares, leftover) = share(&[0.5, 0.4, 1.0]);
		assert_eq!(shares, [0.0, 0.0, 1.0]);
		assert_eq!(leftover, 0.0);
	}
}
