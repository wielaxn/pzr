use std::path::PathBuf;

/// Where the pixels of a picture come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureSource {
	/// A page of an interface pack: the pack's name and the page's place in it. Drawn larger than its size these look blocky
	/// (spec/ui/textures.md X9).
	PackPage {
		pack: &'static str,
		page: usize,
	},
	/// A picture file of the install (a loose texture or a font page).
	File(PathBuf),
	/// A square of one opaque colour the engine makes itself (the textures `white` and `black`, spec/ui/textures.md X17): the colour and the side.
	Solid {
		rgb: [u8; 3],
		side: u32,
	},
}

impl PictureSource {
	/// Whether the picture is filtered "nearest" when enlarged: the pages of the interface packs are (X9); loose files and font pages are
	/// linear in both directions.
	pub fn magnifies_nearest(&self) -> bool {
		matches!(self, PictureSource::PackPage { .. })
	}
}
