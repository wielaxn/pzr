use glam::Quat;

/// The two rotations are blended along the great arc only when `1 - |dot|` is above this; closer ones use plain linear weights (spec
/// animation-clips AC12: within about 52 degrees of each other, `|dot|` above 0.9).
const LINEAR_BLEND_BELOW: f32 = 0.1;

/// The engine's rotation blend (spec animation-clips AC12, AC19b): `fraction` of the way from `from` to `to` along the shortest arc, with
/// plain linear weights when the two are close, and the result normalised. A fraction of 0 gives `from` and 1 gives `to`.
pub fn blend_rotations(from: Quat, to: Quat, fraction: f32) -> Quat {
	let dot = from.dot(to);
	let (weight_from, weight_to) = blend_weights(dot.abs(), fraction);
	let direction = if dot < 0.0 { -1.0 } else { 1.0 };
	(from * weight_from + to * (weight_to * direction)).normalize()
}

fn blend_weights(closeness: f32, fraction: f32) -> (f32, f32) {
	if 1.0 - closeness <= LINEAR_BLEND_BELOW {
		return (1.0 - fraction, fraction);
	}
	let angle = closeness.min(1.0).acos();
	let sine = angle.sin();
	(
		(angle * (1.0 - fraction)).sin() / sine,
		(angle * fraction).sin() / sine,
	)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn turned(degrees: f32) -> Quat {
		Quat::from_rotation_y(degrees.to_radians())
	}

	#[test]
	fn the_ends_of_the_blend_are_its_inputs() {
		for degrees in [10.0, 80.0, 170.0] {
			assert!(
				blend_rotations(Quat::IDENTITY, turned(degrees), 0.0).dot(Quat::IDENTITY) > 0.99999
			);
			assert!(
				blend_rotations(Quat::IDENTITY, turned(degrees), 1.0).dot(turned(degrees))
					> 0.99999
			);
		}
	}

	#[test]
	fn a_wide_blend_is_spherical() {
		let half = blend_rotations(Quat::IDENTITY, turned(120.0), 0.25);
		assert!(half.dot(turned(30.0)) > 0.99999);
	}

	#[test]
	fn a_close_blend_has_linear_weights_so_it_falls_short_of_the_arc() {
		// 45 degrees is inside the linear range: a fifth of the way is a fraction of the turn a little under a fifth.
		let angle = 2.0
			* blend_rotations(Quat::IDENTITY, turned(45.0), 0.2)
				.y
				.atan2(blend_rotations(Quat::IDENTITY, turned(45.0), 0.2).w);
		let ratio = angle.to_degrees() / 9.0;
		assert!(ratio < 1.0 && ratio > 0.98, "{ratio}");
	}

	#[test]
	fn the_shorter_arc_is_taken_when_the_inputs_lie_on_opposite_hemispheres() {
		let blended = blend_rotations(Quat::IDENTITY, -turned(60.0), 0.5);
		assert!(blended.dot(turned(30.0)).abs() > 0.99999);
	}
}
