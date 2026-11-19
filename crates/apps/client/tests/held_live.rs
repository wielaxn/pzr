//! What the played character's hands and attached slots draw (task WPN-6 = ANIM-HELD B3 and B4; spec sim/held-items.md HI8 to HI13): the items are put
//! into the hands and slots through the Lua calls of the stock's script `tests/oracle/player_motion/held_items.lua`, and the look the body is drawn with
//! lists the model of each, on the bone and with the placement the spec says. No window: the look is what the played game hands the renderer.

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::character_model::{CharacterLook, MeshCarrier};
use pz_render_ui::UiFrame;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);

const PRESS_NEXT_CHUNK: &str = r#"
local main = MainScreen.instance
local function press(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
if press(WorldSelect and WorldSelect.instance) then return end
if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
if press(main.charCreationProfession) then return end
press(main.charCreationMain)
"#;
const START_CHUNK: &str = r#"
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
"#;
struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
}

impl Game {
	fn frames_holding(
		&mut self,
		count: u32,
		held: HeldDirections,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held,
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		self.frames_holding(count, HeldDirections::default());
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=held-live").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=held-live")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	/// The menu, the creation screens, the build, the loading screen and the click that starts the game.
	fn play(&mut self) {
		self.frames(30);
		self.lua(START_CHUNK);
		for _ in 0..30 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
			if self.text("MainScreen.instance.charCreationMain and MainScreen.instance.charCreationMain:getIsVisible()") == "true" {
				break;
			}
		}
		self.frames(10);
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		self.frames(LOADING_FRAMES);
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started() -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-held-live-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
	};
	game.play();
	Some(game)
}

/// The look the played body is drawn with now.
fn drawn_look(game: &mut Game) -> std::sync::Arc<CharacterLook> {
	game.menu
		.game()
		.and_then(|play| play.played_body())
		.and_then(|body| body.look)
		.expect("the played body has a look")
}

/// The bone and placement of a mesh of the look whose model ends with `name`: `None` when the look has no such mesh; `Some(None)` for a skinned one.
fn mesh_named<'a>(
	look: &'a CharacterLook,
	name: &str,
) -> Option<&'a pz_render_shared::character_model::LookMesh> {
	look.meshes.iter().find(|mesh| mesh.model.to_lowercase().ends_with(name))
}

fn bone_of(mesh: &pz_render_shared::character_model::LookMesh) -> Option<&str> {
	match &mesh.carrier {
		MeshCarrier::PlacedOnBone {
			bone,
			..
		} => Some(bone),
		_ => None,
	}
}

/// The calls of the stock's states (`held_items.lua`): clear the hands, then put the items in.
const CLEAR: &str = "local p = getSpecificPlayer(0) p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getAttachedItems():clear() p:getInventory():clear() p:resetModel()";

fn state(
	game: &mut Game,
	chunk: &str,
) -> std::sync::Arc<CharacterLook> {
	game.lua(CLEAR);
	game.frames(3);
	game.lua(&format!("local p = getSpecificPlayer(0) {chunk} p:resetModel()"));
	game.frames(5);
	drawn_look(game)
}

#[test]
fn a_bat_in_both_hands_is_drawn_once_on_the_primary_bone_and_leaves_with_the_hands() {
	let Some(mut game) = started() else {
		return;
	};
	let bare = drawn_look(&mut game).meshes.len();
	let look = state(&mut game, "local b = p:getInventory():AddItem('Base.BaseballBat') p:setPrimaryHandItem(b) p:setSecondaryHandItem(b)");
	assert_eq!(look.meshes.len(), bare + 1, "one mesh more, not two");
	let bat = mesh_named(&look, "baseballbat").expect("the bat is drawn");
	assert_eq!(bone_of(bat), Some("Bip01_Prop1"));
	assert_eq!(bat.texture.as_deref(), Some("weapons/2handed/Baseballbat"));
	let bare_again = state(&mut game, "");
	assert_eq!(bare_again.meshes.len(), bare);
}

