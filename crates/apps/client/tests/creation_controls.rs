//! The character creation screens of the shipped Lua in our client (task WEAR-LIVE step 7): every customization control is exercised through the screens' own
//! calls and the Lua errors and the engine names that answered nothing are listed. `PZR_CREATE_LUA` runs a scratch chunk on the main creation screen.

use std::time::Duration;

use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::output::Picture;
use pz_render_ui::{NoModels, UiFrame, UiScreen};
use pz_camera::logic::camera::HeldDirections;
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use pz_render_window::preview_renderer::PreviewRenderer;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// The scan code of Backspace.
const BACKSPACE: u16 = 14;
/// The forename and surname boxes of the main creation screen, as the stock's picture shows them (`create_main.png`).
const FORENAME_BOX: (f32, f32) = (300.0, 58.0);
const SURNAME_BOX: (f32, f32) = (300.0, 90.0);
/// The avatar's turn buttons at the foot of its panel.
const TURN_LEFT_BUTTON: (f32, f32) = (492.0, 631.0);
const TURN_RIGHT_BUTTON: (f32, f32) = (765.0, 631.0);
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

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

/// The avatar's rectangle in the 1280 by 720 creation screen: the panel the stock's picture shows (`create_main.png`).
const AVATAR_RECT: (u32, u32, u32, u32) = (481, 49, 296, 593);

impl Game {
	/// The screen as the window shows it now: the menu's background, the interface frame over it and the 3D pass's pictures of the avatar. `None`
	/// when no GPU opens.
	fn painted(
		&mut self,
		with_previews: bool,
	) -> Option<Picture> {
		let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
		let mut screen = UiScreen::new(&context, SIZE);
		let behind = self.menu.background().unwrap_or_default();
		let textures = self.menu.textures();
		let install = oracle_install().ok()?;
		let mut renderer = PreviewRenderer::new(&context, &install);
		if with_previews {
			renderer.set_scenes(self.menu.preview_scenes(&self.last));
			screen.paint_over_background_with_models(&behind, &self.last, &textures, &mut renderer);
		} else {
			screen.paint_over_background_with_models(&behind, &self.last, &textures, &mut NoModels);
		}
		screen.read_back().ok()
	}

	/// A click of the left button at the pixel: the pointer moves there, goes down for a few frames and up.
	fn click(
		&mut self,
		at: (f32, f32),
	) {
		self.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
	}

	/// One press and release of a keyboard key (its scan code).
	fn press_key(
		&mut self,
		code: u16,
	) {
		self.menu.host().with_input(|input| input.press_key(code));
		self.frames(2);
		self.menu.host().with_input(|input| input.release_key(code));
		self.frames(2);
	}

	/// The text of a name box replaced by key presses: a click for the focus, the box emptied with Backspace, then the characters typed.
	fn type_name(
		&mut self,
		box_at: (f32, f32),
		name: &str,
	) {
		self.click(box_at);
		for _ in 0..40 {
			self.press_key(BACKSPACE);
		}
		for character in name.chars() {
			self.menu.host().with_input(|input| input.type_character(character));
			self.frames(2);
		}
	}

	/// Frames of a menu that has a game behind it: the game takes a step with each.
	fn playing_frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held: HeldDirections::default(),
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=creation").expect("the chunk runs");
	}

	fn eval(
		&self,
		chunk: &str,
	) -> String {
		let values = self.menu.host().lua().eval(chunk, "=creation").expect("the chunk evaluates");
		values.into_iter().next().and_then(|value| value.as_text()).unwrap_or_default()
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
		}
	}

	/// The menu, the start of a new game and the screens' NEXT presses up to the main creation screen.
	fn to_the_main_creation_screen(&mut self) {
		self.frames(30);
		if std::env::var("PZR_CREATE_LOG").is_ok() {
			for line in self.menu.host().log_lines() {
				eprintln!("LOG {line}");
			}
		}
		if let Ok(file) = std::env::var("PZR_CREATE_BEFORE") {
			self.lua(&std::fs::read_to_string(file).expect("the file"));
		}
		self.lua(START_CHUNK);
		for _ in 0..30 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
			if self.eval(
				"local s = MainScreen.instance.charCreationMain return tostring(s and s:getIsVisible())",
			) == "true"
			{
				break;
			}
		}
		self.frames(30);
		assert_eq!(
			self.eval("return tostring(MainScreen.instance.charCreationMain:getIsVisible())"),
			"true",
			"the main creation screen shows"
		);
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
	static STARTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
	let number = STARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
	let cache = std::env::temp_dir().join(format!("pz-creation-{}-{number}", std::process::id()));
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
	game.to_the_main_creation_screen();
	Some(game)
}

