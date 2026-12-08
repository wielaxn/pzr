//! A running camera follows the options screen: the zoom list, the zoom switch, the automatic zoom and the pans change while the game is played
//! (spec `spec/render/camera.md` Z1, Z4, Z6).

use pz_entities::Resources;
use pz_input::logic::input_map::input_map_bind_button;
use pz_input::logic::modified_key::input_map_bind_modified_key;
use pz_input::{IntoAction, ResourceInputMap};

use crate::ecs::resources::options::CameraOptions;
use crate::logic::zoom_list::ZoomList;
use crate::logic::zoom_state::ZoomState;
use crate::types::key_bindings::KeyBindings;

/// The keys bound to the client's actions right now, so a rebinding knows what to take away.
#[derive(Debug, Clone)]
pub struct BoundClientKeys(pub KeyBindings);

/// Brings a camera that is running to `new` options. A change of the list's levels gives the zoom back its neutral level (Z1); an option that did not change
/// leaves the zoom where it is. A list text that is not a list keeps the list the camera had.
pub fn follow_camera_options(resources: &Resources, new: &CameraOptions) {
	let Some(mut held) = resources.write::<CameraOptions>() else {
		return;
	};
	let old = std::mem::replace(&mut *held, new.clone());
	drop(held);
	let Some(mut zoom) = resources.write::<ZoomState>() else {
		return;
	};
	if let Some(list) = changed_list(&old.zoom_levels_text, &new.zoom_levels_text) {
		zoom.replace_list(list);
	}
	if old.zoom_enabled != new.zoom_enabled {
		zoom.set_enabled(new.zoom_enabled);
	}
	if old.auto_zoom != new.auto_zoom {
		zoom.set_automatic(new.auto_zoom);
	}
}

/// The list the new text makes when it is another list than the old text made. An options screen writes the list it shows in its own order and without the
/// level that is always there, so a text of other spelling that makes the same levels is no change of the list.
// pzr:dev D1576 a list text that makes the same levels as the old one (another order, the always-present 100 written or left out) leaves the zoom where it is
fn changed_list(old: &str, new: &str) -> Option<ZoomList> {
	let list = ZoomList::from_option_text(new).ok()?;
	(ZoomList::from_option_text(old).ok().as_ref() != Some(&list)).then_some(list)
}

/// Rebinds the client's key actions while the program runs (the options screen's key bindings changed): the keys of the old bindings are taken
/// away from the input map and the new ones bound. Keys the input map holds for other purposes stay.
pub fn follow_key_bindings(resources: &Resources, new: KeyBindings) {
	let Some(mut input_map) = resources.write::<ResourceInputMap>() else {
		return;
	};
	if let Some(bound) = resources.read::<BoundClientKeys>() {
		unbind(&mut input_map, &bound.0);
	}
	for (key, action) in &new.pairs {
		input_map_bind_button(&mut input_map, action.into_action(), *key);
	}
	for (modified, action) in &new.modified {
		input_map_bind_modified_key(
			&mut input_map,
			action.into_action(),
			modified.modifiers,
			modified.key,
		);
	}
	drop(input_map);
	if let Some(mut bound) = resources.write::<BoundClientKeys>() {
		bound.0 = new;
	}
}

/// Takes the keys of `old` away: a plain key only where it still drives the action the old bindings gave it, a chord of the modified keys with
/// the actions the old bindings gave them.
fn unbind(input_map: &mut ResourceInputMap, old: &KeyBindings) {
	for (key, action) in &old.pairs {
		if input_map.single_action_map.get(key) == Some(&action.into_action()) {
			input_map.single_action_map.remove(key);
		}
	}
	let modified_actions: Vec<_> = old
		.modified
		.iter()
		.map(|(_, action)| action.into_action())
		.collect();
	input_map
		.chord_action_map
		.retain(|_, chord| !modified_actions.contains(&chord.action));
	input_map.keys_in_chords = input_map
		.chord_action_map
		.values()
		.flat_map(|chord| chord.keys.iter().copied())
		.collect();
}

#[cfg(test)]
mod tests {
	use super::*;

	fn resources_with(options: &CameraOptions) -> Resources {
		let mut resources = Resources::new();
		let list = ZoomList::from_option_text(&options.zoom_levels_text).expect("a list");
		resources.insert(options.clone());
		resources.insert(ZoomState::new(list, 1.0));
		resources
	}