#[test]
fn a_weapon_in_the_secondary_hand_alone_hangs_on_the_secondary_bone() {
	let Some(mut game) = started() else {
		return;
	};
	let look = state(&mut game, "p:setSecondaryHandItem(p:getInventory():AddItem('Base.Hammer'))");
	let hammer = mesh_named(&look, "hammer_forged_hand").expect("the hammer is drawn");
	assert_eq!(bone_of(hammer), Some("Bip01_Prop2"));
}

#[test]
fn a_bag_in_the_hand_is_its_skinned_stand_in_once_whichever_hands_hold_it() {
	let Some(mut game) = started() else {
		return;
	};
	let bare = drawn_look(&mut game).meshes.len();
	let one = state(&mut game, "p:setPrimaryHandItem(p:getInventory():AddItem('Base.Bag_DuffelBag'))");
	assert_eq!(one.meshes.len(), bare + 1);
	let bag = mesh_named(&one, "duffelbag_rhand.x").expect("the duffel bag stand-in is drawn");
	assert_eq!(bag.carrier, MeshCarrier::Skinned);
	assert!(bag.texture.is_some(), "the stand-in has a picture");
	let both = state(&mut game, "local b = p:getInventory():AddItem('Base.Bag_DuffelBag') p:setPrimaryHandItem(b) p:setSecondaryHandItem(b)");
	assert_eq!(both.meshes.len(), bare + 1, "the same bag in both hands is drawn once");
}

#[test]
fn food_and_tools_that_are_not_weapons_draw_nothing_but_a_torch_draws_its_model() {
	let Some(mut game) = started() else {
		return;
	};
	let bare = drawn_look(&mut game).meshes.len();
	for item in ["Base.Apple", "Base.Saw"] {
		let look = state(&mut game, &format!("p:setPrimaryHandItem(p:getInventory():AddItem('{item}'))"));
		assert_eq!(look.meshes.len(), bare, "{item} shows nothing in the hand");
	}
	let torch = state(&mut game, "p:setPrimaryHandItem(p:getInventory():AddItem('Base.Torch'))");
	let model = mesh_named(&torch, "flashlight").expect("the torch is drawn");
	assert_eq!(bone_of(model), Some("Bip01_Prop1"));
}

#[test]
fn an_attached_pistol_hangs_on_the_bone_of_its_slots_attachment() {
	let Some(mut game) = started() else {
		return;
	};
	let bare = drawn_look(&mut game).meshes.len();
	let look = state(&mut game, "p:setAttachedItem('Holster Right', p:getInventory():AddItem('Base.Pistol'))");
	let attached = game.text("getSpecificPlayer(0):getAttachedItems():size()");
	assert_eq!(attached, "1", "the pistol hangs in the slot");
	assert_eq!(look.meshes.len(), bare + 1);
	let pistol = mesh_named(&look, "m9_pistol").expect("the pistol is drawn");
	assert_eq!(bone_of(pistol), Some("Bip01_Pelvis"));
}

#[test]
fn the_eaten_apple_is_drawn_in_the_secondary_hand_while_the_action_runs_and_gone_after() {
	let Some(mut game) = started() else {
		return;
	};
	let bare = drawn_look(&mut game).meshes.len();
	game.lua(CLEAR);
	game.frames(3);
	game.lua(
		"local p = getSpecificPlayer(0) local a = p:getInventory():AddItem('Base.Apple') ISTimedActionQueue.add(ISEatFoodAction:new(p, a, 1))",
	);
	game.frames(30);
	let eating = drawn_look(&mut game);
	let apple = mesh_named(&eating, "worlditems/apple.x").or_else(|| mesh_named(&eating, "worlditems/apple"));
	let apple = apple.expect("the apple is drawn while it is eaten");
	assert_eq!(bone_of(apple), Some("Bip01_Prop2"));
	assert_eq!(eating.meshes.len(), bare + 1);
	game.lua("ISTimedActionQueue.clear(getSpecificPlayer(0))");
	game.frames(10);
	assert_eq!(drawn_look(&mut game).meshes.len(), bare, "the hands show again when the action stops");
}
