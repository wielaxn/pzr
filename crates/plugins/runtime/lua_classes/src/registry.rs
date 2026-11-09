//! The hand-written classes in the order they are registered (the order of the first sim API: characters, inventory, items, fluids, the
//! clock, the option objects, the combat configuration, the stand-ins of a scene, the enum-like classes, the sound classes).
//!
//! Each entry names the module of one class file under `classes/`: its `LONG_NAME` and its `build` function. A new class file is
//! listed here once; `tests/class_files.rs` checks that the list and the folder agree, one class per file.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef};

use crate::support::host::Host;

/// One hand-written class: the name it is registered under (long name) and how to make its description.
#[derive(Clone, Copy)]
pub struct ClassFile {
	pub long_name: &'static str,
	pub build: fn(&Rc<Host>) -> ClassDef,
}

/// One holder of global functions (`getSoundManager`, `ZombRand`, ...): the file stem and how to make its functions.
#[derive(Clone, Copy)]
pub struct GlobalsFile {
	pub name: &'static str,
	pub functions: fn(&Rc<Host>) -> Vec<MethodDef>,
}

macro_rules! class_file {
	($($segment:ident)::+) => {
		ClassFile {
			long_name: $($segment)::+::LONG_NAME,
			build: $($segment)::+::build,
		}
	};
}

/// Every hand-written class, in registration order.
pub const CLASS_FILES: &[ClassFile] = &[
	class_file!(crate::classes::zombie::characters::iso_game_character),
	class_file!(crate::classes::zombie::characters::iso_player),
	class_file!(crate::classes::zombie::characters::iso_zombie),
	class_file!(crate::classes::zombie::characters::stats),
	class_file!(crate::classes::zombie::characters::moodles::moodles),
	class_file!(crate::classes::zombie::characters::iso_game_character_xp),
	class_file!(crate::classes::zombie::characters::traits::character_traits),
	class_file!(crate::classes::zombie::characters::survivor_desc),
	class_file!(crate::classes::zombie::characters::body_damage::body_damage),
	class_file!(crate::classes::zombie::characters::body_damage::body_part),
	class_file!(crate::classes::zombie::inventory::item_container),
	class_file!(crate::classes::java::util::array_list),
	class_file!(crate::classes::zombie::inventory::inventory_item),
	class_file!(crate::classes::zombie::inventory::types::inventory_container),
	class_file!(crate::classes::zombie::inventory::types::food),
	class_file!(crate::classes::zombie::inventory::types::drainable_combo_item),
	class_file!(crate::classes::zombie::inventory::types::hand_weapon),
	class_file!(crate::classes::zombie::inventory::types::clothing),
	class_file!(crate::classes::zombie::entity::components::fluids::fluid),
	class_file!(crate::classes::zombie::entity::components::fluids::fluid_container),
	class_file!(crate::classes::zombie::core::color),
	class_file!(crate::classes::zombie::game_time),
	class_file!(crate::classes::zombie::util::pz_calendar),
	class_file!(crate::classes::zombie::sandbox_options),
	class_file!(crate::classes::zombie::network::server_options),
	class_file!(crate::classes::zombie::sandbox_options_boolean_sandbox_option),
	class_file!(crate::classes::zombie::network::server_options_boolean_server_option),
	class_file!(crate::classes::zombie::sandbox_options_enum_sandbox_option),
	class_file!(crate::classes::zombie::sandbox_options_integer_sandbox_option),
	class_file!(crate::classes::zombie::network::server_options_integer_server_option),
	class_file!(crate::classes::zombie::sandbox_options_double_sandbox_option),
	class_file!(crate::classes::zombie::network::server_options_double_server_option),
	class_file!(crate::classes::zombie::sandbox_options_string_sandbox_option),
	class_file!(crate::classes::zombie::network::server_options_string_server_option),
	class_file!(crate::classes::zombie::combat::combat_config),
	class_file!(crate::classes::zombie::iso::iso_cell),
	class_file!(crate::classes::zombie::iso::iso_grid_square),
	class_file!(crate::classes::zombie::iso::iso_world),
	class_file!(crate::classes::zombie::characters::survivor_factory),
	class_file!(crate::classes::zombie::scripting::objects::item_body_location),
	class_file!(crate::classes::zombie::characters::professions::character_profession_definition),
	class_file!(crate::classes::zombie::scripting::objects::character_profession),
	class_file!(crate::classes::zombie::enums::character_stat),
	class_file!(crate::classes::zombie::enums::moodle_type),
	class_file!(crate::classes::zombie::enums::perk),
	class_file!(crate::classes::zombie::enums::character_trait),
	class_file!(crate::classes::zombie::enums::combat_config_key),
	class_file!(crate::classes::zombie::enums::body_part_type),
	class_file!(crate::classes::zombie::characters::skills::perk_factory_perks),
	class_file!(crate::classes::zombie::sound_manager),
	class_file!(crate::classes::fmod::fmod::fmod_sound_emitter),
	class_file!(crate::classes::zombie::characters::character_sound_emitter),
	class_file!(crate::classes::fmod::fmod::fmod_sound_bank),
	class_file!(crate::classes::zombie::audio::dummy_sound_bank),
	class_file!(crate::classes::zombie::game_sounds),
	class_file!(crate::classes::zombie::audio::game_sound),
	class_file!(crate::classes::zombie::ambient_stream_manager),
	class_file!(crate::classes::fmod::fmod::fmod_audio),
];

/// Every holder of global functions, in registration order.
pub const GLOBALS_FILES: &[GlobalsFile] = &[
	GlobalsFile {
		name: "Globals",
		functions: crate::classes::globals::globals::functions,
	},
	GlobalsFile {
		name: "SoundGlobals",
		functions: crate::classes::globals::sound_globals::functions,
	},
];

/// The descriptions of every hand-written class over `host`.
pub fn all_classes(host: &Rc<Host>) -> Vec<ClassDef> {
	CLASS_FILES.iter().map(|file| (file.build)(host)).collect()
}

/// The global functions of every holder over `host`.
pub fn all_functions(host: &Rc<Host>) -> Vec<MethodDef> {
	GLOBALS_FILES.iter().flat_map(|file| (file.functions)(host)).collect()
}
