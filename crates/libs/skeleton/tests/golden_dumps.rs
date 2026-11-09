//! The twist and the re-parenting rebuilt from the stock's own bone dumps (spec animation-clips AC19b, AC20b; ledger `anim.clips.twist.001`,
//! `anim.clips.reparent.001`): each dump holds the tracks the stock mixed and the final model matrices it made of them; the rules of this crate
//! must make the same matrices from the tracks alone. A dump whose bones have weight left over for the previous update's pose cannot be
//! rebuilt from one update's tracks and is not claimed (the turn clips during their blend). The folders are the motion oracle's, gitignored;
//! the tests skip with a message when they are missing.

mod support;

use std::path::Path;

use pz_skeleton::{
	BoneTransform, Mat4, MixTrack, ReparentedBones, TwistBones, TwistRequest, mix_pose,
	reparent_bones, share_budget, twist_upper_body,
};
use support::bone_dump::{BoneDump, dump_paths, golden_folder, load};

/// The largest difference of a matrix element accepted (the dumps are single-precision text).
const TOLERANCE: f32 = 2e-3;
/// At least this many dumps must be rebuilt (the spec counts 101 of `pose-a` and all 12 of `pose-b`; the rest have weight left over).
const LEAST_REBUILT: usize = 55;
/// The bones whose own local transform the dump's stock value stands in for: the root-motion bones are held and counter-rotated by rules
/// that are not the twist's (AC15, AC20).
const ROOT_BONES: [&str; 3] = ["Dummy01", "Bip01", "Translation_Data"];

/// What a rebuild came to.
enum Rebuilt {
	/// The final model matrices from the tracks, and the full turn of the twist.
	Done(Vec<Mat4>, f32),
	/// Some bone has weight left over for the previous pose.
	NotClaimed,
}

fn mix_tracks(dump: &BoneDump) -> Vec<MixTrack<'_>> {
	dump.tracks
		.iter()
		.map(|track| MixTrack {
			layer: 0,
			priority: 5,
			weight: track.weight,
			finished: false,
			bone_weights: Some(&track.bone_weights),
			pose: &track.pose,
		})
		.collect()
}

