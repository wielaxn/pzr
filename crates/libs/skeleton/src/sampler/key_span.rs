use crate::clip::Keyed;

/// Where a time falls among the keys of one channel: the two keys that frame it and how far it is from the first to the second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct KeySpan {
	pub(super) from: usize,
	pub(super) to: usize,
	pub(super) fraction: f32,
}

/// Finds the span of `tick` among keys sorted by time (spec animation-clips AC9). `keys` must not be empty.
///
/// Before the first key the span is the first key alone. At or after the last key it is the last two keys, so a time past the end
/// extrapolates; the track clock keeps times from going past the end. Two keys with equal times give the later key's values.
pub(super) fn find_span<K: Keyed>(keys: &[K], tick: f32) -> KeySpan {
	let last = keys.len() - 1;
	if tick < keys[0].tick() as f32 || last == 0 {
		return KeySpan {
			from: 0,
			to: 0,
			fraction: 0.0,
		};
	}
	let after = keys
		.partition_point(|k| (k.tick() as f32) <= tick)
		.min(last);
	let from = after - 1;
	let (start, end) = (keys[from].tick() as f32, keys[after].tick() as f32);
	let fraction = if end > start {
		(tick - start) / (end - start)
	} else {
		1.0
	};
	KeySpan {
		from,
		to: after,
		fraction,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::clip::VectorKey;

	fn keys(ticks: &[u32]) -> Vec<VectorKey> {
		ticks
			.iter()
			.map(|&tick| VectorKey {
				tick,
				value: [0.0; 3],
			})
			.collect()
	}

	#[test]
	fn before_the_first_key_the_first_key_holds() {
		let s = find_span(&keys(&[10, 20]), 5.0);
		assert_eq!((s.from, s.to, s.fraction), (0, 0, 0.0));
	}

	#[test]
	fn inside_a_span_the_fraction_is_linear_in_ticks() {
		let s = find_span(&keys(&[0, 100, 300]), 200.0);
		assert_eq!((s.from, s.to), (1, 2));
		assert!((s.fraction - 0.5).abs() < 1e-6);
	}

	#[test]
	fn at_the_last_key_the_last_span_ends_at_one_and_past_it_extrapolates() {
		let k = keys(&[0, 100, 300]);
		assert_eq!(find_span(&k, 300.0).fraction, 1.0);
		assert!((find_span(&k, 400.0).fraction - 1.5).abs() < 1e-6);
	}

	#[test]
	fn equal_times_give_the_later_key() {
		let s = find_span(&keys(&[0, 50, 50, 100]), 50.0);
		assert_eq!((s.from, s.to), (2, 3));
		let two = find_span(&keys(&[50, 50]), 50.0);
		assert_eq!(two.fraction, 1.0);
	}
}
