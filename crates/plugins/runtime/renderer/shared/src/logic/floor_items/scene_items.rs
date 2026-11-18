//! The floor items a scene file places.

use super::FloorItem;
use crate::scene::{SceneObjectKind, Shot};

/// The floor items of a shot's objects, in the order the scene lists them.
pub fn scene_items(shot: &Shot) -> Vec<FloorItem> {
	shot.objects
		.iter()
		.filter_map(|object| match &object.kind {
			SceneObjectKind::Item {
				full_type,
				at,
				height,
				turn_degrees,
			} => Some(FloorItem {
				square: (object.x, object.y, object.z),
				full_type: full_type.clone(),
				offset: *at,
				height: *height,
				turn_degrees: turn_degrees.unwrap_or(0.0),
				highlight: None,
			}),
			_ => None,
		})
		.collect()
}
