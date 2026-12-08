//! What the client's Lua classes share: the state of one client VM (the interface tree and the Lua tables its elements are linked to, the
//! textures, the core settings and the colours) and the small class builder that runs over it.

pub mod cache_listings;
pub mod class_constants;
pub mod compass;
pub mod clip_mark;
pub mod clip_members;
pub mod colour_objects;
pub mod config_option_members;
pub mod core_flag_members;
pub mod credits_book;
pub mod debug_state;
pub mod credits_constants;
pub mod csv_list;
pub mod definition_book;
pub mod definition_entry;
pub mod draw_arguments;
pub mod draw_item_icon;
pub mod draw_rectangle_members;
pub mod draw_string_members;
pub mod draw_text_members;
pub mod draw_texture_members;
pub mod element_lists;
pub mod element_members;
pub mod enum_members;
pub mod flow_members;
pub mod flow_requests;
pub mod font_book;
pub mod hair_book;
pub mod holder_functions;
pub mod human_look;
pub mod input_state;
pub mod inventory_panels;
pub mod item_book;
pub mod item_textures;
pub mod item_tooltip;
pub mod key_binding_members;
pub mod key_names;
pub mod key_queries;
pub mod list_key;
pub mod live_camera;
pub mod lua_callbacks;
pub mod map_cell_limits;
pub mod map_data_registry;
pub mod map_folders;
pub mod map_info_table;
pub mod meter_state;
pub mod mod_lists;
pub mod model_drag;
pub mod model_draw;
pub mod model_preview_state;
pub mod moodle_background;
pub mod moodle_blink;
pub mod moodle_kind;
pub mod moodle_levels;
pub mod moodle_panel_draw;
pub mod moodle_panel_place;
pub mod moodle_panel_state;
pub mod moodle_panel_update;
pub mod moodle_slot;
pub mod moodle_slot_order;
pub mod moodle_text;
pub mod moodle_tooltip_draw;
pub mod object_store;
pub mod option_accessors;
pub mod option_file_members;
pub mod option_members;
pub mod option_special_members;
pub mod options_state;
pub mod overlay_members;
pub mod performance_state;
pub mod pzr_font;
pub mod radial_menu_state;
pub mod random_look;
pub mod rich_text_object;
pub mod save_folders;
pub mod save_info;
pub mod screen_kind;
pub mod speed_control;
pub mod sprite_book;
pub mod started_world;
pub mod state_class;
pub mod survivor_fields;
pub mod survivor_members;
pub mod table_helpers;
pub mod text_book;
pub mod tooltip_state;
pub mod text_box_draw;
pub mod text_box_state;
pub mod text_entry;
pub mod text_functions;
pub mod text_reader;
pub mod texture_book;
pub mod user_files;
pub mod video_book;
pub mod video_picture;
pub mod world_generation;
pub mod world_setup;
pub mod world_setup_members;
pub mod world_zone_members;
pub mod zone_book;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use pz_lua::{Table, Value};
use pz_ui::{ElementId, FrameClock, OverlayState, Transition, UiFrame, UiTree};

use self::credits_book::CreditsBook;
use self::definition_book::DefinitionBook;
use self::element_lists::ElementLists;
use self::flow_requests::FlowRequests;
use self::font_book::FontBook;
use self::hair_book::{HairBook, StyleRef};
use self::human_look::HumanLook;
use self::input_state::InputState;
use self::inventory_panels::InventoryPanels;
use self::item_book::ItemBook;
use self::map_data_registry::MapDataRegistry;
use self::meter_state::{GaugeState, RadialBarState};
use self::mod_lists::ModLists;
use self::model_preview_state::ModelPreviewState;
use self::moodle_kind::MoodleKind;
use self::moodle_levels::MoodleLevels;
use self::moodle_panel_state::MoodlePanelState;
use self::object_store::ObjectStore;
use self::options_state::OptionsState;
use self::performance_state::PerformanceState;
use self::radial_menu_state::RadialMenuState;
use self::tooltip_state::TooltipState;
use self::rich_text_object::RichTextObject;
use self::sprite_book::SpriteBook;
use self::started_world::StartedWorld;
use self::survivor_fields::SurvivorFields;
use self::text_book::TextBook;
use self::text_box_state::TextBoxState;
use self::text_reader::TextReader;
use self::texture_book::TextureBook;
use self::user_files::FileWriter;
use self::video_book::VideoBook;
use self::world_generation::WorldGeneration;
use self::world_setup::WorldSetup;
use self::zone_book::ZoneBook;
use crate::logic::stubs::NotYetLog;

