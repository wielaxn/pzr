//! The client's key actions that the stock binds in its own file, and the keys the stock gives them.
//!
//! The default codes are those of a fresh profile's `keysB42.ini` (oracle run, `spec/ui/options.md` O14; the codes are the key code table
//! of `spec/ui/input.md`, which `pz_input::stock_key_code` turns into keys). The stock binds no pan key (code 0) and no key with a
//! modifier to any of these.

use pz_input::{ModifierSet, PhysicalKey, StockKeyCode, key_row_of_stock_code, stock_key_code};
use pz_options::{StockKeyBinding, StockKeyBindings};
use pz_settings::StockKeyDecl;

use crate::types::client_action::ClientAction;
use crate::types::modified_key::ModifiedKey;

/// The right mouse button as the stock's alternate aim code.
const RIGHT_MOUSE_CODE: u32 = 10_001;

/// Every action whose keys the stock decides.
pub const STOCK_KEY_DECLS: &[StockKeyDecl] = &[
	StockKeyDecl {
		action: "forward",
		binding: "Forward",
		default_codes: (17, 0),
		description: "Walk the player toward the top of the screen; pan the view up when nobody is played (the stock binding Forward).",
	},
	StockKeyDecl {
		action: "backward",
		binding: "Backward",
		default_codes: (31, 0),
		description: "Walk the player toward the bottom of the screen; pan the view down when nobody is played (the stock binding Backward).",
	},
	StockKeyDecl {
		action: "left",
		binding: "Left",
		default_codes: (30, 0),
		description: "Walk the player toward the left of the screen; pan the view left when nobody is played (the stock binding Left).",
	},
	StockKeyDecl {
		action: "right",
		binding: "Right",
		default_codes: (32, 0),
		description: "Walk the player toward the right of the screen; pan the view right when nobody is played (the stock binding Right).",
	},
	StockKeyDecl {
		action: "zoom-in",
		binding: "Zoom in",
		default_codes: (13, 0),
		description: "Step the zoom in (the stock binding Zoom in).",
	},
	StockKeyDecl {
		action: "zoom-out",
		binding: "Zoom out",
		default_codes: (12, 0),
		description: "Step the zoom out (the stock binding Zoom out).",
	},
	StockKeyDecl {
		action: "aim",
		binding: "Aim",
		default_codes: (29, RIGHT_MOUSE_CODE),
		description: "The aim input: pans the view toward the mouse near the window's edge (the stock binding Aim, left control or the right mouse button).",
	},
	StockKeyDecl {
		action: "pan-camera",
		binding: "PanCamera",
		default_codes: (0, 0),
		description: "The pan key of the stock camera; unbound by default, as in the original (the stock binding PanCamera).",
	},
	StockKeyDecl {
		action: "run",
		binding: "Run",
		default_codes: (42, 0),
		description: "Run while it is held, or switch the run on with a press when the stock option toggleToRun is on (the stock binding Run).",
	},
	StockKeyDecl {
		action: "sprint",
		binding: "Sprint",
		default_codes: (56, 0),
		description: "Sprint: a press switches it on until the player stops, or hold it, as the stock option toggleToSprint says (the stock binding Sprint).",
	},
	StockKeyDecl {
		action: "crouch",
		binding: "Crouch",
		default_codes: (46, 0),
		description: "Sneak: a press flips sneaking, or hold it when the engine setting toggle-to-sneak is off (the stock binding Crouch).",
	},
	StockKeyDecl {
		action: "interact",
		binding: "Interact",
		default_codes: (18, 0),
		description: "Interact with what is next to the player: a tap or a hold of half a second opens a door, climbs a window and the like (the stock binding Interact).",
	},
	StockKeyDecl {
		action: "melee",
		binding: "Melee",
		default_codes: (57, 0),
		description: "Shove with the bare hands, or stomp a zombie lying at the player's feet (the stock binding Melee, space).",
	},
];