	#[test]
	fn the_options_the_camera_holds_become_the_new_ones() {
		let resources = resources_with(&CameraOptions::default());
		let new = CameraOptions {
			pan_while_aiming: false,
			..CameraOptions::default()
		};
		follow_camera_options(&resources, &new);
		assert_eq!(*resources.read::<CameraOptions>().expect("held"), new);
	}

	#[test]
	fn the_zoom_switch_and_the_automatic_zoom_follow_the_options() {
		let resources = resources_with(&CameraOptions::default());
		let new = CameraOptions {
			zoom_enabled: false,
			auto_zoom: true,
			..CameraOptions::default()
		};
		follow_camera_options(&resources, &new);
		let zoom = resources.read::<ZoomState>().expect("held");
		assert!(!zoom.is_enabled());
		assert!(zoom.is_automatic());
	}

	#[test]
	fn a_new_list_replaces_the_list_and_an_unchanged_list_leaves_the_zoom() {
		let resources = resources_with(&CameraOptions::default());
		resources.write::<ZoomState>().expect("held").scroll(1);
		let moved = resources.read::<ZoomState>().expect("held").target();
		let same = CameraOptions {
			pan_while_driving: true,
			..CameraOptions::default()
		};
		follow_camera_options(&resources, &same);
		assert_eq!(resources.read::<ZoomState>().expect("held").target(), moved);
		let other = CameraOptions {
			zoom_levels_text: "50;200".to_owned(),
			..same
		};
		follow_camera_options(&resources, &other);
		assert_eq!(resources.read::<ZoomState>().expect("held").target(), 1.0);
	}

	// ledger: camera.zoom.reapply.001
	#[test]
	fn a_text_of_another_spelling_that_makes_the_same_levels_leaves_the_zoom() {
		let fresh = CameraOptions {
			zoom_levels_text: "50;75;125;150;175;200".to_owned(),
			..CameraOptions::default()
		};
		let resources = resources_with(&fresh);
		resources.write::<ZoomState>().expect("held").scroll(1);
		let moved = resources.read::<ZoomState>().expect("held").target();
		for spelling in ["200;175;150;125;75;50", "50;75;100;125;150;175;200", "200;175;150;125;100;75;50"] {
			let again = CameraOptions {
				zoom_levels_text: spelling.to_owned(),
				..fresh.clone()
			};
			follow_camera_options(&resources, &again);
			assert_eq!(resources.read::<ZoomState>().expect("held").target(), moved, "{spelling}");
		}
		let other = CameraOptions {
			zoom_levels_text: "200;175;150;125;75".to_owned(),
			..fresh
		};
		follow_camera_options(&resources, &other);
		assert_eq!(resources.read::<ZoomState>().expect("held").target(), 1.0);
	}

	fn bound_resources(keys: &KeyBindings) -> Resources {
		let mut resources = Resources::new();
		let mut map = ResourceInputMap::default();
		for (key, action) in &keys.pairs {
			input_map_bind_button(&mut map, action.into_action(), *key);
		}
		resources.insert(map);
		resources.insert(BoundClientKeys(keys.clone()));
		resources
	}

	#[test]
	fn a_rebound_key_drives_the_action_and_the_old_key_no_longer_does() {
		use pz_input::PhysicalKey;
		use pz_options::StockKeyBindings;

		use crate::types::client_action::ClientAction;
		let resources = bound_resources(&KeyBindings::stock());
		let file = StockKeyBindings::from_file_text(None, Some("VERSION=2\nForward=key:200\n"));
		let rebound =
			KeyBindings::from_sources(&file, &Default::default()).expect("a binding table");
		follow_key_bindings(&resources, rebound);
		let map = resources.read::<ResourceInputMap>().expect("held");
		assert_eq!(
			map.single_action_map.get(&PhysicalKey::KeyArrowUp),
			Some(&ClientAction::PanUp.into_action())
		);
		assert!(
			!map.single_action_map.contains_key(&PhysicalKey::KeyW),
			"the old key is free"
		);
		assert_eq!(
			map.single_action_map.get(&PhysicalKey::KeyS),
			Some(&ClientAction::PanDown.into_action()),
			"an action the table did not change keeps its key"
		);
	}
}
