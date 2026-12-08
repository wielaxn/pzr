//! The meshes of what the hands hold, from the install's own model scripts and clothing files (spec held-items HI8 to HI10; ledger
//! `render.held.models.001`, `render.held.placement.001`): the model, texture and scale of a weapon, the attachments of its bone's name and the body's, and the
//! stand-in clothing mesh of a bag. Skipped when no install is configured.

use pz_actors::logic::held_hands::{HandDrawState, HandsHeld, held_draws};
use pz_actors::looks::assembly::{HeldCarrier, HeldMesh, held_meshes};
use pz_actors::looks::install_world::AppearanceWorld;
use pz_actors::looks::dressing::locations::BodyLocations;
use pz_actors::looks::dressing::worn::WornItems;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};

fn meshes_of(
	world: &AppearanceWorld,
	scripts: &ItemEnvironment,
	primary: Option<&str>,
	secondary: Option<&str>,
) -> Vec<HeldMesh> {
	let mut items = ItemStore::default();
	let inventory = items.add_character_inventory();
	let primary = primary.map(|name| scripts.make_item(&mut items, name).expect("a script"));
	let secondary = match secondary {
		Some("same") => primary,
		Some(name) => Some(scripts.make_item(&mut items, name).expect("a script")),
		None => None,
	};
	items.set_hand(inventory, Hand::Primary, primary);
	items.set_hand(inventory, Hand::Secondary, secondary);
	let held = HandsHeld::of_inventory(&items, inventory);
	let draws = held_draws(&items, held, &HandDrawState::default());
	held_meshes(&world.data, &world.models, false, &draws)
}

fn setup() -> Option<(AppearanceWorld, ItemEnvironment)> {
	let install = pz_probe_kit::config::oracle_install().ok()?;
	Some((
		AppearanceWorld::load(&install).expect("the appearance files"),
		ItemEnvironment::load_install(&install).expect("the item scripts"),
	))
}

#[test]
fn a_bat_is_its_mesh_on_the_primary_prop_bone_with_the_body_attachment_of_the_bone() {
	let Some((world, scripts)) = setup() else {
		return;
	};
	let meshes = meshes_of(&world, &scripts, Some("Base.BaseballBat"), Some("same"));
	assert_eq!(meshes.len(), 1);
	let bat = &meshes[0];
	assert_eq!(bat.model, "weapons/2handed/baseballbat");
	assert_eq!(bat.texture.as_deref(), Some("weapons/2handed/Baseballbat"));
	let HeldCarrier::OnBone {
		bone,
		model_scale,
		item_attachment,
		body_attachment,
	} = &bat.carrier
	else {
		panic!("a bone carrier");
	};
	assert_eq!(bone, "Bip01_Prop1");
	assert_eq!(*model_scale, 1.0);
	assert!(item_attachment.is_none(), "the bat's script has an attachment of the second prop bone only");
	assert_eq!(body_attachment.expect("the body's attachment of the bone").offset, [0.0; 3]);
}

#[test]
fn a_weapon_in_the_secondary_hand_uses_the_secondary_bone_and_its_attachment_of_that_name() {
	let Some((world, scripts)) = setup() else {
		return;
	};
	let meshes = meshes_of(&world, &scripts, None, Some("Base.BaseballBat"));
	let HeldCarrier::OnBone {
		bone,
		item_attachment,
		body_attachment,
		..
	} = &meshes[0].carrier
	else {
		panic!("a bone carrier");
	};
	assert_eq!(bone, "Bip01_Prop2");
	assert_eq!(item_attachment.expect("the bat's second-hand attachment").offset, [-0.0067, -0.0091, -0.0022]);
	assert_eq!(body_attachment.expect("the body's second-hand attachment").offset, [-0.0032, 0.0, 0.0]);
}

#[test]
fn a_bag_in_the_hand_is_its_skinned_stand_in_with_a_picture() {
	let Some((world, scripts)) = setup() else {
		return;
	};
	let meshes = meshes_of(&world, &scripts, Some("Base.Bag_DuffelBag"), None);
	assert_eq!(meshes.len(), 1);
	assert!(meshes[0].model.ends_with("skinned/backpacks/duffelbag_rhand.x"), "{}", meshes[0].model);
	assert!(meshes[0].texture.is_some());
	assert_eq!(meshes[0].carrier, HeldCarrier::Skinned);
}

