//! The client's key actions: the stock's keys come from the stock's bindings file, ours from the settings.
//!
//! The actions the stock binds (movement, run, sprint, crouch, aim, zoom, the pan key) take their keys from `Lua/keysB42.ini`, or from the
//! stock's defaults when the file is missing or does not name them ([`crate::logic::stock_keys`]); `key.NAME=KEY` on the command line
//! rebinds one of them for a run. The actions below are the ones the stock has no binding for: the `[keys]` table of the settings file
//! and `key.ACTION=KEY[,KEY]` rebind them (`docs/design/engine-settings.md`).

use pz_input::{PhysicalKey, key_names_text, key_row_from_name};
use pz_options::StockKeyBindings;
use pz_settings::{KeyDecl, KeyNames};

use crate::logic::stock_keys::{STOCK_KEY_DECLS, stock_client_action, stock_keys_of};
use crate::types::client_action::ClientAction;
use crate::types::key_bindings::KeyBindings;
use crate::types::modified_key::ModifiedKey;

/// Every action of ours whose keys the player may change, with the keys it has unless the settings say otherwise. The stock binds none of
/// these: the arrow keys also walk and pan (the stock's own keys for that are the Forward, Backward, Left and Right bindings), the free
/// viewer camera resets, and the window closes.
pub const CLIENT_KEYS: &[KeyDecl] = &[
	KeyDecl {
		action: "arrow-up",
		default_keys: &["Up"],
		description: "Also walks the player toward the top of the screen, or pans the view up when nobody is played (an extra of ours: the stock binds Forward only).",
	},
	KeyDecl {
		action: "arrow-down",
		default_keys: &["Down"],
		description: "Also walks the player toward the bottom of the screen, or pans the view down when nobody is played (an extra of ours).",
	},
	KeyDecl {
		action: "arrow-left",
		default_keys: &["Left"],
		description: "Also walks the player toward the left of the screen, or pans the view left when nobody is played (an extra of ours).",
	},
	KeyDecl {
		action: "arrow-right",
		default_keys: &["Right"],
		description: "Also walks the player toward the right of the screen, or pans the view right when nobody is played (an extra of ours).",
	},
	KeyDecl {
		action: "reset-view",
		default_keys: &["R", "Home"],
		description: "Put the free viewer camera back to its starting view.",
	},
	KeyDecl {
		action: "quit",
		default_keys: &["Escape"],
		description: "Close the window.",
	},
];

/// The action an action name of [`CLIENT_KEYS`] stands for.
fn action_named(name: &str) -> Option<ClientAction> {
	Some(match name {
		"arrow-up" => ClientAction::PanUp,
		"arrow-down" => ClientAction::PanDown,
		"arrow-left" => ClientAction::PanLeft,
		"arrow-right" => ClientAction::PanRight,
		"reset-view" => ClientAction::ResetView,
		"quit" => ClientAction::Quit,
		_ => return None,
	})
}

/// The key a name stands for, with an error that lists the names that exist, or says why a key of the stock's has no input here.
fn key_named(
	action: &str,
	name: &str,
) -> Result<PhysicalKey, String> {
	let Some(row) = key_row_from_name(name) else {
		return Err(format!(
			"key.{action}: `{name}` is no key; keys are named like the stock's table (`LCONTROL`) or by the usual names (case, spaces and hyphens do not matter): {}",
			key_names_text()
		));
	};
	row.key.ok_or_else(|| {
		format!(
			"key.{action}: `{name}` is a key of the stock's that this client has no input for: {}",
			row.unsupported.unwrap_or("no reason given")
		)
	})
}

impl KeyBindings {
	/// The keys of the stock with no bindings file: the stock's defaults for its actions and our defaults for ours.
	pub fn stock() -> KeyBindings {
		KeyBindings::with_rebound(&KeyNames::new()).expect("the default key names are keys")
	}