/// The window size of the stock client's first start, in pixels (spec/ui/boot-and-flow.md B1 step 2; the oracle runs at 1280 by 720).
pub const DEFAULT_SCREEN: (u32, u32) = (1280, 720);
/// What an option set from Lua does outside the client's own state: told the option's name and its new text.
pub type OptionFollower = Rc<dyn Fn(&str, &str)>;

/// The switches of `SystemDisabler`: off until something sets them.
#[derive(Debug, Default)]
pub struct SystemDisablerState {
	/// The unlimited frame-rate choice is hidden when this is on.
	pub uncapped_fps: Cell<bool>,
	/// The advanced sound page of the options is shown when this is on.
	pub advanced_sound_options: Cell<bool>,
}

/// How the frame asks which object of the map lies under a window point (world-interaction WI30).
pub type WorldPicker = Rc<dyn Fn(&pz_lua::Lua, (f32, f32)) -> Option<pz_lua::Value>>;

/// The state of the client's classes in one VM.
pub struct ClientState {
	/// The interface tree the shipped Lua builds.
	pub tree: Rc<RefCell<UiTree>>,
	/// The tick gate of the interface frame: when the `update` callbacks are due, and the time since the last one.
	pub frame_clock: Cell<FrameClock>,
	/// The list objects of the root list and of child lists the Lua was given.
	pub element_lists: RefCell<ElementLists>,
	/// The errors the Lua callbacks of elements raised (`update`, `render`, `onResize`...), as `callback: message`.
	pub callback_errors: RefCell<Vec<String>>,
	/// How deep the stencil clip is nested (spec/ui/element-tree.md T25); the root render resets it to 0.
	pub clip_level: Cell<u32>,
	/// Whether `suspendStencil` turned the clip test off and `resumeStencil` has not turned it on again; the root render resets it with the clip level.
	pub clip_suspended: Cell<bool>,
	/// Whether a failed `prerender` or `render` has the clips it opened closed when it ends (registry row Q345, the switch `fix-close-failed-clips`);
	/// off keeps the original's leak.
	pub close_failed_clips: Cell<bool>,
	/// Whether the prompt of a new game's loading screen shows as soon as the world is ready (registry row Q348, the switch
	/// `skip-new-game-intro-wait`); off keeps the original's wait for the intro texts to end.
	pub skip_new_game_intro_wait: Cell<bool>,
	/// The draw list of the frame in progress: what the draw calls the Lua made since the frame began turned into (spec/ui/drawing.md). The host
	/// hands it to the painter after the frame.
	pub frame: RefCell<UiFrame>,
	/// The draw list of the last finished frame, taken from `frame` after `OnPostUIDraw`: what the painter draws. Draw calls made after that
	/// (from `OnRenderTick`) land in `frame` and are thrown away at the start of the next frame (spec/ui/render-stage.md G9).
	pub finished_frame: RefCell<UiFrame>,
	/// The draw list of the engine's own picture behind the interface (the title screen's background), made with the last finished frame.
	pub finished_background: RefCell<UiFrame>,
	/// The fade counters and the switches of the paused label.
	pub overlays: RefCell<OverlayState>,
	/// Whether `StartOutline` switched the outline shader on and `EndOutline` has not ended it yet (spec/ui/element-tree.md T35).
	pub outline_started: Cell<bool>,
	/// The fonts of the install, for measuring and drawing text.
	pub fonts: RefCell<FontBook>,
	/// The time of the frame in progress in milliseconds, which `getTimestampMs()` answers; the frame sets it.
	pub now_ms: Cell<f64>,
	/// The pointer position in window pixels; the input step moves it.
	pub pointer: Cell<(f32, f32)>,
	/// The mouse, the keyboard, the key bindings and the text entry.
	pub input: InputState,
	/// The inventory and loot windows the Lua made for player 0 and their tooltips.
	pub inventory_panels: InventoryPanels,
	/// The performance settings `getPerformance()` hands out.
	pub performance: PerformanceState,
	/// The text boxes' text and switches, by element.
	pub text_boxes: RefCell<HashMap<ElementId, TextBoxState>>,
	/// The settings of the model previews, by element.
	pub model_previews: RefCell<HashMap<ElementId, ModelPreviewState>>,
	/// The moodle panels of the four local player slots (`UIManager.getMoodleUI`), made when first asked for.
	pub moodle_panels: RefCell<Vec<ElementId>>,
	/// The character each health panel shows (`NewHealthPanel.new`, `SetCharacter`).
	pub health_panel_characters: RefCell<HashMap<ElementId, pz_entities::hecs::Entity>>,
	/// What each moodle panel keeps between frames: its slots, their order and the blink.
	pub moodle_panel_states: RefCell<HashMap<ElementId, MoodlePanelState>>,
	/// The moodle levels of the local player's character as the frame last read them from the game; none while no character is played.
	pub moodle_levels: Cell<Option<MoodleLevels>>,
	/// Whether each local player's search mode is switched on (`getSearchMode():setEnabled`).
	pub search_mode_enabled: Cell<[bool; 4]>,
	/// The moodle the core names as blinking (`getCore():setBlinkingMoodle`); none: no moodle blinks.
	pub blinking_moodle: Cell<Option<MoodleKind>>,
	/// The clock element of the game screen (`UIManager.getClock`), made when first asked for.
	pub clock_panel: Cell<Option<ElementId>>,
	/// The moodle panels `UIManager.setVisibleAllUI(false)` hid (they were shown), to be shown again by `setVisibleAllUI(true)`.
	pub moodles_hidden_by_all_ui: RefCell<Vec<ElementId>>,
	/// The ammo types the Lua was handed (`InventoryItem:getAmmoType`), as the texts of their resource locations; an object holds a place in the list.
	pub ammo_types: RefCell<Vec<String>>,
	/// The radii and slices of the radial menus, by element.
	pub radial_menus: RefCell<HashMap<ElementId, RadialMenuState>>,
	/// The flags of the item tooltip helpers, by element.
	pub tooltips: RefCell<HashMap<ElementId, TooltipState>>,
	/// The needles of the vehicle gauges, by element.
	pub gauges: RefCell<HashMap<ElementId, GaugeState>>,
	/// The values of the round progress bars, by element.
	pub radial_bars: RefCell<HashMap<ElementId, RadialBarState>>,
	/// The Lua tables the elements were made for; an element names its table by position in this list.
	pub element_tables: RefCell<Vec<Table>>,
	/// The textures asked for by name, with the sizes read from the install.
	pub textures: RefCell<TextureBook>,
	/// Debug mode: the flag of the process, the registry of the debug options and the errors of the debug-gated calls.
	pub debug: debug_state::DebugState,
	/// The videos that are open and the runtime that plays them.
	pub video: RefCell<VideoBook>,
	/// The size of the window in pixels, as the Lua sees it (`getCore():getScreenWidth()`).
	pub screen: Cell<(u32, u32)>,
	/// The size of the display's drawing area as the window last reported it; the screen follows it at the start of each frame (spec/ui/scaling.md S1). None: nothing reported.
	pub display_size: Cell<Option<(u32, u32)>>,
	/// The client options (`options.ini`) and what the options screen keeps beside them.
	pub options: RefCell<OptionsState>,
	/// The lines the client wrote to its log while the Lua ran: refused option values, the Lua's own `log` calls.
	pub console: RefCell<Vec<String>>,
	/// The map the map screen selected (`Core.setSelectedMap`); none until one is.
	pub selected_map: RefCell<Option<String>>,
	/// Whether the microphone test is on (`Core.setTestingMicrophone`).
	pub testing_microphone: Cell<bool>,
	/// Whether the inventory is in select-all (`Core.setIsSelectingAll`): a flag the Lua sets and reads; no engine rule reads it yet (spec/ui/core-and-misc-api.md N4).
	pub selecting_all: Cell<bool>,
	/// The cursor the interface draws is the engine's own (`setDisplayCursor`; the stock's default is on).
	pub display_cursor: Cell<bool>,
	/// The engine switches `SystemDisabler` reads and writes.
	pub system_disabler: SystemDisablerState,
	/// The window size and mode the Lua asked for with `setResolution` and the like, that the program that owns the window may follow: width, height and
	/// whether full screen.
	pub window_request: Cell<Option<(u32, u32, bool)>>,
	/// The video modes the options screen offers, as (width, height); the first call of `getScreenModes` freezes them into a file.
	pub display_modes: RefCell<Vec<(u32, u32)>>,
	/// The item scripts that can be looked up by name.
	pub items: RefCell<ItemBook>,
	/// The hair styles of the install, read the first time one is asked for.
	pub hair_styles: RefCell<HairBook>,
	/// The hair styles the Lua holds objects for (`HairStyle`).
	pub hair_style_objects: Rc<ObjectStore<StyleRef>>,
	/// The beard styles the Lua holds objects for (`BeardStyle`): the place in the list.
	pub beard_style_objects: Rc<ObjectStore<usize>>,
	/// The voice styles the Lua holds objects for (`VoiceStyle`): the place in the list.
	pub voice_style_objects: Rc<ObjectStore<usize>>,
	/// The trait and profession definitions the character creation screens list.
	pub definitions: RefCell<DefinitionBook>,
	/// The groups, roles and names of the credits screen.
	pub credits: RefCell<CreditsBook>,
	/// The names of later interface steps that answered with their neutral value, and when.
	pub not_yet: NotYetLog,
	/// The game install the client runs from, for the files it reads by name (the sandbox presets).
	pub install: RefCell<Option<PathBuf>>,
	/// The folder the client keeps its files in (`~/Zomboid` in the stock); none: no file exists.
	pub cache_dir: RefCell<Option<PathBuf>>,
	/// The files the Lua is reading (`getFileReader`).
	pub readers: Rc<ObjectStore<TextReader>>,
	/// The files the Lua is writing (`getFileWriter`).
	pub writers: Rc<ObjectStore<FileWriter>>,
	/// The generic lists (`ArrayList`) the Lua makes and the engine hands out.
	pub lists: Rc<ObjectStore<Vec<Value>>>,
	/// The maps from one Lua value to another (`HashMap`) the engine hands out, as lists of pairs in the order they were made.
	pub maps: Rc<ObjectStore<Vec<(Value, Value)>>>,
	/// The date formats the Lua made (`SimpleDateFormat`): the pattern of each.
	pub date_patterns: Rc<ObjectStore<String>>,
	/// The hover fade clocks the Lua made (`UITransition`).
	pub transitions: Rc<ObjectStore<Transition>>,
	/// The clock the fades read: the time now and the time since the manager's last render, in milliseconds. The frame step sets it.
	pub ui_clock: Cell<(f64, f64)>,
	/// The survivors the Lua made (`IsoSurvivor`); each holds the description it was made from.
	pub survivors: Rc<ObjectStore<Vec<Value>>>,
	/// The vectors of three numbers the Lua makes (`Vector3f`).
	pub vectors: Rc<ObjectStore<[f32; 3]>>,
	/// Whether the Lua told the terms screen it took the screen over (`fromLua0("created")`).
	pub terms_screen_created: Cell<bool>,
	/// Whether the Lua asked the terms screen to leave (`fromLua0("exit")`).
	pub terms_screen_exit_asked: Cell<bool>,
	/// Whether `OnRenderTick` fires once per frame; the Lua switches it (`GameWindow.doRenderEvent`).
	pub render_event: Cell<bool>,
	/// The common hair colours and trouser colours the shipped Lua registered (`SurvivorDesc.addHairColor`, `addTrouserColor`).
	pub hair_colors: RefCell<Vec<[f32; 3]>>,
	pub trouser_colors: RefCell<Vec<[f32; 3]>>,
	/// The fields of the survivor description the creation screens fill.
	pub survivor: RefCell<SurvivorFields>,
	/// How the description looks as a human body: hair, beard, skin.
	pub human_look: RefCell<HumanLook>,
	/// The character that holds the clothes of the description (its worn list is the description's): made when the screens first dress the description.
	pub wardrobe: Cell<Option<pz_entities::hecs::Entity>>,
	/// The sim API host of this VM, for the client classes that act on the characters (`getScriptManager():checkAutoLearn(player)`).
	pub sim_host: RefCell<std::rc::Weak<crate::support::host::Host>>,
	/// The recipes that are learned by reaching a skill level.
	pub auto_learn: RefCell<pz_actors::creation::auto_learn::AutoLearnTable>,
	/// What the Lua asked of the state machine: a forced screen, leaving the game, a reset of the Lua world.
	pub flow: FlowRequests,
	/// What the Lua set for the game it is about to start.
	pub setup: RefCell<WorldSetup>,
	/// The zones the map's Lua registered while the world loaded.
	pub zones: RefCell<ZoneBook>,
	/// The overlays, fence tiles, sprite handlers and basement definitions the Lua registered.
	pub map_data: RefCell<MapDataRegistry>,
	/// The sprites the Lua looked up by name, with the properties it changed.
	pub sprites: RefCell<SpriteBook>,
	/// The pictures of the tile packs as masks, for the object under the pointer.
	pub picture_masks: RefCell<crate::support::object_picker::PictureMasks>,
	/// The camera the window runs for the played game, shared each frame; none where no window runs the game (the probe host, a test), which then
	/// answers for a camera that follows the character with no pan at zoom 1 (registry row D484).
	pub camera: Cell<Option<live_camera::LiveCamera>>,
	/// The pick of a running game's pointer: the object of the map under a window point, as a Lua value. None while no game runs.
	pub world_pick: RefCell<Option<WorldPicker>>,
	/// The parameters of the world generator the screens set.
	pub world_generation: RefCell<WorldGeneration>,
	/// The world the loading screen's build made; none before the build ends.
	pub started_world: RefCell<Option<StartedWorld>>,
	/// The number of zombies (the `Zombies` option, 6 is none) a new game gets when the screens leave the option at its default; none: the option is left as it is.
	pub new_game_zombies: Cell<Option<u8>>,
	/// The chunk window kept loaded round local player 0: what `IsoChunkMap` answers. The build sets it with the world, and the running game moves it with the
	/// player (spec/sim/live-start.md LS8).
	pub chunk_window: Cell<Option<pz_world::ChunkWindow>>,
	/// The character of the local player 0, once the game screen made it: what `getSpecificPlayer(0)` answers.
	pub local_player: Cell<Option<pz_entities::hecs::Entity>>,
	/// The size of the hit list of each character's last attack, set at its collision moment: what `getLastHitCount` answers (spec weapon-melee WM16).
	pub last_hit_counts: RefCell<std::collections::HashMap<pz_entities::hecs::Entity, i64>>,
	/// The table `GameTime:getModData()` hands out: made on the first ask and kept for the life of the VM.
	pub game_time_mod_data: RefCell<Option<Table>>,
	/// The resource locations the Lua made (`ResourceLocation.of`): the `namespace:path` text of each.
	pub resource_locations: Rc<ObjectStore<String>>,
	/// The named lists of active mods (`ActiveMods.getById`).
	pub mod_lists: RefCell<ModLists>,
	/// The map groups the Lua made (`MapGroups`): the folders of each group.
	pub map_groups: Rc<ObjectStore<Vec<Vec<String>>>>,
	/// The colours of the colour objects (`ColorInfo`): red, green, blue, alpha.
	pub colors: RefCell<Vec<[f32; 4]>>,
	/// The language list and the translation tables.
	pub texts: RefCell<TextBook>,
	/// The text objects the Lua made (`TextDrawObject`).
	pub rich_texts: Rc<ObjectStore<RichTextObject>>,
	/// The time between the last two interface updates in seconds: what the clock's frame multipliers follow outside a game. None until the
	/// second update has run.
	pub frame_seconds: Cell<Option<f64>>,
	/// The time of the last interface update in milliseconds, for the frame time.
	pub last_update_ms: Cell<Option<f64>>,
	/// What an option set from Lua does outside the client's own state, told its name and its new text: the sound volumes move the mix at once
	/// (spec/audio/ui.md UA19). Called on every successful set, changed or not.
	pub option_followers: RefCell<Vec<OptionFollower>>,
}