#[test]
fn a_torch_and_a_can_and_a_pistol_have_a_model_each_and_food_has_none() {
	let Some((world, scripts)) = setup() else {
		return;
	};
	for (item, model) in [
		("Base.Torch", "flashlight"),
		("Base.Pistol", "weapons/firearm/m9_pistol"),
		("Base.Hammer", "weapons/1handed/hammer_forged_hand"),
	] {
		let meshes = meshes_of(&world, &scripts, Some(item), None);
		assert_eq!(meshes.len(), 1, "{item}");
		assert_eq!(meshes[0].model, model, "{item}");
	}
	let can = meshes_of(&world, &scripts, Some("Base.PetrolCan"), None);
	assert!(can[0].model.ends_with("skinned/backpacks/gascan_rhand.x"), "{}", can[0].model);
	assert!(meshes_of(&world, &scripts, Some("Base.Apple"), None).is_empty());
}

// ledger: render.held.attached.001
#[test]
fn an_attached_pistol_is_its_mesh_on_the_bone_of_the_slots_attachment() {
	use pz_actors::logic::held_hands::attached_draws;
	use pz_actors::looks::assembly::attached_meshes;
	let Some((world, scripts)) = setup() else {
		return;
	};
	let mut items = ItemStore::default();
	let inventory = items.add_character_inventory();
	let pistol = scripts.make_item(&mut items, "Base.Pistol").expect("a script");
	items.init_attached(inventory, "Human");
	items.set_attached(inventory, "Holster Right", pistol);
	let names = |_group: &str, location: &str| (location == "Holster Right").then(|| "holster_right".to_owned());
	let draws = attached_draws(&items, inventory, &names);
	assert_eq!(draws.len(), 1);
	let meshes = attached_meshes(&world.models, false, &draws, &WornItems::default(), &BodyLocations::default());
	assert_eq!(meshes.len(), 1);
	assert_eq!(meshes[0].model, "weapons/firearm/m9_pistol");
	let HeldCarrier::OnBone {
		bone,
		body_attachment,
		..
	} = &meshes[0].carrier
	else {
		panic!("a bone carrier");
	};
	assert_eq!(bone, "Bip01_Pelvis");
	assert_eq!(body_attachment.expect("the body's attachment").offset, [0.0975, -0.0935, -0.0065]);
}

/// The path of a file below the install by its name in any letter case (the data names files in a different case than the disk).
fn file_exists(
	install: &std::path::Path,
	relative: &str,
) -> bool {
	let mut path = install.to_path_buf();
	for part in relative.split('/').filter(|part| !part.is_empty()) {
		let found = std::fs::read_dir(&path)
			.ok()
			.and_then(|entries| entries.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)));
		match found {
			Some(entry) => path = entry.path(),
			None => return false,
		}
	}
	path.is_file()
}

/// Every item of the install that is drawn in a hand has a model file and a picture there: the weapons, the torches, the replacement bags and cans, in each hand.
#[test]
fn every_item_drawn_in_a_hand_names_files_the_install_has() {
	let Some((world, scripts)) = setup() else {
		return;
	};
	let install = pz_probe_kit::config::oracle_install().expect("the install");
	let mut checked = 0;
	let mut missing = Vec::new();
	for script in scripts.catalog.all() {
		let full_type = script.full_type();
		for (primary, secondary) in [(Some(full_type.as_str()), None), (None, Some(full_type.as_str()))] {
			let mut items = ItemStore::default();
			let inventory = items.add_character_inventory();
			let Ok(item) = scripts.make_item(&mut items, &full_type) else {
				continue;
			};
			items.set_hand(inventory, Hand::Primary, primary.map(|_| item));
			items.set_hand(inventory, Hand::Secondary, secondary.map(|_| item));
			let held = HandsHeld::of_inventory(&items, inventory);
			let draws = held_draws(&items, held, &HandDrawState::default());
			for mesh in held_meshes(&world.data, &world.models, false, &draws) {
				checked += 1;
				let model = mesh.model.trim_start_matches("media/models_x/").trim_start_matches("x:").trim_end_matches(".x");
				let has_model = ["x", "fbx"].iter().any(|extension| file_exists(&install, &format!("media/models_X/{model}.{extension}")));
				let picture = mesh.texture.as_deref().is_some_and(|name| file_exists(&install, &format!("media/textures/{name}.png")));
				if !has_model || !picture {
					missing.push(format!("{full_type}: {} (model {has_model}, picture {:?})", mesh.model, mesh.texture));
				}
			}
		}
	}
	assert!(checked > 1000, "{checked} meshes checked");
	// the stand-ins of the police rifle and shotgun cases are the only ones whose clothing file lists no picture (QUESTIONS `render.held.standin.texture.001`)
	let unexpected: Vec<&String> = missing.iter().filter(|line| !line.contains("Case_Police") && !line.contains("ShotgunCase_Police")).collect();
	assert!(unexpected.is_empty(), "{} of {checked} meshes lack a file: {unexpected:#?}", unexpected.len());
}
