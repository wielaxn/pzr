//! The hand-written classes in the order they are registered (the order of the first sim API: characters, inventory, items, fluids, the
//! clock, the option objects, the combat configuration, the stand-ins of a scene, the enum-like classes, the sound classes).
//!
//! Each entry names the module of one class file under the base folder ([`crate::versions::BASE_FOLDER`]): its `LONG_NAME` and its `build` function. A new class file is
//! listed here once; `tests/class_files.rs` checks that the list and the folder agree, one class per file.

use std::rc::Rc;

use pz_lua::{ClassDef, MethodDef};

use crate::profile::{ApiSet, Profile, class_edit::edit_set};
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
	class_file!(crate::classes::zombie::iso::iso_object),
	class_file!(crate::classes::zombie::characters::iso_game_character),
	class_file!(crate::classes::zombie::characters::iso_player),
	class_file!(crate::classes::zombie::characters::iso_zombie),
	class_file!(crate::classes::zombie::characters::character_timed_actions::lua_timed_action_new),
	class_file!(crate::classes::zombie::characters::stats),
	class_file!(crate::classes::zombie::pathfind::path_find_behavior2),
	class_file!(crate::classes::zombie::characters::moodles::moodles),
	class_file!(crate::classes::zombie::characters::iso_game_character_xp),
	class_file!(crate::classes::zombie::characters::traits::character_traits),
	class_file!(crate::classes::zombie::characters::traits::character_trait_definition),
	class_file!(crate::classes::zombie::characters::survivor_desc),
	class_file!(crate::classes::zombie::characters::body_damage::body_damage),
	class_file!(crate::classes::zombie::characters::body_damage::body_part),
	class_file!(crate::classes::zombie::characters::body_damage::fitness),
	class_file!(crate::classes::zombie::characters::body_damage::nutrition),
	class_file!(crate::classes::zombie::characters::body_damage::thermoregulator),
	class_file!(crate::classes::zombie::characters::body_damage::thermal_node),
	class_file!(crate::classes::zombie::inventory::item_container),
	class_file!(crate::classes::java::util::array_list),
	class_file!(crate::classes::java::util::hash_map),
	class_file!(crate::classes::java::lang::integer),
	class_file!(crate::classes::java::lang::reflect::field),
	class_file!(crate::classes::java::lang::reflect::method),
	class_file!(crate::classes::java::text::simple_date_format),
	class_file!(crate::classes::zombie::inventory::inventory_item),
	class_file!(crate::classes::zombie::inventory::types::inventory_container),
	class_file!(crate::classes::zombie::inventory::types::food),
	class_file!(crate::classes::zombie::inventory::types::drainable_combo_item),
	class_file!(crate::classes::zombie::inventory::types::hand_weapon),
	class_file!(crate::classes::zombie::inventory::types::clothing),
	class_file!(crate::classes::zombie::inventory::types::combo_item),
	class_file!(crate::classes::zombie::inventory::types::moveable),
	class_file!(crate::classes::zombie::inventory::types::radio),
	class_file!(crate::classes::zombie::inventory::types::literature),
	class_file!(crate::classes::zombie::inventory::types::key),
	class_file!(crate::classes::zombie::inventory::types::map_item),
	class_file!(crate::classes::zombie::inventory::types::weapon_part),
	class_file!(crate::classes::zombie::inventory::types::alarm_clock),
	class_file!(crate::classes::zombie::inventory::types::alarm_clock_clothing),
	class_file!(crate::classes::zombie::inventory::types::animal_inventory_item),
	class_file!(crate::classes::zombie::entity::components::fluids::fluid),
	class_file!(crate::classes::zombie::entity::components::fluids::fluid_container),
	class_file!(crate::classes::zombie::core::color),
	class_file!(crate::classes::zombie::core::colors),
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
	class_file!(crate::classes::zombie::network::server_options_text_server_option),
	class_file!(crate::classes::zombie::combat::combat_config),
	class_file!(crate::classes::zombie::iso::areas::designation_zone_animal),
	class_file!(crate::classes::zombie::iso::iso_camera),
	class_file!(crate::classes::zombie::iso::iso_cell),
	class_file!(crate::classes::zombie::iso::iso_chunk_map),
	class_file!(crate::classes::zombie::iso::iso_grid_square),
	class_file!(crate::classes::zombie::iso::iso_object_picker),
	class_file!(crate::classes::zombie::iso::iso_puddles),
	class_file!(crate::classes::zombie::iso::search_mode),
	class_file!(crate::classes::zombie::iso::iso_puddles_puddles_float),
	class_file!(crate::classes::zombie::iso::iso_utils),
	class_file!(crate::classes::zombie::iso::iso_world),
	class_file!(crate::classes::zombie::iso::objects::iso_world_inventory_object),
	class_file!(crate::classes::zombie::iso::objects::iso_dead_body),
	class_file!(crate::classes::zombie::iso::objects::iso_door),
	class_file!(crate::classes::zombie::iso::objects::iso_window),
	class_file!(crate::classes::zombie::iso::objects::iso_tree),
	class_file!(crate::classes::zombie::characters::survivor_factory),
	class_file!(crate::classes::zombie::scripting::objects::item_body_location),
	class_file!(crate::classes::zombie::characters::worn_items::body_locations),
	class_file!(crate::classes::zombie::characters::worn_items::body_location_group),
	class_file!(crate::classes::zombie::characters::worn_items::body_location),
	class_file!(crate::classes::zombie::characters::worn_items::worn_item),
	class_file!(crate::classes::zombie::characters::worn_items::worn_items),
	class_file!(crate::classes::zombie::characters::attached_items::attached_locations),
	class_file!(crate::classes::zombie::characters::attached_items::attached_location_group),
	class_file!(crate::classes::zombie::characters::attached_items::attached_location),
	class_file!(crate::classes::zombie::characters::attached_items::attached_items),
	class_file!(crate::classes::zombie::characters::attached_items::attached_item),
	class_file!(crate::classes::zombie::characters::professions::character_profession_definition),
	class_file!(crate::classes::zombie::scripting::objects::character_profession),
	class_file!(crate::classes::zombie::enums::character_stat),
	class_file!(crate::classes::zombie::enums::moodle_type),
	class_file!(crate::classes::zombie::enums::perk),
	class_file!(crate::classes::zombie::enums::character_trait),
	class_file!(crate::classes::zombie::enums::combat_config_key),
	class_file!(crate::classes::zombie::inventory::recipe_manager),
	class_file!(crate::classes::zombie::entity::components::crafting::recipe::craft_recipe_manager),
	class_file!(crate::classes::zombie::enums::body_part_type),
	class_file!(crate::classes::zombie::character_textures::blood_body_part_type),
	class_file!(crate::classes::zombie::enums::character_action_anims),
	class_file!(crate::classes::zombie::enums::metabolics),
	class_file!(crate::classes::zombie::enums::behavior_result),
	class_file!(crate::classes::zombie::characters::skills::perk_factory),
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
	class_file!(crate::classes::zombie::ui::ui_element),
	class_file!(crate::classes::zombie::ui::ui_text_box_2),
	class_file!(crate::classes::zombie::ui::ui_3d_model),
	// pzr:dev D462 the health panel draws no body, bar or heart; the shipped Lua builds its windows around it
	class_file!(crate::classes::zombie::ui::clock),
	class_file!(crate::classes::zombie::ui::moodles_ui),
	class_file!(crate::classes::zombie::ui::new_health_panel),
	class_file!(crate::classes::zombie::ui::object_tooltip),
	class_file!(crate::classes::zombie::ui::radial_menu),
	class_file!(crate::classes::zombie::ui::radial_progress_bar),
	class_file!(crate::classes::zombie::ui::vehicle_gauge),
	class_file!(crate::classes::zombie::world_map::ui_world_map),
	class_file!(crate::classes::zombie::ui::ui_manager),
	class_file!(crate::classes::zombie::ui::speed_controls),
	class_file!(crate::classes::zombie::ui::text_draw_object),
	class_file!(crate::classes::zombie::ui::text_manager),
	class_file!(crate::classes::zombie::ui::ui_transition),
	class_file!(crate::classes::zombie::core::fonts::angel_code_font),
	class_file!(crate::classes::zombie::core::textures::texture),
	class_file!(crate::classes::zombie::core::textures::color_info),
	class_file!(crate::classes::zombie::core::textures::video_texture),
	class_file!(crate::classes::zombie::core::core),
	class_file!(crate::classes::zombie::core::credits_name),
	class_file!(crate::classes::zombie::core::credits_role),
	class_file!(crate::classes::zombie::core::credits_role_group),
	class_file!(crate::classes::zombie::core::game_mode),
	class_file!(crate::classes::zombie::core::language),
	class_file!(crate::classes::zombie::core::performance_settings),
	class_file!(crate::classes::zombie::system_disabler),
	class_file!(crate::classes::zombie::config::config_option),
	class_file!(crate::classes::zombie::config::boolean_config_option),
	class_file!(crate::classes::zombie::config::integer_config_option),
	class_file!(crate::classes::zombie::config::double_config_option),
	class_file!(crate::classes::zombie::config::string_config_option),
	class_file!(crate::classes::zombie::network::server_settings_manager),
	class_file!(crate::classes::zombie::core::math::pz_math),
	class_file!(crate::classes::zombie::core::translator),
	class_file!(crate::classes::zombie::input::keybind_id),
	class_file!(crate::classes::zombie::input::mouse),
	class_file!(crate::classes::zombie::input::game_keyboard),
	class_file!(crate::classes::org::lwjglx::input::keyboard),
	class_file!(crate::classes::zombie::input::joypad_button),
	class_file!(crate::classes::zombie::input::joypad_axis_1d),
	class_file!(crate::classes::zombie::input::joypad_axis_2d),
	class_file!(crate::classes::zombie::characters::character_joypad_button_binding),
	class_file!(crate::classes::zombie::characters::character_joypad_axis_2d_binding),
	class_file!(crate::classes::zombie::characters::character_input_binding_set),
	class_file!(crate::classes::zombie::scripting::script_manager),
	class_file!(crate::classes::zombie::scripting::logic::item_code_on_create),
	class_file!(crate::classes::zombie::scripting::logic::recipe_code_on_test),
	class_file!(crate::classes::zombie::scripting::objects::ammo_type),
	class_file!(crate::classes::zombie::scripting::objects::item),
	class_file!(crate::classes::org::joml::vector_3f),
	class_file!(crate::classes::zombie::map_groups),
	class_file!(crate::classes::zombie::core::skinnedmodel::visual::human_visual),
	class_file!(crate::classes::zombie::core::skinnedmodel::visual::item_visual),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::beard_style),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::beard_styles),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::clothing_item),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::hair_style),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::hair_styles),
	class_file!(crate::classes::zombie::core::skinnedmodel::population::voice_style),
	class_file!(crate::classes::zombie::core::immutable_color),
	class_file!(crate::classes::zombie::core::sprite_renderer),
	class_file!(crate::classes::zombie::lua::lua_manager_global_object_lua_file_writer),
	class_file!(crate::classes::zombie::debug::boolean_debug_option),
	class_file!(crate::classes::zombie::debug::debug_options),
	class_file!(crate::classes::zombie::debug::debug_type),
	class_file!(crate::classes::java::io::buffered_reader),
	class_file!(crate::classes::zombie::game_window),
	class_file!(crate::classes::zombie::characters::iso_survivor),
	class_file!(crate::classes::zombie::game_states::terms_of_service_state),
	class_file!(crate::classes::zombie::game_states::loading_queue_state),
	class_file!(crate::classes::zombie::game_states::main_screen_state),
	class_file!(crate::classes::zombie::modding::active_mods),
	class_file!(crate::classes::zombie::iso::iso_directions),
	class_file!(crate::classes::zombie::iso::iso_meta_grid),
	class_file!(crate::classes::zombie::iso::tile_overlays),
	class_file!(crate::classes::zombie::iso::container_overlays),
	class_file!(crate::classes::zombie::iso::bent_fences),
	class_file!(crate::classes::zombie::iso::broken_fences),
	class_file!(crate::classes::zombie::iso::sprite::iso_sprite_manager),
	class_file!(crate::classes::zombie::iso::sprite::iso_sprite),
	class_file!(crate::classes::zombie::core::properties::property_container),
	class_file!(crate::classes::zombie::iso::worldgen::world_gen_params),
	class_file!(crate::classes::zombie::iso::worldgen::world_gen_utils),
	class_file!(crate::classes::zombie::basements::basements),
	class_file!(crate::classes::zombie::basements::basements_v1),
	class_file!(crate::classes::zombie::lua::map_objects),
	class_file!(crate::classes::zombie::inventory::item_picker_java),
	class_file!(crate::classes::zombie::inventory::item_picker_java_key_namer),
	class_file!(crate::classes::zombie::text::templating::template_text),
	class_file!(crate::classes::zombie::scripting::objects::resource_location),
	class_file!(crate::classes::java::util::hash_set),
	class_file!(crate::classes::java::util::stack),
	class_file!(crate::classes::zombie::erosion::erosion_main),
	class_file!(crate::classes::zombie::erosion::erosion_config),
	class_file!(crate::classes::zombie::erosion::erosion_config_debug),
	class_file!(crate::classes::zombie::iso::objects::rain_manager),
	class_file!(crate::classes::zombie::iso::weather::climate_manager),
	class_file!(crate::classes::zombie::iso::weather::climate_manager_climate_float),
	class_file!(crate::classes::zombie::iso::weather::climate_manager_climate_bool),
	class_file!(crate::classes::zombie::iso::weather::climate_manager_climate_color),
	class_file!(crate::classes::zombie::iso::weather::climate_manager_day_info),
	class_file!(crate::classes::zombie::iso::weather::climate_color_info),
	class_file!(crate::classes::zombie::iso::weather::climate_moon),
	class_file!(crate::classes::zombie::iso::weather::weather_period),
	class_file!(crate::classes::zombie::iso::weather::weather_period_weather_stage),
	class_file!(crate::classes::zombie::iso::weather::weather_period_str_lerp_val),
	class_file!(crate::classes::zombie::iso::weather::climate_forecaster),
	class_file!(crate::classes::zombie::iso::weather::climate_forecaster_day_forecast),
	class_file!(crate::classes::zombie::iso::weather::climate_forecaster_forecast_value),
	class_file!(crate::classes::zombie::iso::weather::thunder_storm),
	class_file!(crate::classes::zombie::iso::weather::thunder_storm_thunder_cloud),
	class_file!(crate::classes::zombie::erosion::season::erosion_season),
];

