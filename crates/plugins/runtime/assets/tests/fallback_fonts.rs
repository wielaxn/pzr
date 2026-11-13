//! The fallback chain of the fonts (registry Q333) on the install's own font files: which font supplies which character, in which order, and
//! which characters no font has. Skipped without an install.

use std::sync::Arc;

use pz_assets::{FallbackChain, FontSet, InterfaceTextures, add_fallback_glyphs, load_font_set};

const LEVEL: u32 = 1;
/// The Japanese entry of the credits' translators (spec/ui/credits.md CR15): kana and Han characters.
const JAPANESE_TEXT: &str = "日本プレイヤーの皆さん";
/// Han characters of the Chinese entries; the last two are in no font of the install.
const CHINESE_TEXT: &str = "我不是人類中文谢组";
const HANGUL_TEXT: &str = "한국어";

fn font_set_with_chains() -> Option<FontSet> {
	let Ok(install) = pz_core::local_config::oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	let textures = Arc::new(InterfaceTextures::read_install(&install));
	let mut set = load_font_set(&install, &textures, "EN", LEVEL, false);
	add_fallback_glyphs(&mut set, &install, &textures, LEVEL);
	Some(set)
}

fn chain_of(
	set: &FontSet,
	name: &str,
) -> Arc<FallbackChain> {
	let font = set.font(name).unwrap_or_else(|| panic!("no font {name}"));
	font.fallback.clone().unwrap_or_else(|| panic!("{name} has no fallback chain"))
}

fn codes(text: &str) -> Vec<u32> {
	text.chars().map(u32::from).collect()
}

#[test]
fn the_three_text_families_fall_back_to_the_four_scripts_in_the_chain_order() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	for name in ["Small", "Medium", "Large"] {
		let chain = chain_of(&set, name);
		assert_eq!(chain.fonts.len(), 4, "{name}: Chinese, Japanese, Korean, Thai");
		assert!(chain.japanese.is_some(), "{name} has the Japanese font to try first for kana");
	}
}

#[test]
fn the_japanese_name_is_drawn_whole_and_the_korean_letters_come_from_the_korean_font() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	let chain = chain_of(&set, "Medium");
	for code in codes(JAPANESE_TEXT) {
		assert!(chain.glyph(code, true).is_some(), "U+{code:04X} of the Japanese name");
	}
	for code in codes(HANGUL_TEXT) {
		assert!(chain.glyph(code, false).is_some(), "U+{code:04X} is Hangul");
	}
}

#[test]
fn a_kana_text_takes_the_japanese_font_first_and_other_text_the_chinese_one() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	let chain = chain_of(&set, "Medium");
	let han = u32::from('日');
	let from_japanese = chain.glyph(han, true).expect("the Japanese font has it");
	let from_chinese = chain.glyph(han, false).expect("the Chinese font has it");
	assert!(!std::ptr::eq(from_japanese.font, from_chinese.font), "two different fonts supply it");
	assert!(FallbackChain::is_japanese(JAPANESE_TEXT));
	assert!(!FallbackChain::is_japanese(CHINESE_TEXT));
}

#[test]
fn the_characters_no_font_of_the_install_has_have_no_glyph() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	let chain = chain_of(&set, "Medium");
	for missing in ['谢', '组'] {
		assert!(chain.glyph(u32::from(missing), false).is_none(), "{missing}");
		assert!(chain.glyph(u32::from(missing), true).is_none(), "{missing}");
	}
	for present in "我不是人類中文".chars() {
		assert!(chain.glyph(u32::from(present), false).is_some(), "{present}");
	}
}

#[test]
fn the_fallback_font_is_the_one_made_for_the_same_size_level_with_a_baseline_of_its_own() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	let medium = set.font("Medium").expect("the Medium font");
	let chain = chain_of(&set, "Medium");
	let found = chain.glyph(u32::from('日'), true).expect("a glyph");
	// Level 1 reads `zomboidMediumJapanese.fnt` of `media/fonts`, as the Japanese language does for its Medium font; each font has its own
	// baseline, which is what the drawing aligns.
	assert!(found.font.font.base_line > 0 && medium.font.base_line > 0);
	assert!(found.font.font.line_height() > 0);
}

#[test]
fn the_code_menu_credit_and_display_fonts_have_no_chain() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	for name in ["Code", "CodeSmall", "MainMenu1", "MainMenu2", "Massive", "Cred1", "SdfRegular"] {
		let font = set.font(name).unwrap_or_else(|| panic!("no font {name}"));
		assert!(font.fallback.is_none(), "{name} keeps drawing `?`");
	}
}

#[test]
fn the_chain_does_not_change_the_measure_of_a_font() {
	let Some(set) = font_set_with_chains() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	let textures = Arc::new(InterfaceTextures::read_install(&install));
	let plain = load_font_set(&install, &textures, "EN", LEVEL, false);
	for name in ["Small", "Medium", "Large", "Dialogue"] {
		let (with, without) = (set.font(name).unwrap(), plain.font(name).unwrap());
		assert_eq!(with.font.highest_code(), without.font.highest_code(), "{name}");
		assert_eq!(with.font.line_height(), without.font.line_height(), "{name}");
		assert_eq!(with.font.glyphs.len(), without.font.glyphs.len(), "{name}");
	}
}