impl Default for ClientState {
	fn default() -> Self {
		let lists: Rc<ObjectStore<Vec<Value>>> = ObjectStore::new();
		let empty_lists = lists.clone();
		ClientState {
			not_yet: NotYetLog::with_empty_list(move || empty_lists.make("ArrayList", Vec::new())),
			tree: Rc::default(),
			frame_clock: Cell::new(FrameClock::default()),
			element_lists: RefCell::default(),
			callback_errors: RefCell::default(),
			clip_level: Cell::new(0),
			clip_suspended: Cell::new(false),
			close_failed_clips: Cell::new(false),
			skip_new_game_intro_wait: Cell::new(false),
			frame: RefCell::default(),
			finished_frame: RefCell::default(),
			finished_background: RefCell::default(),
			overlays: RefCell::default(),
			outline_started: Cell::new(false),
			fonts: RefCell::default(),
			now_ms: Cell::new(0.0),
			pointer: Cell::new((0.0, 0.0)),
			input: InputState::default(),
			inventory_panels: InventoryPanels::default(),
			performance: PerformanceState::default(),
			text_boxes: RefCell::default(),
			model_previews: RefCell::default(),
			moodle_panels: RefCell::default(),
			health_panel_characters: RefCell::default(),
			moodle_panel_states: RefCell::default(),
			moodle_levels: Cell::new(None),
			blinking_moodle: Cell::new(None),
			search_mode_enabled: Cell::new([false; 4]),
			clock_panel: Cell::new(None),
			moodles_hidden_by_all_ui: RefCell::default(),
			ammo_types: RefCell::default(),
			radial_menus: RefCell::default(),
			tooltips: RefCell::default(),
			gauges: RefCell::default(),
			radial_bars: RefCell::default(),
			element_tables: RefCell::default(),
			textures: RefCell::default(),
			debug: debug_state::DebugState::default(),
			video: RefCell::default(),
			screen: Cell::new(DEFAULT_SCREEN),
			display_size: Cell::new(None),
			options: RefCell::default(),
			console: RefCell::default(),
			selected_map: RefCell::new(None),
			testing_microphone: Cell::new(false),
			selecting_all: Cell::new(false),
			display_cursor: Cell::new(true),
			system_disabler: SystemDisablerState::default(),
			window_request: Cell::new(None),
			display_modes: RefCell::default(),
			items: RefCell::default(),
			hair_styles: RefCell::default(),
			hair_style_objects: ObjectStore::new(),
			beard_style_objects: ObjectStore::new(),
			voice_style_objects: ObjectStore::new(),
			definitions: RefCell::default(),
			credits: RefCell::default(),
			install: RefCell::new(None),
			cache_dir: RefCell::new(None),
			readers: ObjectStore::new(),
			writers: ObjectStore::new(),
			lists,
			maps: ObjectStore::new(),
			date_patterns: ObjectStore::new(),
			transitions: ObjectStore::new(),
			ui_clock: Cell::new((0.0, 0.0)),
			survivors: ObjectStore::new(),
			vectors: ObjectStore::new(),
			terms_screen_created: Cell::new(false),
			terms_screen_exit_asked: Cell::new(false),
			render_event: Cell::new(false),
			hair_colors: RefCell::default(),
			trouser_colors: RefCell::default(),
			survivor: RefCell::default(),
			human_look: RefCell::default(),
			wardrobe: Cell::new(None),
			sim_host: RefCell::default(),
			auto_learn: RefCell::default(),
			flow: FlowRequests::default(),
			setup: RefCell::default(),
			zones: RefCell::default(),
			map_data: RefCell::default(),
			sprites: RefCell::default(),
			picture_masks: RefCell::default(),
			camera: Cell::new(None),
			world_pick: RefCell::default(),
			world_generation: RefCell::default(),
			started_world: RefCell::new(None),
			new_game_zombies: Cell::new(None),
			chunk_window: Cell::new(None),
			local_player: Cell::new(None),
			last_hit_counts: RefCell::default(),
			game_time_mod_data: RefCell::new(None),
			resource_locations: ObjectStore::new(),
			mod_lists: RefCell::default(),
			map_groups: ObjectStore::new(),
			colors: RefCell::default(),
			texts: RefCell::default(),
			rich_texts: ObjectStore::new(),
			frame_seconds: Cell::new(None),
			last_update_ms: Cell::new(None),
			option_followers: RefCell::default(),
		}
	}
}