/// Every holder of global functions, in registration order.
pub const GLOBALS_FILES: &[GlobalsFile] = &[
	GlobalsFile {
		name: "Globals",
		functions: crate::classes::globals::globals::functions,
	},
	GlobalsFile {
		name: "CharacterGlobals",
		functions: crate::classes::globals::character_globals::functions,
	},
	GlobalsFile {
		name: "ClientGlobals",
		functions: crate::classes::globals::client_globals::functions,
	},
	GlobalsFile {
		name: "DebugGlobals",
		functions: crate::classes::globals::debug_globals::functions,
	},
	GlobalsFile {
		name: "FileGlobals",
		functions: crate::classes::globals::file_globals::functions,
	},
	GlobalsFile {
		name: "FlowGlobals",
		functions: crate::classes::globals::flow_globals::functions,
	},
	GlobalsFile {
		name: "InputGlobals",
		functions: crate::classes::globals::input_globals::functions,
	},
	GlobalsFile {
		name: "JoypadGlobals",
		functions: crate::classes::globals::joypad_globals::functions,
	},
	GlobalsFile {
		name: "NetworkGlobals",
		functions: crate::classes::globals::network_globals::functions,
	},
	GlobalsFile {
		name: "OptionsGlobals",
		functions: crate::classes::globals::options_globals::functions,
	},
	GlobalsFile {
		name: "VideoGlobals",
		functions: crate::classes::globals::video_globals::functions,
	},
	GlobalsFile {
		name: "SoundGlobals",
		functions: crate::classes::globals::sound_globals::functions,
	},
	GlobalsFile {
		name: "WorldSetupGlobals",
		functions: crate::classes::globals::world_setup_globals::functions,
	},
	GlobalsFile {
		name: "ClimateGlobals",
		functions: crate::classes::globals::climate_globals::functions,
	},
];

/// The descriptions of every hand-written class over `host`.
pub fn all_classes(host: &Rc<Host>) -> Vec<ClassDef> {
	CLASS_FILES.iter().map(|file| (file.build)(host)).collect()
}

/// The classes that exist only in debug mode, by their Lua names (spec/ui/debug-mode.md DB13): the reflection classes of the helpers.
pub const DEBUG_ONLY_CLASSES: [&str; 2] = ["Field", "Method"];

/// The global functions of every holder over `host`.
pub fn all_functions(host: &Rc<Host>) -> Vec<MethodDef> {
	GLOBALS_FILES.iter().flat_map(|file| (file.functions)(host)).collect()
}

/// The classes and global functions over `host` as `profile` sees them: the base set with the profile's changes applied. With no profile
/// (the faithful API, the pinned build) it is the base set itself, built the same way as [`all_classes`] and [`all_functions`].
pub fn compose(
	host: &Rc<Host>,
	profile: Option<&Profile>,
) -> ApiSet {
	let mut set = ApiSet {
		classes: all_classes(host),
		functions: all_functions(host),
	};
	if let Some(profile) = profile {
		edit_set(&mut set, profile, host);
	}
	set
}
