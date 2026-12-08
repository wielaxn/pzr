//! Make-up on the single-player character: the names of the shipped table, the layers it adds to the body texture and the parts it is drawn
//! through (spec render.models.materials.001 MM19 to MM30). The install is read at run time; without one the tests do nothing.

use pz_actors::looks::assembly::{BodyPart, LayerCoverage};
use pz_client::play::look_choice::LookChoice;
use pz_client::play::player_look::{PlayerLook, build_player_look, look_of_assembly};
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::compose::{DEFAULT_MASKS_FOLDER, load_composer_pictures};

mod common;

use common::{assembly_of, install};

const LIPS_RED: &str = "MakeUp_LipsRed";
const LIPS_LOCATION: &str = "base:makeup_lips";
/// The texels of the lips picture, as the spec lists them: x 124 to 131, y 45 to 48.
const LIPS_BOX: (u32, u32, u32, u32) = (124, 45, 131, 48);
const SKIN_SIZE: u32 = 256;

fn make_up_choice(names: &[&str]) -> LookChoice {
	LookChoice {
		outfit: None,
		make_up: names.iter().map(|name| (*name).to_owned()).collect(),
		hair_style: Some("Bald".to_owned()),
		female: true,
	}
}

fn layer_items(look: &PlayerLook) -> Vec<(&str, &str)> {
	let layers = &look.assembly.texture_layers;
	layers.iter().map(|layer| (layer.item_name.as_str(), layer.location.as_str())).collect()
}

#[test]
fn a_make_up_name_puts_the_item_on_at_its_body_location_and_two_at_one_location_leave_the_last() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let lips = build_player_look(&lua, &install, &make_up_choice(&["LipsRed"])).unwrap();
	assert_eq!(layer_items(&lips), [(LIPS_RED, LIPS_LOCATION)]);
	assert!(lips.assembly.meshes.is_empty(), "a bald head and no clothes: no mesh");
	let two = build_player_look(&lua, &install, &make_up_choice(&["LipsRed", "LipsBlue"])).unwrap();
	assert_eq!(layer_items(&two), [("MakeUp_LipsBlue", LIPS_LOCATION)]);
	let all = build_player_look(
		&lua,
		&install,
		&make_up_choice(&["LipsRed", "FullFaceClown1", "EyesCrow", "EyeShadowBlue"]),
	)
	.unwrap();
	assert_eq!(all.assembly.texture_layers.len(), 4);
}

#[test]
fn an_unknown_make_up_or_hair_style_is_an_error_that_lists_what_exists() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let make_up = build_player_look(&lua, &install, &make_up_choice(&["NoSuchMakeUp"]));
	let why = make_up.err().expect("an error");
	assert!(why.contains("NoSuchMakeUp") && why.contains("LipsRed, "), "{why}");
	let mut hair = make_up_choice(&[]);
	hair.hair_style = Some("NoSuchHair".to_owned());
	let why = build_player_look(&lua, &install, &hair).err().expect("an error");
	assert!(why.contains("NoSuchHair") && why.contains("Bald"), "{why}");
}

#[test]
fn the_table_has_27_make_up_items_and_every_picture_lies_inside_the_head_mask() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let definitions = lua.make_up_definitions();
	assert_eq!(definitions.len(), 27);
	let mut pictures = load_composer_pictures(&install).unwrap();
	let head = pictures.parts.part_mask(DEFAULT_MASKS_FOLDER, "Head").expect("the head mask").clone();
	for definition in &definitions {
		let look = build_player_look(&lua, &install, &make_up_choice(&[&definition.name])).unwrap();
		let [layer] = &look.assembly.texture_layers[..] else {
			panic!("{}: one layer", definition.name);
		};
		let name = layer.texture.as_deref().expect("a picture");
		let picture = pictures.read_texture(&format!("media/textures/{name}.png")).unwrap();
		let outside = picture
			.texels
			.iter()
			.zip(&head.alpha)
			.filter(|(texel, mask)| texel[3] > 0.0 && **mask == 0.0)
			.count();
		assert_eq!(outside, 0, "{}: texels outside the head mask", definition.name);
	}
}

fn texels_changed(
	first: &PlayerLook,
	second: &PlayerLook,
) -> Vec<(u32, u32)> {
	let (a, b) = (&first.look.body_texture, &second.look.body_texture);
	assert_eq!((a.width, a.height), (SKIN_SIZE, SKIN_SIZE));
	(0..SKIN_SIZE * SKIN_SIZE)
		.filter(|at| {
			let range = (*at as usize * 4)..(*at as usize * 4 + 4);
			let (first, second) = (&a.pixels[range.clone()], &b.pixels[range]);
			let seen = first[3] > 0 || second[3] > 0;
			seen && first != second
		})
		.map(|at| (at % SKIN_SIZE, at / SKIN_SIZE))
		.collect()
}

fn look_of(
	assembly: pz_actors::looks::assembly::CharacterAssembly,
	install: &std::path::Path,
) -> PlayerLook {
	look_of_assembly(assembly, install).expect("the look builds")
}

#[test]
fn the_lips_change_only_the_texels_of_their_picture_in_the_body_texture() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let bare = look_of(assembly_of(&lua, &install, &[], &[]), &install);
	let lips = look_of(assembly_of(&lua, &install, &["Base.MakeUp_LipsRed"], &[]), &install);
	let changed = texels_changed(&bare, &lips);
	// the picture has 29 texels with alpha; a texel whose alpha is tiny may round to no change
	assert!((20..=29).contains(&changed.len()), "{} texels", changed.len());
	let (x0, y0, x1, y1) = LIPS_BOX;
	assert!(changed.iter().all(|(x, y)| (x0..=x1).contains(x) && (y0..=y1).contains(y)));
}

#[test]
fn something_worn_after_the_make_up_that_hides_the_head_removes_it_and_one_that_hides_legs_does_not()
 {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let texture = |items: &[&str]| look_of(assembly_of(&lua, &install, items, &[]), &install);
	let suit_alone = texture(&["Base.HazmatSuit"]);
	let suit_and_lips = texture(&["Base.MakeUp_LipsRed", "Base.HazmatSuit"]);
	assert!(texels_changed(&suit_alone, &suit_and_lips).is_empty(), "the suit hides the head part");
	let assembly = assembly_of(&lua, &install, &["Base.MakeUp_LipsRed", "Base.HazmatSuit"], &[]);
	let [layer] = &assembly.texture_layers[..] else {
		panic!("one layer");
	};
	assert!(matches!(
		&layer.coverage,
		LayerCoverage::Through { visible, .. } if !visible.is_visible(BodyPart::Head)
	));
	let trousers_alone = texture(&["Base.Trousers_Black"]);
	let trousers_and_lips = texture(&["Base.MakeUp_LipsRed", "Base.Trousers_Black"]);
	assert!(!texels_changed(&trousers_alone, &trousers_and_lips).is_empty());
	let bare = texture(&[]);
	let lips = texture(&["Base.MakeUp_LipsRed"]);
	assert_eq!(
		texels_changed(&trousers_alone, &trousers_and_lips),
		texels_changed(&bare, &lips),
		"the legs do not touch the make-up"
	);
}