	/// The keys with the settings' changes on top of the stock's defaults (no bindings file).
	pub fn with_rebound(rebound: &KeyNames) -> Result<KeyBindings, String> {
		KeyBindings::from_sources(&StockKeyBindings::defaults(), rebound)
	}

	/// The keys from both owners. The stock's actions take the keys of the stock's bindings file (its defaults for an action the file
	/// does not name), and an action the settings name takes exactly the keys they give instead (none unbinds it). Our actions take the
	/// keys the settings give, else their defaults. A name that is no key, or a key given to two actions, is an error.
	pub fn from_sources(
		stock: &StockKeyBindings,
		rebound: &KeyNames,
	) -> Result<KeyBindings, String> {
		let mut pairs = Vec::new();
		let mut modified = Vec::new();
		let mut notes = Vec::new();
		for usage in STOCK_KEY_DECLS {
			let action =
				stock_client_action(usage.action).expect("every stock key action drives one");
			match rebound.get(usage.action) {
				Some(names) => {
					for name in names {
						pairs.push((key_named(usage.action, name)?, action));
					}
				}
				None => {
					let resolved = stock_keys_of(usage, stock);
					pairs.extend(resolved.keys.into_iter().map(|key| (key, action)));
					modified.extend(resolved.modified.into_iter().map(|key| (key, action)));
					notes.extend(resolved.notes);
				}
			}
		}
		for decl in CLIENT_KEYS {
			let action = action_named(decl.action).expect("every declared action has a name");
			let names: Vec<&str> = match rebound.get(decl.action) {
				Some(own) => own.iter().map(String::as_str).collect(),
				None => decl.default_keys.to_vec(),
			};
			for name in names {
				pairs.push((key_named(decl.action, name)?, action));
			}
		}
		refuse_shared_keys(&pairs)?;
		refuse_shared_modified_keys(&modified)?;
		Ok(KeyBindings {
			pairs,
			modified,
			notes,
		})
	}
}

fn refuse_shared_keys(pairs: &[(PhysicalKey, ClientAction)]) -> Result<(), String> {
	for (at, (key, action)) in pairs.iter().enumerate() {
		let shared =
			pairs[..at].iter().find(|(other, other_action)| other == key && other_action != action);
		if let Some((_, other_action)) = shared {
			return Err(format!(
				"the key {key:?} drives both {other_action:?} and {action:?}; give one of them another key"
			));
		}
	}
	Ok(())
}