/// The client action a stock key action drives.
pub fn stock_client_action(name: &str) -> Option<ClientAction> {
	Some(match name {
		"forward" => ClientAction::PanUp,
		"backward" => ClientAction::PanDown,
		"left" => ClientAction::PanLeft,
		"right" => ClientAction::PanRight,
		"zoom-in" => ClientAction::ZoomIn,
		"zoom-out" => ClientAction::ZoomOut,
		"aim" => ClientAction::Aim,
		"pan-camera" => ClientAction::PanCamera,
		"run" => ClientAction::Run,
		"sprint" => ClientAction::Sprint,
		"crouch" => ClientAction::Sneak,
		"interact" => ClientAction::Interact,
		"melee" => ClientAction::Shove,
		_ => return None,
	})
}

/// The keys one stock action has, and the reasons some of its codes were not used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockKeysResolved {
	/// The keys that count on their own.
	pub keys: Vec<PhysicalKey>,
	/// The keys that count only while modifier keys are held (the binding's shift, control or alt).
	pub modified: Vec<ModifiedKey>,
	pub notes: Vec<String>,
}

/// The keys the stock gives an action: the codes of its line in the bindings file, or the stock's defaults when the file does not name the
/// action. The binding's shift, control and alt flags make its keys need those modifiers held, except for a mouse button (it counts
/// whatever is held) and for a modifier key as the key itself (it is its own modifier). A code this engine has no input for is left out,
/// with a note.
pub fn stock_keys_of(
	usage: &StockKeyDecl,
	file: &StockKeyBindings,
) -> StockKeysResolved {
	let (codes, modifiers) = match file.get(usage.binding) {
		Some(binding) => ((binding.key, binding.alt_key), modifiers_of(binding)),
		None => (usage.default_codes, ModifierSet::default()),
	};
	let mut resolved = StockKeysResolved {
		keys: Vec::new(),
		modified: Vec::new(),
		notes: Vec::new(),
	};
	for code in [codes.0, codes.1] {
		match stock_key_code(code) {
			StockKeyCode::Key(key) => resolved.add_key(key, modifiers),
			StockKeyCode::Unbound => {}
			// pzr:dev D112 a stock key SDL has no scancode for is left out of the binding, with a note
			StockKeyCode::Unsupported(number) => resolved.notes.push(format!(
				"the stock binding `{}` uses key code {number}, which this client has no input for ({}); it is left out",
				usage.binding,
				unsupported_reason(number)
			)),
		}
	}
	resolved
}

fn modifiers_of(binding: &StockKeyBinding) -> ModifierSet {
	ModifierSet {
		shift: binding.shift,
		control: binding.ctrl,
		alt: binding.alt,
	}
}

impl StockKeysResolved {
	/// Adds a key of the binding, once, as a plain key or as a key that needs modifiers.
	fn add_key(
		&mut self,
		key: PhysicalKey,
		modifiers: ModifierSet,
	) {
		let needed = if is_mouse_button(key) {
			ModifierSet::default()
		} else {
			modifiers.without_the_modifier_of(key)
		};
		if needed.is_empty() {
			if !self.keys.contains(&key) {
				self.keys.push(key);
			}
			return;
		}
		let modified = ModifiedKey {
			modifiers: needed,
			key,
		};
		if !self.modified.contains(&modified) {
			self.modified.push(modified);
		}
	}
}

fn is_mouse_button(key: PhysicalKey) -> bool {
	matches!(
		key,
		PhysicalKey::MouseButtonLeft
			| PhysicalKey::MouseButtonMiddle
			| PhysicalKey::MouseButtonRight
			| PhysicalKey::MouseButtonBack
			| PhysicalKey::MouseButtonForward
	)
}

/// Why a code of the stock's has no key here: the table's reason, or that the number is no code of the stock's.
fn unsupported_reason(code: u32) -> &'static str {
	key_row_of_stock_code(code)
		.and_then(|row| row.unsupported)
		.unwrap_or("the number is no key code of the stock's table")
}

#[cfg(test)]
mod tests {
	use pz_options::STOCK_BINDING_NAMES;

	use super::*;

	fn file(text: &str) -> StockKeyBindings {
		StockKeyBindings::from_file_text(None, Some(text))
	}

