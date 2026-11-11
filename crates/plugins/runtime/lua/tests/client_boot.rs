//! The client role boots the real install's shared and client Lua to the main menu, headless (interface step U0; harness `ui_boot_main_menu`).
//! Needs the install named in `.local/config.toml` and the API list (`.local/lua-api/surface.txt`); without them the test says so and passes.
//! The numbers are the stock's: spec/ui/boot-and-flow.md B1 to B6 (the order of the events), events.md E1 (270 names at the menu), the recorded
//! stock run of the menu tree (`tests/oracle/ui/probes/U0_menu_tree.lua`: MainScreen has 20 children) and the stock client log (10 failed requires).

use pz_lua::Value;
use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost, TermsScreen};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_ui::ElementId;

/// The events the stock fires before the main menu is idle, in the order their listeners finish (census `evseq`).
const BOOT_EVENTS: [&str; 8] = [
	"OnLoadSoundBanks",
	"OnGameBoot",
	"OnResolutionChange",
	"OnGameStateEnter",
	"OnChallengeQuery",
	"OnCreateSurvivor",
	"OnCreateLivingCharacter",
	"OnMainMenuEnter",
];
/// The `require` calls of the Lua load that find nothing in the stock client (its log shows ten warnings).
const FAILED_REQUIRES: usize = 10;
/// The names of the `Events` table at the main menu.
const EVENT_NAMES_AT_MENU: f64 = 270.0;
/// The children of the main screen element in the stock.
const MAIN_SCREEN_CHILDREN: usize = 20;
/// The file a listener error may come from until the character creation bridge exists (interface step U6): its profession list needs the
/// profession definitions of the install.
const WAITS_FOR_CREATION_BRIDGE: &str = "CharacterCreationProfession.lua";

fn booted() -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST} (tools/gen_lua_api)");
		return None;
	}
	Some(LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots"))
}

fn lua_number(
	host: &LuaHost,
	chunk: &str,
) -> f64 {
	host.lua().eval(chunk, "=check").expect("the chunk runs")[0].as_number().expect("a number")
}

#[test]
fn the_client_boots_to_the_main_menu_with_the_events_in_order() {
	let Some(host) = booted() else {
		return;
	};
	let report = host.report();
	assert!(report.files.len() > 1000, "{} files ran", report.files.len());
	assert_eq!(report.failed(), 0, "{}", report.summary());
	assert_eq!(report.missing_modules.len(), FAILED_REQUIRES, "{:?}", report.missing_modules);
	assert_eq!(report.fired_events, BOOT_EVENTS);
	assert_eq!(report.terms_screen, TermsScreen::Exited);
	assert!(report.placeholder_calls.is_empty(), "{:?}", report.placeholder_calls);
	assert_eq!(
		lua_number(&host, "local n = 0 for _ in pairs(Events) do n = n + 1 end return n"),
		EVENT_NAMES_AT_MENU
	);
}

#[test]
fn the_listeners_raise_nothing_but_the_profession_list_of_the_creation_screens() {
	let Some(host) = booted() else {
		return;
	};
	for error in &host.report().event_errors {
		assert!(
			error.stack.contains(WAITS_FOR_CREATION_BRIDGE),
			"{} raised {}\n{}",
			error.event,
			error.message,
			error.stack
		);
	}
}

#[test]
fn the_main_screen_object_exists_with_the_children_the_stock_has() {
	let Some(host) = booted() else {
		return;
	};
	let screen = host
		.lua()
		.eval("return MainScreen.instance.javaObject", "=screen")
		.expect("the screen is made");
	let Some(Value::Object(object)) = screen.first() else {
		panic!("MainScreen.instance has no element");
	};
	let tree = host.client().tree.borrow();
	let element = tree.get(ElementId(object.bits.raw as u32)).expect("the element is in the tree");
	assert_eq!(element.children.len(), MAIN_SCREEN_CHILDREN);
	assert!(tree.element_count() > 600, "{} elements", tree.element_count());
}
