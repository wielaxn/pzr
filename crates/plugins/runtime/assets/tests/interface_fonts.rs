//! The font set read from the install: the English fonts at size level 1 have the line heights of spec/ui/fonts-and-text.md F3, and every page
//! of a font is a picture of the install.

use pz_assets::{InterfaceTextures, load_font_set};

#[test]
fn the_english_fonts_have_the_line_heights_of_the_spec() {
	let Ok(install) = pz_core::local_config::oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	let textures = InterfaceTextures::read_install(&install);
	let fonts = load_font_set(&install, &textures, "EN", 1, false);
	// spec/ui/fonts-and-text.md F3, level 1 (measured with the oracle).
	let expected = [
		("Small", 16),
		("Medium", 23),
		("Large", 26),
		("Massive", 45),
		("MainMenu1", 45),
		("MainMenu2", 23),
		("Cred1", 24),
		("Cred2", 32),
		("Code", 16),
		("CodeSmall", 15),
		("Dialogue", 20),
		("Intro", 37),
		("Handwritten", 40),
		("SdfRegular", 48),
		("SdfRobertoSans", 76),
	];
	for (name, height) in expected {
		let font = fonts.font(name).unwrap_or_else(|| panic!("no font {name}"));
		assert_eq!(font.font.line_height(), height, "line height of {name}");
		assert!(
			font.pages.iter().all(Option::is_some),
			"a page of {name} is not a picture of the install"
		);
	}
	let small = fonts.font("Small").expect("the default font");
	for alias in ["NewSmall", "DebugConsole", "MediumNew", "AutoNormLarge"] {
		let font = fonts.font(alias).unwrap_or_else(|| panic!("no font {alias}"));
		assert_eq!(font.font.line_height(), small.font.line_height(), "{alias} is the Small font");
	}
}

#[test]
fn a_pack_texture_and_a_loose_picture_load_their_pixels() {
	let Ok(install) = pz_core::local_config::oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	let textures = InterfaceTextures::read_install(&install);
	// spec/ui/textures.md X6 and X11: a pack sub-texture of 1 by 5 and its page.
	let box_top = textures.resolve("media/ui/Box_Top.png").expect("Box_Top is a pack texture");
	assert_eq!((box_top.size.width, box_top.size.height), (1, 5));
	let page = textures.load_picture(box_top.region.picture).expect("the pack page decodes");
	assert!(box_top.region.x + box_top.region.width <= page.width as i32);
	assert!(box_top.region.y + box_top.region.height <= page.height as i32);
	// A loose picture (X1 step 7): the file's own size, offsets 0.
	let loose =
		textures.resolve("media/textures/Foraging/eyeconOff_Shade.png").expect("a loose picture");
	let image = textures.load_picture(loose.region.picture).expect("the picture decodes");
	assert_eq!((image.width as i32, image.height as i32), (loose.size.width, loose.size.height));
}
