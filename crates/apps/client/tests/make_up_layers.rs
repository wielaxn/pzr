//! The order of the layers of the body texture around the make-up (spec render.models.materials.001 MM25): over the skin's dirt and blood, in the
//! order of the four locations, over the body visuals and under a damage item worn at the last location. The numbers are the mean difference, over
//! the texels the pictures share, of the colour channels (0 to 255) of the composed texture from a texture made of one of the layers alone; the
//! stock's own numbers (from frames) are in the notes of each test. The install is read at run time; without one the tests do nothing.

mod common;

use common::{assembly_of, install};
use pz_actors::looks::assembly::BodyPartMask;
use pz_client::play::player_look::look_of_assembly;
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::RgbaImage;
use pz_render_shared::character_model::compose::body_texture::union_of_part_masks;
use pz_render_shared::character_model::compose::picture_ops::FloatPicture;
use pz_render_shared::character_model::compose::{
	BloodAmount, BloodBodyPart, BodyTextureInputs, ComposerPictures, DEFAULT_MASKS_FOLDER,
	GarmentLayer, compose_body_texture, load_composer_pictures,
};

const CLOWN: &str = "Base.MakeUp_ClownFace1";
const FULL_FACE_EYES: &str = "Base.MakeUp_Crow";
const SHADOW: &str = "Base.MakeUp_EyesShadowBlue";
const LIPS: &str = "Base.MakeUp_LipsRed";
const MOUTH_DAMAGE: &str = "Base.ZedDmg_Mouth01";
const SKULL_DAMAGE: &str = "Base.ZedDmg_FaceSkullLeft";
const SKIN: &str = "media/textures/Body/FemaleBody01.png";
const CLOWN_PICTURE: &str = "media/textures/Body/MakeUp/makeup_0011_clown1.png";
/// A texel where the picture is strong.
const STRONG_ALPHA: f32 = 0.9;

fn texture_of(
	lua: &LuaHost,
	install: &std::path::Path,
	worn: &[&str],
	visuals: &[&str],
) -> RgbaImage {
	let assembly = assembly_of(lua, install, worn, visuals);
	look_of_assembly(assembly, install).expect("the look builds").look.body_texture.as_ref().clone()
}

/// The mean difference of the colour channels between two textures over the texels of the footprint.
fn mean_difference(
	first: &RgbaImage,
	second: &RgbaImage,
	footprint: &[usize],
) -> f64 {
	let mut total = 0.0;
	for texel in footprint {
		for channel in 0..3 {
			let at = texel * 4 + channel;
			total += f64::from(first.pixels[at].abs_diff(second.pixels[at]));
		}
	}
	total / (footprint.len() * 3) as f64
}

/// The texels where the first picture has alpha above the first limit and the second above the second (the pictures are named by the texture
/// name below `media/textures`).
fn shared_texels(
	pictures: &ComposerPictures,
	names: [&str; 2],
	limits: [f32; 2],
) -> Vec<usize> {
	let picture = |name: &str| {
		pictures.read_texture(&format!("media/textures/{name}.png")).expect("the picture")
	};
	let (first, second) = (picture(names[0]), picture(names[1]));
	(0..first.texels.len())
		.filter(|at| first.texels[*at][3] > limits[0] && second.texels[*at][3] > limits[1])
		.collect()
}

#[test]
fn the_lips_are_over_a_full_face_and_the_full_face_under_them() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let pictures = load_composer_pictures(&install).unwrap();
	let both = texture_of(&lua, &install, &[CLOWN, LIPS], &[]);
	let lips = texture_of(&lua, &install, &[LIPS], &[]);
	let clown = texture_of(&lua, &install, &[CLOWN], &[]);
	let overlap = shared_texels(
		&pictures,
		["Body/MakeUp/makeup_0011_clown1", "Body/MakeUp/makeup_0015_lipstickred"],
		[STRONG_ALPHA; 2],
	);
	assert!(!overlap.is_empty(), "the lips lie on the face picture");
	// stock, 74 pixels: error of the model "lips over the face" 9 levels against 59 for the face alone
	let from_lips = mean_difference(&both, &lips, &overlap);
	let from_clown = mean_difference(&both, &clown, &overlap);
	println!("lips over the face: {from_lips:.1} from the lips, {from_clown:.1} from the face");
	assert!(from_lips < 10.0 && from_clown > 40.0, "{from_lips} against {from_clown}");
	// eyes over a full face, eye shadow over the eyes: the later location on top
	let eyes = texture_of(&lua, &install, &[CLOWN, FULL_FACE_EYES], &[]);
	let eyes_alone = texture_of(&lua, &install, &[FULL_FACE_EYES], &[]);
	let shared = shared_texels(
		&pictures,
		["Body/MakeUp/makeup_0011_clown1", "Body/MakeUp/makeup_0001_crow"],
		[STRONG_ALPHA; 2],
	);
	assert!(mean_difference(&eyes, &eyes_alone, &shared) < mean_difference(&eyes, &clown, &shared));
	let shadow_over = texture_of(&lua, &install, &[FULL_FACE_EYES, SHADOW], &[]);
	let shadow_alone = texture_of(&lua, &install, &[SHADOW], &[]);
	let shared = shared_texels(
		&pictures,
		["Body/MakeUp/makeup_0001_crow", "Body/MakeUp/makeup_0015_eyeshadowblue"],
		[STRONG_ALPHA; 2],
	);
	assert!(
		mean_difference(&shadow_over, &shadow_alone, &shared)
			< mean_difference(&shadow_over, &eyes_alone, &shared)
	);
}

