use super::*;

/// The identity permutation: each lattice value is its own index, so corner values can be worked out by hand.
fn identity() -> [u8; PERMUTATION_LENGTH] {
	std::array::from_fn(|index| index as u8)
}

fn single_layer(seed: u8, frequency: f32, weight: f32) -> LayeredNoise {
	LayeredNoise::new(
		&identity(),
		&[NoiseLayer {
			seed,
			frequency,
			weight,
		}],
	)
}

#[test]
fn at_a_cell_corner_the_value_is_the_corner_looked_up_twice() {
	// Seed 0, identity permutation: corner (3, 4) is lookup[lookup[3] + 4] = 7.
	let noise = single_layer(0, 1.0, 1.0);
	assert_eq!(noise.at(3.0, 4.0), 7.0 / 255.0);
}

#[test]
fn the_seed_turns_the_lookup() {
	// Seed 10: lookup[k] = k - 10 (mod 256). Corner (20, 5): lookup[20] = 10, 10 + 5 = 15, lookup[15] = 5.
	let noise = single_layer(10, 1.0, 1.0);
	assert_eq!(noise.at(20.0, 5.0), 5.0 / 255.0);
}

#[test]
fn halfway_between_two_corners_the_quintic_fade_gives_the_middle() {
	// Corners (0, 0) = 0 and (1, 0) = 1, fade(0.5) = 0.5.
	let noise = single_layer(0, 1.0, 1.0);
	assert_eq!(noise.at(0.5, 0.0), 0.5 / 255.0);
}

#[test]
fn the_frequency_scales_the_position() {
	let noise = single_layer(0, 2.0, 1.0);
	assert_eq!(noise.at(1.5, 2.0), single_layer(0, 1.0, 1.0).at(3.0, 4.0));
}

#[test]
fn the_cell_repeats_every_255_not_256() {
	let noise = single_layer(0, 1.0, 1.0);
	assert_eq!(noise.at(255.0, 3.0), noise.at(0.0, 3.0));
	assert_eq!(noise.at(3.0, 255.0), noise.at(3.0, 0.0));
	assert_ne!(noise.at(256.0, 3.0), noise.at(0.0, 3.0));
}

#[test]
fn layers_are_averaged_by_their_weights() {
	let layers = [
		NoiseLayer {
			seed: 0,
			frequency: 1.0,
			weight: 1.0,
		},
		NoiseLayer {
			seed: 10,
			frequency: 1.0,
			weight: 3.0,
		},
	];
	let noise = LayeredNoise::new(&identity(), &layers);
	// Layer 0 at (3, 4) is 7; layer 1 (seed 10): lookup[3] = 249, 249 + 4 = 253, lookup[253] = 243.
	// (7 * 1 + 243 * 3) / 4 = 184.
	assert_eq!(noise.at(3.0, 4.0), 184.0 / 255.0);
}

#[test]
fn values_stay_between_zero_and_one() {
	let permutation: [u8; PERMUTATION_LENGTH] = std::array::from_fn(|i| ((i * 7 + 3) % 256) as u8);
	let layers = [
		NoiseLayer {
			seed: 16,
			frequency: 0.5,
			weight: 3.0,
		},
		NoiseLayer {
			seed: 32,
			frequency: 2.0,
			weight: 5.0,
		},
		NoiseLayer {
			seed: 64,
			frequency: 5.0,
			weight: 8.0,
		},
	];
	let noise = LayeredNoise::new(&permutation, &layers);
	for step in 0..2000 {
		let value = noise.at(step as f32 * 0.37, step as f32 * 1.13);
		assert!((0.0..=1.0).contains(&value), "{value} at step {step}");
	}
}

#[test]
fn odd_positions_and_empty_layers_do_not_panic() {
	let noise = single_layer(255, 8.0, 2.0);
	for (x, y) in [
		(-5.5, 3.0),
		(f32::NAN, 0.0),
		(f32::INFINITY, -1.0),
		(1.0e12, -1.0e12),
	] {
		let _ = noise.at(x, y);
	}
	let empty = LayeredNoise::new(&identity(), &[]);
	assert_eq!(empty.at(1.0, 2.0), 0.0);
}