/// The state the classes of one VM share.
pub type SharedClient = Rc<ClientState>;

impl ClientState {
	/// A new state: an empty tree, no textures, the default window.
	pub fn shared() -> SharedClient {
		let state = Rc::new(ClientState::default());
		state.install_builtin_fonts();
		state
	}

	/// Gives the font book the built-in fonts over the picture table the textures hold now.
	pub fn install_builtin_fonts(&self) {
		let textures = self.textures.borrow().install_textures();
		self.fonts.borrow_mut().use_builtin(&textures);
	}

	/// The size level of the fonts: the option, or what the window height gives when the option is automatic.
	pub fn font_size_level(&self) -> u32 {
		let option = self.options.borrow().whole("fontSize");
		pz_ui::logic::fonts::font_size_level(option as u32, self.screen.get().1)
	}

	/// Gives the performance settings the values the options hold (spec/ui/options.md O4): the frame rate and whether it is uncapped, the fog,
	/// the view cone, the puddles, the water and the lighting rate.
	pub fn apply_options_to_settings(&self) {
		let options = self.options.borrow();
		let whole = |name: &str| options.whole(name) as i32;
		let settings = &self.performance;
		settings.frame_rate.set(whole("frameRate"));
		settings.uncapped.set(options.flag("uncappedFPS"));
		settings.fog_quality.set(whole("fogQuality"));
		settings.view_cone_opacity.set(whole("viewConeOpacity"));
		settings.puddles_quality.set(whole("puddles"));
		settings.water_quality.set(whole("water"));
		settings.lighting_fps.set(whole("lightFPS"));
	}

	/// Tells the followers of the options that one was set.
	pub fn tell_option_followers(
		&self,
		key: &str,
		value: &str,
	) {
		let followers = self.option_followers.borrow().clone();
		for follower in followers {
			follower(key, value);
		}
	}

	/// Hands over the world the build made: the program that runs the game makes its simulation from it. None before the build ends or after it was taken.
	pub fn take_started_world(&self) -> Option<StartedWorld> {
		self.started_world.borrow_mut().take()
	}

	/// Writes a line to the client's log.
	pub fn log_line(
		&self,
		line: String,
	) {
		self.console.borrow_mut().push(line);
	}
}