	fn usage_of(binding: &str) -> &'static StockKeyDecl {
		STOCK_KEY_DECLS.iter().find(|usage| usage.binding == binding).expect("a used binding")
	}

	#[test]
	fn every_used_binding_is_a_stock_binding_and_drives_a_client_action() {
		for usage in STOCK_KEY_DECLS {
			assert!(STOCK_BINDING_NAMES.contains(&usage.binding), "{}", usage.binding);
			assert!(stock_client_action(usage.action).is_some(), "{}", usage.action);
		}
	}

	#[test]
	fn the_defaults_are_a_fresh_profiles_keys() {
		let none = StockKeyBindings::defaults();
		let forward = stock_keys_of(usage_of("Forward"), &none);
		assert_eq!(forward.keys, [PhysicalKey::KeyW]);
		let aim = stock_keys_of(usage_of("Aim"), &none);
		assert_eq!(aim.keys, [PhysicalKey::KeyControlLeft, PhysicalKey::MouseButtonRight]);
		assert!(stock_keys_of(usage_of("PanCamera"), &none).keys.is_empty());
		assert!(aim.notes.is_empty());
	}

	#[test]
	fn the_file_decides_the_keys_of_the_actions_it_names() {
		let bindings = file(
			"VERSION=2\n[Player Control]\nForward=key:200\nRun=key:0\nSprint=key:57;altCode:46\n",
		);
		assert_eq!(stock_keys_of(usage_of("Forward"), &bindings).keys, [PhysicalKey::KeyArrowUp]);
		assert!(stock_keys_of(usage_of("Run"), &bindings).keys.is_empty());
		assert_eq!(
			stock_keys_of(usage_of("Sprint"), &bindings).keys,
			[PhysicalKey::KeySpace, PhysicalKey::KeyC]
		);
		assert_eq!(
			stock_keys_of(usage_of("Backward"), &bindings).keys,
			[PhysicalKey::KeyS],
			"an action the file does not name keeps the stock's default"
		);
	}

	#[test]
	fn a_binding_with_modifiers_is_a_modified_key_for_both_its_codes() {
		let bindings = file("VERSION=2\nZoom in=key:13;altCode:78;ctrl:true;shift:true\n");
		let zoom_in = stock_keys_of(usage_of("Zoom in"), &bindings);
		let both = ModifierSet {
			shift: true,
			control: true,
			alt: false,
		};
		assert!(zoom_in.keys.is_empty(), "the plain keys do not count any more");
		assert_eq!(
			zoom_in.modified,
			[
				ModifiedKey {
					modifiers: both,
					key: PhysicalKey::KeyEqual
				},
				ModifiedKey {
					modifiers: both,
					key: PhysicalKey::KeyNumpadAdd
				},
			]
		);
		assert!(zoom_in.notes.is_empty());
	}

	#[test]
	fn a_mouse_button_and_a_modifier_key_as_the_key_ignore_the_modifiers() {
		let bindings = file("VERSION=2\nAim=key:29;altCode:10001;ctrl:true;alt:true\n");
		let aim = stock_keys_of(usage_of("Aim"), &bindings);
		assert_eq!(
			aim.keys,
			[PhysicalKey::MouseButtonRight],
			"a mouse button counts whatever is held"
		);
		assert_eq!(
			aim.modified,
			[ModifiedKey {
				modifiers: ModifierSet {
					shift: false,
					control: false,
					alt: true
				},
				key: PhysicalKey::KeyControlLeft
			}],
			"left control is its own control modifier, so only alt is still needed"
		);
	}

	#[test]
	fn a_binding_without_flags_stays_plain_and_the_default_keys_need_no_modifier() {
		let none = StockKeyBindings::defaults();
		assert!(
			STOCK_KEY_DECLS.iter().all(|usage| stock_keys_of(usage, &none).modified.is_empty())
		);
		let bindings = file("VERSION=2\nForward=key:200;altCode:200\n");
		assert_eq!(stock_keys_of(usage_of("Forward"), &bindings).keys, [PhysicalKey::KeyArrowUp]);
	}

	#[test]
	fn an_unsupported_code_is_noted_not_silently_dropped() {
		let bindings = file("VERSION=2\nZoom out=key:148;altCode:12\n");
		let zoom_out = stock_keys_of(usage_of("Zoom out"), &bindings);
		assert_eq!(zoom_out.keys, [PhysicalKey::KeyMinus]);
		assert!(zoom_out.notes[0].contains("148") && zoom_out.notes[0].contains("PC-98"));
	}
}