/// A key with the same modifiers cannot drive two actions; the same key with other modifiers (or none) can, and the one whose modifiers
/// are held wins.
fn refuse_shared_modified_keys(modified: &[(ModifiedKey, ClientAction)]) -> Result<(), String> {
	for (at, (key, action)) in modified.iter().enumerate() {
		let shared = modified[..at]
			.iter()
			.find(|(other, other_action)| other == key && other_action != action);
		if let Some((_, other_action)) = shared {
			return Err(format!(
				"the key {:?} with {:?} held drives both {other_action:?} and {action:?}; give one of them another key",
				key.key, key.modifiers
			));
		}
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use pz_input::ModifierSet;

	use super::*;

	#[test]
	fn the_stock_keys_are_the_ones_the_client_always_had() {
		let stock = KeyBindings::stock();
		let stock = stock.pairs;
		assert!(stock.contains(&(PhysicalKey::KeyShiftLeft, ClientAction::Run)));
		assert!(stock.contains(&(PhysicalKey::KeyAltLeft, ClientAction::Sprint)));
		assert!(stock.contains(&(PhysicalKey::KeyC, ClientAction::Sneak)));
		assert!(stock.contains(&(PhysicalKey::KeyControlLeft, ClientAction::Aim)));
		assert!(stock.contains(&(PhysicalKey::KeyArrowUp, ClientAction::PanUp)));
		assert!(stock.contains(&(PhysicalKey::KeyW, ClientAction::PanUp)));
		assert!(stock.contains(&(PhysicalKey::KeyEscape, ClientAction::Quit)));
		assert!(stock.contains(&(PhysicalKey::KeyE, ClientAction::Interact)));
		assert!(stock.contains(&(PhysicalKey::KeySpace, ClientAction::Shove)));
		assert_eq!(
			stock.len(),
			20,
			"the 17 bindings of the first client, the right mouse button's aim, the interact key and the shove key"
		);
	}

	#[test]
	fn no_two_actions_share_a_default_key() {
		let stock = KeyBindings::stock().pairs;
		for (at, (key, action)) in stock.iter().enumerate() {
			let clash = stock[..at]
				.iter()
				.find(|(other, other_action)| other == key && other_action != action);
			assert!(clash.is_none(), "the default key {key:?} drives both {clash:?} and {action:?}");
		}
	}

	#[test]
	fn a_stock_file_that_gives_the_shove_key_to_another_action_is_refused() {
		let file = StockKeyBindings::from_file_text(
			None,
			Some("VERSION=2\n[Player Control]\nRun=key:57\n"),
		);
		let error =
			KeyBindings::from_sources(&file, &KeyNames::new()).expect_err("space drives two actions");
		assert!(error.contains("KeySpace") && error.contains("Run") && error.contains("Shove"), "{error}");
	}

	#[test]
	fn the_stock_file_is_the_source_of_the_actions_it_names() {
		let file = StockKeyBindings::from_file_text(
			None,
			Some(
				"VERSION=2\n[Player Control]\nForward=key:200\nRun=key:44\n[Combat]\nCrouch=key:45\n",
			),
		);
		let keys = KeyBindings::from_sources(&file, &KeyNames::new()).expect("bindings").pairs;
		assert!(keys.contains(&(PhysicalKey::KeyArrowUp, ClientAction::PanUp)));
		assert!(!keys.contains(&(PhysicalKey::KeyW, ClientAction::PanUp)));
		assert!(keys.contains(&(PhysicalKey::KeyZ, ClientAction::Run)));
		assert!(keys.contains(&(PhysicalKey::KeyX, ClientAction::Sneak)));
		assert!(
			keys.contains(&(PhysicalKey::KeyS, ClientAction::PanDown)),
			"an action the file does not name keeps the stock default"
		);
	}

	#[test]
	fn the_command_line_beats_the_stock_file_for_one_run() {
		let file = StockKeyBindings::from_file_text(None, Some("VERSION=2\nCrouch=key:45\n"));
		let mut rebound = KeyNames::new();
		rebound.insert("crouch".to_owned(), vec!["Z".to_owned()]);
		let keys = KeyBindings::from_sources(&file, &rebound).expect("bindings").pairs;
		assert!(keys.contains(&(PhysicalKey::KeyZ, ClientAction::Sneak)));
		assert!(!keys.contains(&(PhysicalKey::KeyX, ClientAction::Sneak)));
	}

	#[test]
	fn a_stock_binding_with_a_modifier_becomes_a_modified_key_with_no_note() {
		let file =
			StockKeyBindings::from_file_text(None, Some("VERSION=2\nZoom in=key:13;shift:true\n"));
		let bindings = KeyBindings::from_sources(&file, &KeyNames::new()).expect("bindings");
		let shift = ModifierSet {
			shift: true,
			control: false,
			alt: false,
		};
		assert_eq!(
			bindings.modified,
			[(
				ModifiedKey {
					modifiers: shift,
					key: PhysicalKey::KeyEqual
				},
				ClientAction::ZoomIn
			)]
		);
		assert!(
			bindings.pairs.iter().all(|(_, action)| *action != ClientAction::ZoomIn),
			"the plain key is gone: the default key no longer stands in its place"
		);
		assert!(bindings.notes.is_empty());
		assert!(KeyBindings::stock().modified.is_empty());
		assert!(KeyBindings::stock().notes.is_empty());
	}

	#[test]
	fn a_key_that_has_no_input_here_is_noted() {
		let file = StockKeyBindings::from_file_text(None, Some("VERSION=2\nZoom in=key:148\n"));
		let bindings = KeyBindings::from_sources(&file, &KeyNames::new()).expect("bindings");
		assert_eq!(bindings.notes.len(), 1);
		assert!(bindings.notes[0].contains("Zoom in"));
	}

	#[test]
	fn the_same_modified_key_on_two_actions_is_an_error_but_other_modifiers_are_not() {
		let both = StockKeyBindings::from_file_text(
			None,
			Some("VERSION=2\nZoom in=key:13;shift:true\nZoom out=key:13;shift:true\n"),
		);
		let text = KeyBindings::from_sources(&both, &KeyNames::new()).unwrap_err();
		assert!(text.contains("both"), "{text}");
		let apart = StockKeyBindings::from_file_text(
			None,
			Some("VERSION=2\nZoom in=key:13;shift:true\nZoom out=key:13;ctrl:true\n"),
		);
		assert!(KeyBindings::from_sources(&apart, &KeyNames::new()).is_ok());
	}

	#[test]
	fn a_rebound_action_of_ours_takes_exactly_the_keys_given_and_the_others_keep_theirs() {
		let mut rebound = KeyNames::new();
		rebound.insert("reset-view".to_owned(), vec!["X".to_owned(), "left ctrl".to_owned()]);
		rebound.insert("crouch".to_owned(), vec!["Right Ctrl".to_owned()]);
		let err = KeyBindings::with_rebound(&rebound);
		assert!(err.is_err(), "left ctrl is the aim key");
		rebound.insert("reset-view".to_owned(), vec!["X".to_owned()]);
		let keys = KeyBindings::with_rebound(&rebound).expect("bindings").pairs;
		assert!(keys.contains(&(PhysicalKey::KeyX, ClientAction::ResetView)));
		assert!(!keys.contains(&(PhysicalKey::KeyR, ClientAction::ResetView)));
		assert!(keys.contains(&(PhysicalKey::KeyControlRight, ClientAction::Sneak)));
		assert!(keys.contains(&(PhysicalKey::KeyShiftLeft, ClientAction::Run)));
	}

	#[test]
	fn a_name_that_is_no_key_and_a_shared_key_are_errors_that_say_what_to_do() {
		let mut rebound = KeyNames::new();
		rebound.insert("run".to_owned(), vec!["Hyper".to_owned()]);
		let text = KeyBindings::with_rebound(&rebound).unwrap_err();
		assert!(text.contains("`Hyper`") && text.contains("Left Shift"), "{text}");
		let mut shared = KeyNames::new();
		shared.insert("run".to_owned(), vec!["C".to_owned()]);
		assert!(KeyBindings::with_rebound(&shared).unwrap_err().contains("both"));
	}

	#[test]
	fn the_stocks_own_key_names_work_and_a_key_without_input_says_why() {
		let mut rebound = KeyNames::new();
		rebound.insert("reset-view".to_owned(), vec!["NUMPAD7".to_owned(), "LWIN".to_owned()]);
		let keys = KeyBindings::with_rebound(&rebound).expect("bindings").pairs;
		assert!(keys.contains(&(PhysicalKey::KeyNumpad7, ClientAction::ResetView)));
		assert!(keys.contains(&(PhysicalKey::KeyMetaLeft, ClientAction::ResetView)));
		rebound.insert("reset-view".to_owned(), vec!["KANJI".to_owned()]);
		let text = KeyBindings::with_rebound(&rebound).unwrap_err();
		assert!(text.contains("`KANJI`") && text.contains("PC-98"), "{text}");
	}

	#[test]
	fn an_empty_list_unbinds_the_action() {
		let mut rebound = KeyNames::new();
		rebound.insert("sprint".to_owned(), Vec::new());
		let keys = KeyBindings::with_rebound(&rebound).expect("bindings").pairs;
		assert!(keys.iter().all(|(_, action)| *action != ClientAction::Sprint));
	}
}
