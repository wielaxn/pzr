//! The weights of the clips of a node's blend field (animation-state AS16; the pick outside every triangle is `blend_outline`, AS39).

use pz_data_characters::animsets::{AnimNode, BlendEntry};

use super::blend_outline::outline_shares;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::types::TieRule;

/// A barycentric weight below this is 0 (AS16).
const SMALL_WEIGHT: f32 = 1e-4;
/// A point outside every triangle is scaled by this about the origin before it is projected onto the outline (AS16).
const OUTSIDE_SCALE: f32 = 1.1;
/// A triangle with less area than this has no inside.
const FLAT_AREA: f32 = 1e-9;

/// The share each track of the node gets, in the order of the node's tracks: one per blend entry, or a single share for a node without a
/// field (its scalar, clamped to 0..1, 1 when the node names none). `rule` orders the outline points that tie, when the point lies outside
/// every triangle (AS39).
pub fn field_shares(
	node: &AnimNode,
	variables: &AnimationVariables,
	rule: TieRule,
) -> Vec<f32> {
	if node.blend_entries.is_empty() {
		return vec![plain_scalar(node, variables)];
	}
	let point = [scalar(&node.scalar_x, variables), scalar(&node.scalar_y, variables)];
	let mut shares = vec![0.0; node.blend_entries.len()];
	if let Some((corners, weights)) = triangle_containing(node, point) {
		for (corner, weight) in corners.iter().zip(weights) {
			shares[*corner] = if weight < SMALL_WEIGHT {
				0.0
			} else {
				weight
			};
		}
		return shares;
	}
	match outline_shares(node, [point[0] * OUTSIDE_SCALE, point[1] * OUTSIDE_SCALE], rule) {
		Some(on_outline) => {
			for (entry, share) in on_outline {
				shares[entry] = share;
			}
		}
		None => shares[primary_entry(node)] = 1.0,
	}
	shares
}

/// The entry of the blend field that plays the node's own clip (the first, when none does).
pub fn primary_entry(node: &AnimNode) -> usize {
	node.blend_entries
		.iter()
		.position(|entry| entry.clip.eq_ignore_ascii_case(&node.clip))
		.unwrap_or(0)
}

fn plain_scalar(
	node: &AnimNode,
	variables: &AnimationVariables,
) -> f32 {
	match &node.scalar_x {
		Some(name) => variables.number(name).clamp(0.0, 1.0),
		None => 1.0,
	}
}

fn scalar(
	name: &Option<String>,
	variables: &AnimationVariables,
) -> f32 {
	name.as_deref().map_or(0.0, |name| variables.number(name))
}

fn position(entry: &BlendEntry) -> [f32; 2] {
	[entry.x, entry.y]
}

fn triangle_containing(
	node: &AnimNode,
	point: [f32; 2],
) -> Option<([usize; 3], [f32; 3])> {
	node.blend_triangles.iter().find_map(|corners| {
		let [a, b, c] = corners.map(|corner| position(&node.blend_entries[corner]));
		let weights = barycentric(point, a, b, c)?;
		weights.iter().all(|weight| *weight >= -SMALL_WEIGHT).then_some((*corners, weights))
	})
}

