//! The texture objects the Lua holds: one object for each name that was asked for, with its size and its place in its image from the install.
//! spec/ui/textures.md X1 (lookup by name; a name that finds nothing gives nil), X7 (every spelling of one texture gives the same object).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use pz_assets::{InterfaceTextures, LivePicture, ResolvedTexture, TextureRegion, TextureSize};

/// The textures of one client: what the install holds and the objects made so far.
#[derive(Default)]
pub struct TextureBook {
	available: Arc<InterfaceTextures>,
	objects: Vec<Rc<ResolvedTexture>>,
	/// The object of each name asked for, and of each texture (by the key every spelling of it shares).
	by_name: HashMap<String, usize>,
	by_texture: HashMap<String, usize>,
	/// Whether the texture of an object has no transparent pixel, once it was asked (X14).
	solid: HashMap<usize, bool>,
}

impl TextureBook {
	/// Replaces what the install holds; the objects already made stay.
	pub fn use_install(
		&mut self,
		available: Arc<InterfaceTextures>,
	) {
		self.available = available;
	}

	/// What the install holds, for the painter that loads the pictures.
	pub fn install_textures(&self) -> Arc<InterfaceTextures> {
		self.available.clone()
	}

	/// The object for a name: the one made before, else a new one when the install has the texture; none when it does not.
	pub fn object_for(
		&mut self,
		name: &str,
	) -> Option<usize> {
		if let Some(&object) = self.by_name.get(name) {
			return Some(object);
		}
		let resolved = self.available.resolve(name)?;
		let object = match self.by_texture.get(&resolved.key) {
			Some(&object) => object,
			None => {
				self.by_texture.insert(resolved.key.clone(), self.objects.len());
				self.objects.push(Rc::new(resolved));
				self.objects.len() - 1
			}
		};
		self.by_name.insert(name.to_string(), object);
		Some(object)
	}

	/// A new object for a picture the engine replaces while it runs (a playing video) of `view` pixels; its texture key is `video:<name>`.
	pub fn register_video(
		&mut self,
		name: &str,
		view: (u32, u32),
		picture: Arc<dyn LivePicture>,
	) -> usize {
		let (width, height) = (view.0 as i32, view.1 as i32);
		let region = TextureRegion {
			picture: self.available.register_live_picture(picture),
			x: 0,
			y: 0,
			width,
			height,
		};
		let size = TextureSize {
			width,
			height,
			frame_width: width,
			frame_height: height,
			offset_x: 0,
			offset_y: 0,
		};
		let key = format!("video:{name}");
		self.objects.push(Rc::new(ResolvedTexture {
			key: key.clone(),
			size,
			region,
		}));
		self.by_texture.insert(key, self.objects.len() - 1);
		self.objects.len() - 1
	}

	/// The texture an object stands for.
	pub fn texture(
		&self,
		object: usize,
	) -> Option<Rc<ResolvedTexture>> {
		self.objects.get(object).cloned()
	}

	/// The size of an object.
	pub fn size(
		&self,
		object: usize,
	) -> Option<TextureSize> {
		self.objects.get(object).map(|texture| texture.size)
	}
}

impl TextureBook {
	/// Whether the texture has no transparent pixel (X14): read from the picture the first time and kept.
	pub fn is_solid(
		&mut self,
		object: usize,
	) -> bool {
		if let Some(&known) = self.solid.get(&object) {
			return known;
		}
		let found = self.objects.get(object).is_some_and(|texture| self.read_solid(texture));
		self.solid.insert(object, found);
		found
	}

	fn read_solid(
		&self,
		texture: &ResolvedTexture,
	) -> bool {
		let region = texture.region;
		let Ok(image) = self.available.load_picture(region.picture) else {
			return false;
		};
		let (left, top) = (region.x.max(0) as u32, region.y.max(0) as u32);
		(top..top + region.height.max(0) as u32).all(|row| {
			(left..left + region.width.max(0) as u32).all(|column| {
				let at = (row * image.width + column) as usize * BYTES_PER_PIXEL;
				image.pixels.get(at + ALPHA_OFFSET).is_some_and(|alpha| *alpha == OPAQUE)
			})
		})
	}
}

/// The bytes of one pixel of a decoded picture and the place of its alpha.
const BYTES_PER_PIXEL: usize = 4;
const ALPHA_OFFSET: usize = 3;
const OPAQUE: u8 = 255;
