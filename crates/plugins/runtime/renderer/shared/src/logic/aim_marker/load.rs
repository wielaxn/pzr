//! Reading the marker's pictures from the install at run time (the files are game data and are never copied into the repository).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use pz_assets::{RgbaImage, decode_png};

use super::marker_sprite::MarkerPicture;

/// The install's marker pictures, each read once when a frame first asks for it. A picture the install lacks (or that does not decode) is
/// told once on standard error and the marker is then left out of the frame.
pub struct MarkerPictures {
	install: PathBuf,
	read: HashMap<MarkerPicture, Option<Arc<RgbaImage>>>,
}

impl MarkerPictures {
	/// The pictures of the install in this folder.
	pub fn of_install(install: PathBuf) -> MarkerPictures {
		MarkerPictures {
			install,
			read: HashMap::new(),
		}
	}

	/// The picture, read on first use; nothing when the install has none.
	pub fn get(
		&mut self,
		picture: MarkerPicture,
	) -> Option<Arc<RgbaImage>> {
		let install = &self.install;
		self.read.entry(picture).or_insert_with(|| read_picture(install, picture)).clone()
	}
}

fn read_picture(
	install: &std::path::Path,
	picture: MarkerPicture,
) -> Option<Arc<RgbaImage>> {
	let relative = picture.install_path();
	let path = install.join(&relative);
	let decoded = std::fs::read(&path)
		.map_err(|why| why.to_string())
		.and_then(|bytes| decode_png(&bytes).map_err(|why| why.to_string()));
	match decoded {
		Ok(image) => Some(Arc::new(image)),
		Err(why) => {
			eprintln!("aim marker: no picture {}: {why}", path.display());
			None
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_picture_the_install_lacks_is_nothing_and_asked_for_once() {
		let mut pictures = MarkerPictures::of_install(PathBuf::from("/nonexistent-install"));
		assert!(pictures.get(MarkerPicture::Ring).is_none());
		assert!(pictures.get(MarkerPicture::Ring).is_none());
		assert_eq!(pictures.read.len(), 1);
	}
}