#[test]
fn scratch_lua() {
	let Ok(file) = std::env::var("PZR_CREATE_LUA") else {
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	let chunk = std::fs::read_to_string(file).expect("the file");
	let before = game.menu.host().client().not_yet.calls();
	let values = game.menu.host().lua().eval(&chunk, "=scratch").expect("the chunk runs");
	for value in values {
		eprintln!("SCRATCH {:?}", value.as_text());
	}
	game.frames(30);
	for (label, count) in game.menu.host().client().not_yet.calls() {
		if count > before.get(&label).copied().unwrap_or(0) {
			eprintln!("MISSING {label} x{}", count - before.get(&label).copied().unwrap_or(0));
		}
	}
	for line in game.menu.callback_errors() {
		eprintln!("CALLBACK ERROR {line}");
	}
}

/// `PZR_CREATE_SHOT=FILE.png` writes the picture of the screen after `PZR_CREATE_LUA` ran (and a few frames), the way the window paints it.
#[test]
fn scratch_shot() {
	let Ok(file) = std::env::var("PZR_CREATE_SHOT") else {
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	if let Ok(chunk) = std::env::var("PZR_CREATE_LUA") {
		let chunk = std::fs::read_to_string(chunk).expect("the file");
		for value in game.menu.host().lua().eval(&chunk, "=shot").expect("the chunk runs") {
			eprintln!("SCRATCH {:?}", value.as_text());
		}
	}
	game.frames(60);
	if let Ok(clicks) = std::env::var("PZR_CREATE_CLICKS") {
		for point in clicks.split(';') {
			let (x, y) = point.split_once(',').expect("x,y");
			game.click((x.parse().expect("x"), y.parse().expect("y")));
			game.frames(40);
			for (id, state) in game.menu.host().client().model_previews.borrow().iter() {
				eprintln!("PREVIEW after click {point}: {id:?} zoom {} y {} x {} dir {}", state.zoom, state.y_offset, state.x_offset, state.direction);
			}
		}
	}
	let picture = game.painted(true).expect("a GPU picture");
	std::fs::write(&file, picture.to_png().expect("png bytes")).expect("the picture is written");
	eprintln!("SHOT {file}");
	for (id, state) in game.menu.host().client().model_previews.borrow().iter() {
		eprintln!("PREVIEW {id:?} {state:?}");
	}
	for line in game.menu.callback_errors() {
		eprintln!("CALLBACK ERROR {line}");
	}
}

/// The pickers that work: the gender box changes the description's sex and the hair box lists the install's styles and puts the chosen one on the description
/// (stock: 44 options for a woman, 8 voices; ours lists the hair styles, not yet the voices, the beard styles of a man, the names or the clothing pickers: QUESTIONS
/// section "The character creation screen in our client").
#[test]
fn the_gender_and_hair_pickers_change_the_description() {
	let Some(mut game) = started() else {
		return;
	};
	let seen = game.eval(
		"local s = MainScreen.instance.charCreationMain
		 local d = MainScreen.instance.desc
		 s.genderCombo.selected = 1 s.genderCombo.onChange(s.genderCombo.target, s.genderCombo)
		 local woman = d:isFemale()
		 local hair_options = #s.hairTypeCombo.options
		 s.hairTypeCombo.selected = 3 s.hairTypeCombo.onChange(s.hairTypeCombo.target, s.hairTypeCombo)
		 return tostring(woman) .. ' ' .. hair_options .. ' ' .. d:getHumanVisual():getHairModel()",
	);
	game.frames(5);
	let words: Vec<&str> = seen.split(' ').collect();
	assert_eq!(words[0], "true", "the gender box made a woman: {seen}");
	assert!(
		words[1].parse::<usize>().expect("a count") >= 40,
		"the hair box lists the install's styles: {seen}"
	);
	assert!(!words[2].is_empty(), "the chosen hair style is on the description: {seen}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The voices of the stock's voice box (measured: `W_create_screen.lua`, 8 options, listed by name).
const STOCK_VOICES: &str = "Bob|Casey-Jo|Chris|Hank|James|Janine|Kate|Maryanne";

/// The voice box lists the stock's eight voices and the beard box a man's ten beard styles (and a woman's has none).
#[test]
fn the_voice_box_lists_the_eight_voices_and_the_beard_box_the_beard_styles_of_a_man() {
	let Some(mut game) = started() else {
		return;
	};
	let seen = game.eval(
		"local s = MainScreen.instance.charCreationMain
		 local names = {}
		 for _, option in ipairs(s.voiceTypeCombo.options) do names[#names + 1] = option.text end
		 s.genderCombo.selected = 2 s.genderCombo.onChange(s.genderCombo.target, s.genderCombo)
		 return table.concat(names, '|') .. ' ' .. #s.beardTypeCombo.options",
	);
	let (voices, beards) = seen.rsplit_once(' ').expect("two answers");
	assert_eq!(voices, STOCK_VOICES);
	assert_eq!(beards, "10", "the beard box of a man: {seen}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The random button (the screen's own random character) gives every description a forename of its sex, a surname, a hair style, and a beard sometimes
/// for a man (measured on the stock: the sex alternates at random, a woman's beard model reads nil).
#[test]
fn the_random_button_names_the_character_and_draws_a_look() {
	let Some(mut game) = started() else {
		return;
	};
	let seen = game.eval(
		"local s = MainScreen.instance.charCreationMain
		 local d = MainScreen.instance.desc
		 local women, men, bearded, bald, unnamed, boxes_differ = 0, 0, 0, 0, 0, 0
		 for i = 1, 60 do
		   s:onRandomCharacter()
		   local hv = d:getHumanVisual()
		   if d:isFemale() then women = women + 1 else men = men + 1 end
		   if d:getForename() == nil or d:getForename() == '' or d:getSurname() == '' then unnamed = unnamed + 1 end
		   if s.forenameEntry:getText() ~= d:getForename() or s.surnameEntry:getText() ~= d:getSurname() then boxes_differ = boxes_differ + 1 end
		   if hv:getHairModel() == '' then bald = bald + 1 end
		   if not d:isFemale() and hv:getBeardModel() ~= nil and hv:getBeardModel() ~= '' then bearded = bearded + 1 end
		   if d:isFemale() and hv:getBeardModel() ~= nil then unnamed = unnamed + 1000 end
		 end
		 return women .. ' ' .. men .. ' ' .. bearded .. ' ' .. bald .. ' ' .. unnamed .. ' ' .. boxes_differ",
	);
	let numbers: Vec<u32> = seen.split(' ').map(|n| n.parse().expect("a count")).collect();
	assert!(numbers[0] >= 15 && numbers[1] >= 15, "the sex is random: {seen}");
	assert!(numbers[2] >= numbers[1] / 2, "most men have a beard style drawn: {seen}");
	assert_eq!(numbers[4], 0, "every character has a name, and a woman has no beard model: {seen}");
	assert_eq!(numbers[5], 0, "the name boxes show the name: {seen}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The first description of the screen is already a random named character, as the stock's is (CreateSurvivor draws the sex, name, hair and colour).
#[test]
fn the_screen_starts_with_a_named_random_character() {
	let Some(mut game) = started() else {
		return;
	};
	let seen = game.eval(
		"local d = MainScreen.instance.desc
		 return d:getForename() .. ' ' .. d:getSurname() .. ' ' .. d:getHumanVisual():getHairModel() .. ' ' .. d:getVoicePrefix()",
	);
	let words: Vec<&str> = seen.split(' ').collect();
	assert!(words.len() >= 4 && words.iter().all(|word| !word.is_empty()), "{seen}");
	assert_eq!(*words.last().expect("a voice"), "VoiceFemale");
}

/// The factory's name functions the screens call: `randomName` (of the description's sex), `getRandomForename` and `getRandomSurname`, each a name of the
/// lists the shipped Lua registered.
#[test]
fn the_factory_draws_names_of_the_sex_from_its_lists() {
	let Some(game) = started() else {
		return;
	};
	let seen = game.eval(
		"local d = MainScreen.instance.desc
		 d:setFemale(true) SurvivorFactory.randomName(d)
		 local woman = d:getForename()
		 d:setFemale(false) SurvivorFactory.randomName(d)
		 local man = d:getForename()
		 return woman .. ' ' .. man .. ' ' .. SurvivorFactory.getRandomForename(true) .. ' ' .. SurvivorFactory.getRandomSurname()",
	);
	assert!(seen.split(' ').all(|name| !name.is_empty()), "{seen}");
}

/// A name typed with real key presses reaches the description when the screen's NEXT button is pressed (the stock writes the boxes back there).
#[test]
fn a_name_typed_with_the_keys_reaches_the_description() {
	let Some(mut game) = started() else {
		return;
	};
	game.type_name(FORENAME_BOX, "Ada");
	game.type_name(SURNAME_BOX, "Quill");
	let boxes = game.eval(
		"local s = MainScreen.instance.charCreationMain return s.forenameEntry:getText() .. '/' .. s.surnameEntry:getText()",
	);
	assert_eq!(boxes, "Ada/Quill", "the keys typed into the boxes");
	game.lua(PRESS_NEXT_CHUNK);
	game.frames(5);
	let described = game.eval(
		"local d = MainScreen.instance.desc return d:getForename() .. '/' .. d:getSurname()",
	);
	assert_eq!(described, "Ada/Quill", "NEXT writes the boxes into the description");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The avatar's turn buttons, clicked with the pointer, turn the avatar by an eighth of a circle (measured on the stock: from south the left button goes to
/// south-west, then west, north-west and north; the right button goes back); the avatar's direction is read with `getDirection`.
#[test]
fn the_avatars_turn_buttons_turn_it() {
	let Some(mut game) = started() else {
		return;
	};
	let direction = |game: &Game| {
		game.eval("return MainScreen.instance.charCreationMain.avatarPanel.avatarPanel:getDirection():name()")
	};
	assert_eq!(direction(&game), "S");
	let mut left = Vec::new();
	for _ in 0..4 {
		game.click(TURN_LEFT_BUTTON);
		left.push(direction(&game));
	}
	assert_eq!(left, ["SW", "W", "NW", "N"]);
	for _ in 0..4 {
		game.click(TURN_RIGHT_BUTTON);
	}
	assert_eq!(direction(&game), "S");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The pointer turns the avatar (measured on the stock's creation screen, run `createdrag`): the left button held on it and moved sideways turns it a step of an
/// eighth of a circle for a long enough travel (to the right, south goes to south-east and east); one move turns at most one step; moving up and down, the right
/// button and a press outside the panel turn nothing; the direction stays after the button is released.
#[test]
fn dragging_the_avatar_with_the_pointer_turns_it() {
	let Some(mut game) = started() else {
		return;
	};
	let direction = |game: &Game| {
		game.eval("return MainScreen.instance.charCreationMain.avatarPanel.avatarPanel:getDirection():name()")
	};
	let centre = (630.0, 345.0);
	let drag = |game: &mut Game, button: usize, moves: &[(f32, f32)]| {
		game.menu.host().with_input(|input| input.move_pointer(centre.0, centre.1));
		game.frames(3);
		game.menu.host().with_input(|input| input.press_button(button));
		game.frames(3);
		for (dx, dy) in moves {
			game.menu.host().with_input(|input| input.move_pointer(centre.0 + dx, centre.1 + dy));
			game.frames(3);
		}
		game.menu.host().with_input(|input| input.release_button(button));
		game.frames(3);
	};
	assert_eq!(direction(&game), "S");
	drag(&mut game, LEFT_BUTTON, &[(20.0, 0.0), (40.0, 0.0)]);
	assert_eq!(direction(&game), "S", "a short drag turns nothing");
	drag(&mut game, LEFT_BUTTON, &[(100.0, 0.0), (200.0, 0.0)]);
	assert_eq!(direction(&game), "E", "a drag to the right turns south to south-east to east");
	game.frames(30);
	assert_eq!(direction(&game), "E", "the direction stays after the release");
	drag(&mut game, LEFT_BUTTON, &[(-100.0, 0.0), (-200.0, 0.0)]);
	assert_eq!(direction(&game), "S", "a drag to the left turns back");
	drag(&mut game, LEFT_BUTTON, &[(0.0, -150.0), (0.0, 150.0)]);
	assert_eq!(direction(&game), "S", "up and down turn nothing");
	drag(&mut game, 1, &[(100.0, 0.0), (200.0, 0.0)]);
	assert_eq!(direction(&game), "S", "the right button turns nothing");
	game.menu.host().with_input(|input| input.move_pointer(300.0, 500.0));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	for x in [450.0, 600.0, 700.0] {
		game.menu.host().with_input(|input| input.move_pointer(x, 345.0));
		game.frames(3);
	}
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(3);
	assert_eq!(direction(&game), "S", "a press outside the panel turns nothing");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The animation box of the avatar (Idle, Walk, Run) reports its event to the avatar, which moves to that state of its action group; Walk plays the walk clip.
#[test]
fn the_animation_box_moves_the_avatar_between_idle_walk_and_run() {
	let Some(mut game) = started() else {
		return;
	};
	let state = |game: &Game| {
		let previews = game.menu.host().client().model_previews.borrow();
		previews.values().next().expect("a preview").animation_state.clone()
	};
	assert_eq!(state(&game), "idle");
	for (selected, expected) in [(2, "walk"), (3, "run"), (1, "idle")] {
		game.lua(&format!(
			"local av = MainScreen.instance.charCreationMain.avatarPanel
			 av.animCombo.selected = {selected} av.animCombo.onChange(av.animCombo.target, av.animCombo)"
		));
		game.frames(5);
		assert_eq!(state(&game), expected);
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The clothing panel lists the wardrobe of each body location, and a choice puts the item on the description and re-dresses the avatar.
#[test]
fn a_clothing_choice_dresses_the_description() {
	let Some(mut game) = started() else {
		return;
	};
	let combos = game.eval(
		"local n = 0 for _, combo in pairs(MainScreen.instance.charCreationMain.clothingCombo) do if #combo.options > 1 then n = n + 1 end end return tostring(n)",
	);
	assert!(combos.parse::<u32>().expect("a count") >= 8, "the clothing combo boxes: {combos}");
	let worn = |game: &Game| {
		game.eval(
			"local item = MainScreen.instance.desc:getWornItem(ItemBodyLocation.PANTS) return item and item:getType() or 'none'",
		)
	};
	game.lua(
		"local s = MainScreen.instance.charCreationMain
		 local combo = s.clothingCombo.Pants
		 combo.selected = 3 s:onClothingComboSelected(combo, 'Pants')",
	);
	game.frames(5);
	let first = worn(&game);
	game.lua(
		"local s = MainScreen.instance.charCreationMain
		 local combo = s.clothingCombo.Pants
		 combo.selected = 4 s:onClothingComboSelected(combo, 'Pants')",
	);
	game.frames(5);
	let second = worn(&game);
	assert_ne!(first, second, "the choice of the pants box changes the worn pants");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The avatar draws the character in its panel through the 3D pass, and follows the pickers: a new hair style, the other sex and a clothing choice each
/// change the picture of the panel.
#[test]
fn the_avatar_is_drawn_and_follows_the_pickers() {
	let Some(mut game) = started() else {
		return;
	};
	game.frames(30);
	let (Some(plain), Some(drawn)) = (game.painted(false), game.painted(true)) else {
		eprintln!("skipped: no GPU");
		return;
	};
	let before = changed_in_rect(&plain, &drawn, AVATAR_RECT);
	assert!(before > 15_000, "the character fills the panel: {before} pixels differ from the panel without it");
	let mut last = drawn;
	for (what, chunk) in [
		(
			"the hair style",
			"local s = MainScreen.instance.charCreationMain
			 local combo = s.hairTypeCombo
			 combo.selected = (combo.selected % #combo.options) + 5 if combo.selected > #combo.options then combo.selected = 2 end
			 combo.onChange(combo.target, combo)",
		),
		(
			"the sex",
			"local s = MainScreen.instance.charCreationMain
			 local combo = s.genderCombo
			 combo.selected = 3 - combo.selected combo.onChange(combo.target, combo)",
		),
		(
			"the shirt",
			"local s = MainScreen.instance.charCreationMain
			 local combo = s.clothingCombo.Tshirt
			 combo.selected = combo.selected == 1 and 2 or 1
			 s:onClothingComboSelected(combo, 'Tshirt')",
		),
	] {
		game.lua(chunk);
		game.frames(10);
		let now = game.painted(true).expect("a GPU picture");
		let moved = changed_in_rect(&last, &now, AVATAR_RECT);
		assert!(moved > 300, "changing {what} changes the avatar: {moved} pixels");
		last = now;
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The pixels of a rectangle whose colour differs by more than a small step between two pictures.
fn changed_in_rect(
	a: &Picture,
	b: &Picture,
	rect: (u32, u32, u32, u32),
) -> usize {
	const STEP: i32 = 12;
	let (x0, y0, w, h) = rect;
	let mut count = 0;
	for y in y0..y0 + h {
		for x in x0..x0 + w {
			let at = ((y * a.width + x) * 4) as usize;
			if (0..3).any(|c| (i32::from(a.rgba[at + c]) - i32::from(b.rgba[at + c])).abs() > STEP) {
				count += 1;
			}
		}
	}
	count
}

/// Every item of the played character's inventory and of the containers it carries, as `name` lines.
const ITEM_NAMES: &str = "
local names = {}
local function walk(box)
  for i = 0, box:getItems():size() - 1 do
    local item = box:getItems():get(i)
    names[#names + 1] = item:getName()
    if item.getInventory and item:getInventory() and instanceof(item, 'InventoryContainer') then walk(item:getInventory()) end
  end
end
walk(getSpecificPlayer(0):getInventory())
return table.concat(names, '|')";

impl Game {
	/// Presses NEXT through the screens to the loading screen, waits for the build and clicks the prompt that enters the game.
	fn play_from_the_main_screen(&mut self) {
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		self.playing_frames(LOADING_FRAMES);
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.playing_frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.playing_frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.playing_frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}
}

/// The name typed on the creation screen reaches the played character: the key ring a new game starts with is called after it, and the identity card
/// carries it (measured on the stock: `Kurtis Goddard's Key Ring`, `ID Card: Kurtis Goddard`; spec/sim/player-creation.md PI4).
#[test]
fn the_typed_name_is_on_the_key_ring_and_the_identity_card_of_the_started_game() {
	let Some(mut game) = started() else {
		return;
	};
	game.type_name(FORENAME_BOX, "Ada");
	game.type_name(SURNAME_BOX, "Quill");
	game.play_from_the_main_screen();
	let names = game.eval(ITEM_NAMES);
	eprintln!("ITEMS {names}");
	assert!(names.contains("Ada Quill's Key Ring"), "the key ring is named after the character: {names}");
	assert!(names.contains("ID Card: Ada Quill"), "the identity card carries the name: {names}");
}

/// A game started with no name typed (the screen's own random name left as it is) names the key ring and the card after that name: the stock's description
/// is named from the start, so the key ring never reads "'s Key Ring".
#[test]
fn a_game_started_without_typing_a_name_carries_the_random_name() {
	let Some(mut game) = started() else {
		return;
	};
	let name = game.eval(
		"local d = MainScreen.instance.desc return d:getForename() .. ' ' .. d:getSurname()",
	);
	assert!(name.len() > 3 && !name.starts_with(' '), "the screen starts with a name: {name:?}");
	game.play_from_the_main_screen();
	let names = game.eval(ITEM_NAMES);
	assert!(names.contains(&format!("{name}'s Key Ring")), "the key ring carries {name}: {names}");
	assert!(names.contains(&format!("ID Card: {name}")), "the identity card carries {name}: {names}");
}

/// `PZR_INFO_SHOT=FILE.png` starts a game, runs `PZR_CREATE_LUA` in it and writes the picture of the interface, the way the window paints it.
#[test]
fn scratch_game_shot() {
	let Ok(file) = std::env::var("PZR_INFO_SHOT") else {
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.play_from_the_main_screen();
	game.playing_frames(120);
	if let Ok(chunk) = std::env::var("PZR_CREATE_LUA") {
		let chunk = std::fs::read_to_string(chunk).expect("the file");
		for value in game.menu.host().lua().eval(&chunk, "=shot").expect("the chunk runs") {
			eprintln!("SCRATCH {:?}", value.as_text());
		}
	}
	game.playing_frames(60);
	let picture = game.painted(true).expect("a GPU picture");
	std::fs::write(&file, picture.to_png().expect("png bytes")).expect("the picture is written");
	eprintln!("SHOT {file}");
	for (id, state) in game.menu.host().client().model_previews.borrow().iter() {
		eprintln!("PREVIEW {id:?} {state:?}");
	}
	for line in game.menu.callback_errors() {
		eprintln!("CALLBACK ERROR {line}");
	}
}

/// The character window's Info tab turns its avatar under a drag too (measured on the stock, run `infodrag2`: 80 pixels to the right turn south to south-east).
#[test]
fn dragging_the_avatar_of_the_character_window_turns_it() {
	let Some(mut game) = started() else {
		return;
	};
	game.play_from_the_main_screen();
	game.playing_frames(60);
	game.lua(
		"local w = getPlayerInfoPanel(0)
		 w:setVisible(true) w:addToUIManager() w:bringToTop()
		 PZR_AVATAR = w.panel.viewList[1].view.avatarPanel",
	);
	game.playing_frames(20);
	let place = game.eval(
		"return PZR_AVATAR:getAbsoluteX() + PZR_AVATAR:getWidth() / 2 .. ' ' .. PZR_AVATAR:getAbsoluteY() + PZR_AVATAR:getHeight() / 2",
	);
	let (x, y) = place.split_once(' ').expect("two numbers");
	let (x, y): (f32, f32) = (x.parse().expect("x"), y.parse().expect("y"));
	assert_eq!(game.eval("return PZR_AVATAR:getDirection():name()"), "S");
	game.menu.host().with_input(|input| input.move_pointer(x, y));
	game.playing_frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.playing_frames(3);
	game.menu.host().with_input(|input| input.move_pointer(x + 80.0, y));
	game.playing_frames(3);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.playing_frames(3);
	assert_eq!(game.eval("return PZR_AVATAR:getDirection():name()"), "SE");
}
