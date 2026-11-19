//! The two layers of settings: the stock's options (`pz-options`) and the engine's own registry. The stock's key bindings are keys of
//! the command line only, and the list prints the two apart.

use pz_engine_settings::{engine_registry, list_settings_text};
use pz_options::{OptionFiles, load_options, parse_option_overrides};

#[test]
fn the_stock_bindings_are_keys_of_the_command_line_only() {
	let registry = engine_registry();
	for stock in registry.stock_keys() {
		assert!(
			registry.keys().iter().all(|key| key.action != stock.action),
			"{} is declared as ours and as the stock's",
			stock.action
		);
	}
	let overrides = ["key.crouch=X".to_owned()];
	let keys =
		pz_settings::load_keys(&registry, None, &overrides).expect("a stock binding for one run");
	assert_eq!(keys["crouch"], ["X"]);
	let file = "[keys]\ncrouch = \"X\"\n";
	assert!(pz_settings::load_keys(&registry, Some(file), &[] as &[&str]).is_err());
}

#[test]
fn the_list_has_the_stock_section_and_the_engine_section_apart() {
	let overrides = parse_option_overrides(&["option.toggleToRun=true"]).expect("pairs");
	let stock = load_options(&OptionFiles::NONE, &overrides).expect("options");
	let text = list_settings_text(&stock).expect("the list");
	let engine_start = text.find("Engine settings (ours").expect("the engine heading");
	let (stock_part, engine_part) = text.split_at(engine_start);
	assert!(
		stock_part.contains("toggleToRun  true  (not the default)")
			&& stock_part.contains("dblTapJogToSprint")
	);
	assert!(
		stock_part.contains("Stock options, options.ini:")
			&& stock_part.contains("servertest_SandboxVars.lua")
	);
	assert!(
		!stock_part.contains("toggle-to-sneak"),
		"an engine setting is not in the stock section"
	);
	assert!(engine_part.contains("toggle-to-sneak") && engine_part.contains("extra-3d-character"));
	assert!(
		!engine_part.lines().any(|line| line.trim_start().starts_with("toggleToRun ")),
		"a stock option is not a row of the engine section"
	);
}

#[test]
fn the_intro_wait_switch_is_listed_and_follows_the_profiles() {
	let registry = engine_registry();
	let value = |profile: &str| {
		let pairs = [format!("profile={profile}")];
		pz_settings::load(&registry, None, &pairs)
			.expect("settings")
			.value("skip-new-game-intro-wait")
	};
	assert_eq!(
		[value("faithful"), value("faithful-cosmetic"), value("clean")],
		[Some(false), Some(true), Some(true)]
	);
	let overrides = parse_option_overrides(&[] as &[&str]).expect("no pairs");
	let stock = load_options(&OptionFiles::NONE, &overrides).expect("options");
	assert!(list_settings_text(&stock).expect("the list").contains("skip-new-game-intro-wait"));
}
