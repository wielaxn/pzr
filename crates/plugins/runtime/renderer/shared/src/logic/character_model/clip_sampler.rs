//! A clip of the install read once and sampled at any time: the pose of a body that plays one animation by itself (the creation screens' avatar).

use std::path::Path;
use std::sync::Arc;

use pz_data_models::x_text::read_clip_file;
use pz_skeleton::{BoneTransform, Clip, ClipBinding, Skeleton, sample_clip};

use super::pose::BodyPose;

/// A clip, its skeleton and the binding of the one to the other.
pub struct ClipSampler {
	skeleton: Arc<Skeleton>,
	clip: Clip,
	binding: ClipBinding,
}

impl ClipSampler {
	/// Reads the clip `name` (`Bob/Bob_Idle`) of the `anims_X` folder of `install`.
	pub fn load(
		install: &Path,
		name: &str,
	) -> Result<ClipSampler, String> {
		let folder = install.join("media/anims_X");
		let bytes = ["x", "X"]
			.iter()
			.find_map(|extension| std::fs::read(folder.join(format!("{name}.{extension}"))).ok())
			.ok_or_else(|| format!("no clip file {name} in {}", folder.display()))?;
		let file = read_clip_file(&bytes).map_err(|why| format!("{name}: {why}"))?;
		let skeleton = file.skeleton().map_err(|why| format!("{name}: {why}"))?;
		let clip =
			file.clips.into_iter().next().ok_or_else(|| format!("{name} has no animation"))?;
		let binding = ClipBinding::new(&skeleton, &clip);
		Ok(ClipSampler {
			skeleton: Arc::new(skeleton),
			clip,
			binding,
		})
	}

	/// The pose `seconds` into the clip, which plays again from its start after its last key.
	pub fn pose_at(
		&self,
		seconds: f32,
	) -> BodyPose {
		let length = self.clip.duration_seconds();
		let time = if length > 0.0 {
			seconds.rem_euclid(length)
		} else {
			0.0
		};
		let mut local = vec![BoneTransform::IDENTITY; self.skeleton.len()];
		sample_clip(&self.skeleton, &self.clip, &self.binding, time, &mut local);
		BodyPose {
			skeleton: self.skeleton.clone(),
			local: local.into(),
		}
	}
}
