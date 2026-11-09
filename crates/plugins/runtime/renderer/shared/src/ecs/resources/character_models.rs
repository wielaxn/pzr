//! The stock bodies, read from the install the first time a picture draws one.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::character_model::{BodyFootprint, BodyModel, BodySex, body_footprint, load_body_model};

/// A body model with the footprint that stands for it in the picture's map.
#[derive(Clone)]
pub struct LoadedBody {
	pub model: Arc<BodyModel>,
	pub footprint: BodyFootprint,
}

/// The bodies of the install, by sex. A body that cannot be read is remembered as failed, so the files are not tried again every picture.
pub struct CharacterModels {
	install: PathBuf,
	bodies: HashMap<BodySex, Result<LoadedBody, String>>,
}

impl CharacterModels {
	/// Reads from the `media` folder of `install` when a body is first asked for.
	pub fn at(install: PathBuf) -> CharacterModels {
		CharacterModels {
			install,
			bodies: HashMap::new(),
		}
	}

	/// The body of a sex, `None` when the install has no readable model (the picture then keeps the capsule).
	pub fn body(
		&mut self,
		sex: BodySex,
	) -> Option<LoadedBody> {
		let install = &self.install;
		self.bodies
			.entry(sex)
			.or_insert_with(|| {
				load_body_model(install, sex).map(|model| LoadedBody {
					footprint: body_footprint(&model),
					model: Arc::new(model),
				})
			})
			.as_ref()
			.ok()
			.cloned()
	}

	/// Why a body could not be read, when it could not.
	pub fn failure(
		&self,
		sex: BodySex,
	) -> Option<&str> {
		self.bodies.get(&sex)?.as_ref().err().map(String::as_str)
	}
}