/// The texture of the clown face drawn over the head's skin with `blood` and `dirt` on it, by the composer's own steps.
fn clown_over_stained_head(
	pictures: &mut ComposerPictures,
	blood: f32,
	dirt: f32,
	with_clown: bool,
) -> RgbaImage {
	let skin = pictures.read_texture(SKIN).unwrap();
	let size = (skin.width, skin.height);
	let visible = union_of_part_masks(
		&mut pictures.parts,
		DEFAULT_MASKS_FOLDER,
		&BodyPartMask::default().visible_pictures(),
		size,
	);
	let clown: FloatPicture = pictures.read_texture(CLOWN_PICTURE).unwrap();
	let garments = [GarmentLayer {
		picture: clown,
		tint: [1.0; 3],
		hue: 0.0,
		covers: None,
	}];
	let amounts = [BloodAmount {
		part: BloodBodyPart::Head,
		dirt,
		blood,
	}];
	let inputs = BodyTextureInputs {
		skin: &skin,
		amounts: &amounts,
		visible: &visible,
		garments: if with_clown {
			&garments
		} else {
			&[]
		},
	};
	compose_body_texture(pictures, &inputs).to_rgba8()
}

#[test]
fn the_make_up_is_over_the_dirt_and_the_blood_of_the_head() {
	let Some(install) = install() else {
		return;
	};
	let mut pictures = load_composer_pictures(&install).unwrap();
	let clown: FloatPicture = pictures.read_texture(CLOWN_PICTURE).unwrap();
	let strong: Vec<usize> =
		(0..clown.texels.len()).filter(|at| clown.texels[*at][3] > STRONG_ALPHA).collect();
	let picture_alone = clown_over_stained_head(&mut pictures, 0.0, 0.0, true);
	// stock: blood 1.0 and dirt 1.0, the frame against the picture alone 15.5 and 12.5, the stained head alone against it 37.0 and 42.7
	for (blood, dirt, name) in [(1.0, 0.0, "blood"), (0.0, 1.0, "dirt")] {
		let stained = clown_over_stained_head(&mut pictures, blood, dirt, true);
		let stained_head = clown_over_stained_head(&mut pictures, blood, dirt, false);
		let over = mean_difference(&stained, &picture_alone, &strong);
		let head_only = mean_difference(&stained_head, &picture_alone, &strong);
		println!(
			"clown over {name}: {over:.1} from the picture alone, {head_only:.1} stained head alone"
		);
		assert!(over < 20.0 && head_only > 35.0, "{name}: {over} against {head_only}");
	}
}

#[test]
fn a_body_visual_is_under_the_make_up_and_a_worn_damage_item_over_it() {
	let Some(install) = install() else {
		return;
	};
	let lua = LuaHost::boot(&install, None).expect("the install boots");
	let pictures = load_composer_pictures(&install).unwrap();
	let damage_name = |item: &str| {
		let assembly = assembly_of(&lua, &install, &[item], &[]);
		assembly.texture_layers[0].texture.clone().expect("the damage picture")
	};
	let mouth = damage_name(MOUTH_DAMAGE);
	let skull = damage_name(SKULL_DAMAGE);
	let cases = [
		(MOUTH_DAMAGE, &mouth, LIPS, "Body/MakeUp/makeup_0015_lipstickred"),
		(MOUTH_DAMAGE, &mouth, CLOWN, "Body/MakeUp/makeup_0011_clown1"),
		(SKULL_DAMAGE, &skull, CLOWN, "Body/MakeUp/makeup_0011_clown1"),
	];
	for (damage, damage_picture, make_up, make_up_picture) in cases {
		let overlap =
			shared_texels(&pictures, [damage_picture, make_up_picture], [0.0, STRONG_ALPHA]);
		assert!(!overlap.is_empty(), "{damage} and {make_up} share texels");
		let make_up_alone = texture_of(&lua, &install, &[make_up], &[]);
		let damage_alone = texture_of(&lua, &install, &[], &[damage]);
		// as a body visual the damage is under the make-up: the result is nearer the make-up alone (stock 18.8 and 21.3 against 29.9 and 62.7)
		let under = texture_of(&lua, &install, &[make_up], &[damage]);
		let (from_make_up, from_damage) = (
			mean_difference(&under, &make_up_alone, &overlap),
			mean_difference(&under, &damage_alone, &overlap),
		);
		assert!(
			from_make_up < from_damage,
			"{damage} under {make_up}: {from_make_up} {from_damage}"
		);
		// worn at the damage location the damage is over the make-up: nearer the damage alone (stock 14.4 and 24.8 against 36.7 and 71.1)
		let worn_alone = texture_of(&lua, &install, &[damage], &[]);
		let over = texture_of(&lua, &install, &[make_up, damage], &[]);
		let (from_damage, from_make_up) = (
			mean_difference(&over, &worn_alone, &overlap),
			mean_difference(&over, &make_up_alone, &overlap),
		);
		assert!(
			from_damage < from_make_up,
			"{damage} over {make_up}: {from_damage} {from_make_up}"
		);
		println!(
			"{damage} with {make_up}: as a visual {:.1} from the make-up and {:.1} from the damage; worn {:.1} from the damage and {:.1} from the make-up",
			mean_difference(&under, &make_up_alone, &overlap),
			mean_difference(&under, &damage_alone, &overlap),
			from_damage,
			from_make_up
		);
	}
}