fn leaves_weight_over(tracks: &[MixTrack<'_>], bone: usize) -> bool {
	let weights: Vec<f32> = tracks.iter().map(|track| track.weight_on(bone)).collect();
	let mut shares = vec![0.0; weights.len()];
	share_budget(&weights, &mut shares) > 0.001
}

/// Whether the stock turned the spine in this dump: the character's switch is on, and the run was not one of the scenarios that switch
/// the stock's twist off by a debug option (`pose_aimnt_*`, `pose_turnnt_*`, whose dumps still show the switch on).
fn twist_is_applied(dump: &BoneDump) -> bool {
	dump.player.allows_twist && !dump.name.contains("nt_")
}

/// The twist (when `twist` asks for it) and re-parenting applied to the mix of the tracks, as one update of the stock does.
fn rebuild(dump: &BoneDump, twist: bool) -> Rebuilt {
	let tracks = mix_tracks(dump);
	if (0..dump.skeleton.len()).any(|bone| leaves_weight_over(&tracks, bone)) {
		return Rebuilt::NotClaimed;
	}
	let mut locals = dump.locals.clone();
	mix_pose(&tracks, None, &dump.locals, &mut locals);
	for (bone, local) in locals.iter_mut().enumerate() {
		if ROOT_BONES.contains(&dump.skeleton.name(bone)) {
			*local = dump.locals[bone];
		}
	}
	let mut full_turn = 0.0;
	if twist {
		let bones = TwistBones::find(&dump.skeleton).expect("the twist bones");
		full_turn = twist_upper_body(
			&dump.skeleton,
			&bones,
			&mut locals,
			&TwistRequest {
				twist_angle: dump.player.shoulder_twist_angle,
				weight: dump.player.shoulder_twist_weight,
				aiming: dump.player.aiming,
			},
		);
	}
	let reparented = ReparentedBones::find(&dump.skeleton).expect("the re-parented bones");
	reparent_bones(&dump.skeleton, &reparented, &tracks, None, &mut locals);
	let mut models = vec![Mat4::IDENTITY; dump.skeleton.len()];
	dump.skeleton.model_transforms(&locals, &mut models);
	Rebuilt::Done(models, full_turn)
}

fn largest_difference(ours: &Mat4, stock: &Mat4) -> f32 {
	ours.to_cols_array()
		.iter()
		.zip(stock.to_cols_array())
		.map(|(a, b)| (a - b).abs())
		.fold(0.0, f32::max)
}

/// The worst bone of a rebuilt dump: its name and difference.
fn worst_bone(dump: &BoneDump, models: &[Mat4]) -> (String, f32) {
	(0..models.len())
		.map(|bone| {
			(
				dump.skeleton.name(bone).to_owned(),
				largest_difference(&models[bone], &dump.models[bone]),
			)
		})
		.fold((String::new(), 0.0), |worst, now| {
			if now.1 > worst.1 { now } else { worst }
		})
}

#[test]
fn the_stocks_final_bones_are_rebuilt_from_its_tracks() {
	let (mut rebuilt, mut twisted, mut worst_all) = (0, 0, (String::new(), String::new(), 0.0f32));
	let mut folders = 0;
	for session in ["pose-a", "pose-b"] {
		let Some(folder) = golden_folder(session) else {
			continue;
		};
		folders += 1;
		for path in dump_paths(&folder) {
			let dump = load(&path);
			let Rebuilt::Done(models, _) = rebuild(&dump, twist_is_applied(&dump)) else {
				continue;
			};
			rebuilt += 1;
			twisted += usize::from(twist_is_applied(&dump));
			let (bone, difference) = worst_bone(&dump, &models);
			assert!(
				difference <= TOLERANCE,
				"{}: {bone} differs by {difference}",
				dump.name
			);
			if difference > worst_all.2 {
				worst_all = (dump.name.clone(), bone, difference);
			}
		}
	}
	if folders == 0 {
		eprintln!("skipped: no golden bone dumps (.local/golden/player_motion/pose-a)");
		return;
	}
	eprintln!(
		"{rebuilt} dumps rebuilt ({twisted} with the twist on); worst {} in {}: {:.5}",
		worst_all.1, worst_all.0, worst_all.2
	);
	assert!(
		rebuilt >= LEAST_REBUILT,
		"only {rebuilt} dumps could be rebuilt"
	);
}

/// AC20a: with no counter-rotation of aim, strafe, walk or run tracks the root bone's rotation is the plain mix of the tracks' own.
#[test]
fn the_root_bone_keeps_the_mix_of_the_tracks_rotations() {
	let Some(folder) = golden_folder("pose-a") else {
		eprintln!("skipped: no golden bone dumps");
		return;
	};
	let mut checked = 0;
	for path in dump_paths(&folder) {
		let name = path
			.file_name()
			.and_then(|name| name.to_str())
			.unwrap_or("");
		if !name.starts_with("pose_aim_") && !name.starts_with("pose_walk_") {
			continue;
		}
		let dump = load(&path);
		let tracks = mix_tracks(&dump);
		let root = dump.skeleton.index_of("Bip01").expect("the root bone");
		if leaves_weight_over(&tracks, root) {
			continue;
		}
		let mut mixed: Vec<BoneTransform> = dump.locals.clone();
		mix_pose(&tracks, None, &dump.locals, &mut mixed);
		let difference = (mixed[root].rotation.dot(dump.locals[root].rotation)).abs();
		assert!(
			difference > 0.9999,
			"{name}: the root rotation differs (dot {difference})"
		);
		checked += 1;
	}
	assert!(checked > 40, "only {checked} dumps checked");
}

/// The dump of the aim pose used for the legs and the full turn: pointer south, key south-west, after 90 updates.
const AIM_S_SW: &str = "pose_aim_s_sw_90";

fn aim_s_sw() -> Option<BoneDump> {
	let folder = golden_folder("pose-a")?;
	dump_paths(&folder)
		.iter()
		.find(|path| name_of(path) == AIM_S_SW)
		.map(|path| load(path))
}

/// AC20b: the legs are not turned by the twist: the thigh model matrices of the re-parented pose equal the untwisted ones.
#[test]
fn the_thighs_are_not_turned_by_the_twist() {
	let Some(dump) = aim_s_sw() else {
		eprintln!("skipped: no golden bone dumps");
		return;
	};
	let (Rebuilt::Done(twisted, _), Rebuilt::Done(plain, _)) =
		(rebuild(&dump, true), rebuild(&dump, false))
	else {
		panic!("{AIM_S_SW} must be rebuildable");
	};
	for thigh in ["Bip01_L_Thigh", "Bip01_R_Thigh"] {
		let bone = dump.skeleton.index_of(thigh).expect("the thigh");
		let difference = largest_difference(&twisted[bone], &plain[bone]);
		assert!(
			difference < 1e-4,
			"{thigh}: the twist moved it by {difference}"
		);
	}
	let shoulders = dump
		.skeleton
		.index_of("Bip01_Spine1")
		.expect("the shoulders");
	assert!(
		largest_difference(&twisted[shoulders], &plain[shoulders]) > 0.1,
		"the twist must turn the shoulders"
	);
}

/// The smoke dumps (a run of their own, no tracks) hold the same aim pose with the stock's twist switched on and off: its thighs agree, and
/// ours agree with the untwisted one.
#[test]
fn the_smoke_pair_has_the_same_thighs_with_and_without_the_twist() {
	let (Some(folder), Some(dump)) = (golden_folder("pose-smoke"), aim_s_sw()) else {
		eprintln!("skipped: no smoke dumps");
		return;
	};
	let by_name = |name: &str| {
		dump_paths(&folder)
			.into_iter()
			.find(|path| name_of(path) == name)
			.map(|path| load(&path))
	};
	let (Some(with_twist), Some(without)) = (by_name(AIM_S_SW), by_name("pose_aimnt_s_sw_90"))
	else {
		eprintln!("skipped: the smoke dumps are not the expected pair");
		return;
	};
	let Rebuilt::Done(ours, _) = rebuild(&dump, true) else {
		panic!("{AIM_S_SW} must be rebuildable");
	};
	for thigh in ["Bip01_L_Thigh", "Bip01_R_Thigh"] {
		let bone = dump.skeleton.index_of(thigh).expect("the thigh");
		let stock = largest_difference(&with_twist.models[bone], &without.models[bone]);
		assert!(stock < 1e-3, "{thigh}: the stock's thigh moved by {stock}");
		let ours = largest_difference(&ours[bone], &without.models[bone]);
		assert!(
			ours < TOLERANCE,
			"{thigh}: ours is {ours} from the stock's untwisted thigh"
		);
	}
}

/// AC19b's example: the head at 12.09 degrees and the twist angle 0 ask for a turn of -12.09 degrees.
#[test]
fn the_full_turn_of_the_documented_example() {
	let Some(dump) = aim_s_sw() else {
		eprintln!("skipped: no golden bone dumps");
		return;
	};
	let Rebuilt::Done(_, full_turn) = rebuild(&dump, true) else {
		panic!("{AIM_S_SW} must be rebuildable");
	};
	assert!(
		(full_turn.to_degrees() + 12.09).abs() < 0.05,
		"{}",
		full_turn.to_degrees()
	);
}

fn name_of(path: &Path) -> String {
	path.file_stem()
		.and_then(|name| name.to_str())
		.unwrap_or("")
		.to_owned()
}