/// The weights of `point` in the triangle `a b c`; `None` for a triangle with no area.
fn barycentric(
	point: [f32; 2],
	a: [f32; 2],
	b: [f32; 2],
	c: [f32; 2],
) -> Option<[f32; 3]> {
	let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
	if area.abs() < FLAT_AREA {
		return None;
	}
	let weight_b = ((point[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (point[1] - a[1])) / area;
	let weight_c = ((b[0] - a[0]) * (point[1] - a[1]) - (point[0] - a[0]) * (b[1] - a[1])) / area;
	Some([1.0 - weight_b - weight_c, weight_b, weight_c])
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_characters::animsets::NodeSpeed;

	fn field(
		entries: &[(&str, f32, f32)],
		triangles: &[[usize; 3]],
		x: &str,
		y: &str,
	) -> AnimNode {
		AnimNode {
			name: "field".into(),
			clip: entries[0].0.into(),
			priority: 5,
			condition_priority: 0,
			looped: true,
			blend_in: 0.0,
			blend_out: -1.0,
			speed: NodeSpeed::Scale(1.0),
			speed_random: (1.0, 1.0),
			alternate_clips: Vec::new(),
			random_advance: 0.0,
			scalar_x: Some(x.into()),
			scalar_y: Some(y.into()),
			conditions: Vec::new(),
			events: Vec::new(),
			transitions: Vec::new(),
			blend_entries: entries
				.iter()
				.enumerate()
				.map(|(i, (clip, x, y))| BlendEntry {
					reference_id: i as u32 + 1,
					clip: (*clip).into(),
					x: *x,
					y: *y,
				})
				.collect(),
			blend_triangles: triangles.to_vec(),
			bone_weights: Vec::new(),
			deferred_bone: "Translation_Data".into(),
			deferred_axis: "Y".into(),
			use_deferred_movement: true,
			use_deferred_rotation: false,
			deferred_rotation_scale: 1.0,
			sync_tracking: true,
			early_transition_out: false,
			reversed: false,
			max_torso_twist: 15.0,
			is_ragdoll: false,
		}
	}

	fn set(
		variables: &mut AnimationVariables,
		x: f32,
		y: f32,
	) {
		variables.set_number("x", x);
		variables.set_number("y", y);
	}

	/// The stock walk field: the walk at (0, 1), the slow walk at (0, 0) and the limps to the sides.
	fn walk_field() -> AnimNode {
		field(
			&[("LimpR", 0.5, 1.0), ("LimpL", -0.5, 1.0), ("Walk", 0.0, 1.0), ("Slow", 0.0, 0.0)],
			&[[1, 2, 3], [2, 0, 3]],
			"x",
			"y",
		)
	}

	#[test]
	fn a_point_inside_a_triangle_gets_its_barycentric_weights() {
		let mut variables = AnimationVariables::default();
		set(&mut variables, 0.0, 0.8);
		let shares = field_shares(&walk_field(), &variables, TieRule::FarthestFirst);
		assert!((shares[2] - 0.8).abs() < 1e-5 && (shares[3] - 0.2).abs() < 1e-5, "{shares:?}");
		assert_eq!(shares[0] + shares[1], 0.0);
	}

	fn idle_field() -> AnimNode {
		// The idle field: all three entries on the line x = 0, so no triangle has an inside.
		field(
			&[("Idle", 0.0, 0.0), ("Breathing", 0.0, 1.0), ("Idle2", 0.0, 0.04)],
			&[[0, 1, 2]],
			"x",
			"y",
		)
	}

	#[test]
	fn the_idle_field_gives_the_breathing_a_share_in_variant_x_and_none_in_variant_y() {
		let mut variables = AnimationVariables::default();
		set(&mut variables, 0.01, 0.01);
		let node = idle_field();
		let variant_x = field_shares(&node, &variables, TieRule::FarthestFirst);
		assert!(
			(variant_x[0] - 0.989).abs() < 5e-4
				&& (variant_x[1] - 0.011).abs() < 5e-4
				&& variant_x[2] == 0.0,
			"{variant_x:?}"
		);
		assert_eq!(field_shares(&node, &variables, TieRule::NearestFirst), vec![0.0, 0.0, 1.0]);
	}

	#[test]
	fn a_point_outside_a_field_with_no_tie_does_not_depend_on_the_rule() {
		let mut variables = AnimationVariables::default();
		set(&mut variables, 0.0, 1.2);
		let node = walk_field();
		let first = field_shares(&node, &variables, TieRule::FarthestFirst);
		assert_eq!(first, vec![0.0, 0.0, 1.0, 0.0]);
		assert_eq!(field_shares(&node, &variables, TieRule::NearestFirst), first);
		assert_eq!(field_shares(&node, &variables, TieRule::Drawn(7)), first);
	}

	#[test]
	fn a_plain_node_scales_by_its_clamped_scalar() {
		let mut node = field(&[("Clip", 0.0, 0.0)], &[], "x", "y");
		node.blend_entries.clear();
		node.scalar_y = None;
		let mut variables = AnimationVariables::default();
		variables.set_number("x", 3.0);
		assert_eq!(field_shares(&node, &variables, TieRule::Drawn(0)), vec![1.0]);
		variables.set_number("x", 0.4);
		assert_eq!(field_shares(&node, &variables, TieRule::Drawn(0)), vec![0.4]);
		node.scalar_x = None;
		assert_eq!(field_shares(&node, &variables, TieRule::Drawn(0)), vec![1.0]);
	}
}
