//! The masks that cut a wall down to a low band (spec `spec/render/cutaway.md` C9, C10): blocks of the install's
//! `media/wallcutaways.png`.

use std::path::Path;

use pz_assets::{RgbaImage, decode_png};

use super::library::SpriteImage;

const MASK_FILE: &str = "media/wallcutaways.png";
/// C9: a block is 66 pixels wide and 226 high, its rows start at the top of the picture.
const BLOCK_WIDTH: i32 = 66;
const BLOCK_HEIGHT: i32 = 226;
/// C9: the frame column where the north blocks (and the corner post) start over a wall picture, and the west blocks.
const NORTH_ORIGIN_X: i32 = 60;
const WEST_ORIGIN_X: i32 = 0;
const RGBA_BYTES: usize = 4;
/// What the garage blocks' numbers carry on top of the picture column of their left edge, so that they differ from the plain blocks that start at the same column.
const GARAGE_BLOCK_TAG: i32 = 10_000;
/// Red of the mask where it is fully inside, and of its anti-aliased edge (C10: the edge darkens the wall's colour).
const MASK_RED_FULL: f32 = 255.0;

/// The row of blocks a mask is taken from: the plain walls and the pieces with a window or a door in them (cutaway.md C17). The rows
/// above the plain one add the outline of the hole, the door rows leave the doorway open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MaskRow {
	Plain = 0,
	Window = 226,
	DoubleWindowRight = 452,
	DoubleWindowLeft = 678,
	Door = 904,
	DoubleDoorLeft = 1130,
	DoubleDoorRight = 1356,
	/// The outline of a garage door's doorway: three blocks a piece wide, the left, middle and right pieces of the door.
	GarageDoor = 1808,
}

/// The mask that cuts one half of a wall piece: a block, its row, and how strongly the outline of the hole is drawn (C17, C18).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskPick {
	pub block: MaskBlock,
	pub row: MaskRow,
	/// The alpha of the outline pixels (the green and blue marks of the mask); 1 where there are none.
	pub outline_alpha: f32,
}

impl MaskPick {
	/// An ordinary cut wall: the band and its posts, no hole.
	pub fn plain(block: MaskBlock) -> MaskPick {
		MaskPick {
			block,
			row: MaskRow::Plain,
			outline_alpha: 1.0,
		}
	}

	/// The same block taken from the row of a hole, its outline drawn at `outline_alpha`.
	pub fn around_a_hole(
		block: MaskBlock,
		row: MaskRow,
		outline_alpha: f32,
	) -> MaskPick {
		MaskPick {
			block,
			row,
			outline_alpha,
		}
	}

	/// A name that tells two picks apart, for the cache of cut sprites.
	pub fn label(&self) -> String {
		format!("{}.{}.{:.3}", self.block as i32, self.row as i32, self.outline_alpha)
	}
}

/// A mask pick and the columns of the sprite's frame it covers; `None` leaves them whole.
pub type MaskPart = (Option<MaskPick>, (i32, i32));

/// A block of the mask picture, named by its left edge (cutaway.md C9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MaskBlock {
	/// A band along the lower edge of a north wall.
	NorthBand = 700,
	/// The band and a full-height post at its right end.
	NorthBandAndRightPost = 444,
	/// The band and a post at its left end.
	NorthBandAndLeftPost = 956,
	NorthWhole = 828,
	WestBand = 512,
	WestBandAndLeftPost = 768,
	WestBandAndRightPost = 256,
	WestWhole = 896,
	/// The corner post: a short stub, and the whole post.
	PostStub = 1084,
	PostWhole = 1212,
	/// The outline blocks of the garage door row of the mask picture, for the pieces of a door in a north wall and in a west wall.
	GarageNorthLeft = 10_444,
	GarageNorthMiddle = 10_572,
	GarageNorthRight = 10_700,
	GarageWestLeft = 10_000,
	GarageWestMiddle = 10_128,
	GarageWestRight = 10_256,
}

impl MaskBlock {
	/// The picture column of the block's left edge.
	fn left_edge(self) -> i32 {
		match self {
			MaskBlock::GarageNorthLeft
			| MaskBlock::GarageNorthMiddle
			| MaskBlock::GarageNorthRight
			| MaskBlock::GarageWestLeft
			| MaskBlock::GarageWestMiddle
			| MaskBlock::GarageWestRight => self as i32 - GARAGE_BLOCK_TAG,
			_ => self as i32,
		}
	}

	/// The column of the wall's frame where the block's first column lies.
	fn frame_origin_x(self) -> i32 {
		match self {
			MaskBlock::WestBand
			| MaskBlock::WestBandAndLeftPost
			| MaskBlock::WestBandAndRightPost
			| MaskBlock::WestWhole
			| MaskBlock::GarageWestLeft
			| MaskBlock::GarageWestMiddle
			| MaskBlock::GarageWestRight => WEST_ORIGIN_X,
			_ => NORTH_ORIGIN_X,
		}
	}
}

/// What a mask does to one pixel of a wall picture that it covers. The outline of a garage door keeps its colour (the stock draws it as a light line
/// whatever the light, measured at night and by day); the other rows darken their outline by the mask's red, which is none.
struct MaskPixel {
	/// The factor the pixel's colour is multiplied by.
	darkening: f32,
	/// The factor the pixel's alpha is multiplied by.
	alpha: f32,
}

/// The decoded mask picture.
pub struct CutMasks {
	picture: Option<RgbaImage>,
}

impl CutMasks {
	/// Reads the mask picture of an install; without it nothing is cut.
	pub fn open(install: &Path) -> CutMasks {
		let picture =
			std::fs::read(install.join(MASK_FILE)).ok().and_then(|bytes| decode_png(&bytes).ok());
		CutMasks {
			picture,
		}
	}

	pub fn is_available(&self) -> bool {
		self.picture.is_some()
	}

	/// The mask at a point of a sprite's frame: `None` where the wall is not drawn; the band is drawn with its colour multiplied by the
	/// red value, the outline of a hole (green and blue marks, no red) at the pick's outline alpha.
	fn at(
		&self,
		pick: &MaskPick,
		frame_x: i32,
		frame_y: i32,
	) -> Option<MaskPixel> {
		let picture = self.picture.as_ref()?;
		let block = pick.block;
		let bx = frame_x - block.frame_origin_x();
		if !(0..BLOCK_WIDTH).contains(&bx) || !(0..BLOCK_HEIGHT).contains(&frame_y) {
			return None;
		}
		let x = u32::try_from(block.left_edge() + bx).ok()?;
		let y = u32::try_from(frame_y + pick.row as i32).ok()?;
		if x >= picture.width || y >= picture.height {
			return None;
		}
		let at = (y as usize * picture.width as usize + x as usize) * RGBA_BYTES;
		let pixel = &picture.pixels[at..at + RGBA_BYTES];
		if pixel[3] == 0 {
			return None;
		}
		let outline = pixel[1] > 0 || pixel[2] > 0;
		Some(MaskPixel {
			darkening: if outline && pick.row == MaskRow::GarageDoor {
				1.0
			} else {
				f32::from(pixel[0]) / MASK_RED_FULL
			},
			alpha: if outline {
				pick.outline_alpha
			} else {
				1.0
			},
		})
	}

	/// The sprite cut down by the masks of its halves: the first half is the one with `Some` of the half's frame columns
	/// `(from, to)`. Pixels no mask covers are not drawn; the edge pixels of a mask are darkened.
	pub fn cut(
		&self,
		image: &SpriteImage,
		parts: &[MaskPart],
		name: String,
	) -> SpriteImage {
		let mut cut = image.clone();
		cut.name = name;
		for row in 0..image.height as i32 {
			for column in 0..image.width as i32 {
				let (frame_x, frame_y) = (image.offset.0 + column, image.offset.1 + row);
				let part = parts.iter().find(|(_, (from, to))| (*from..*to).contains(&frame_x));
				let at = (row as usize * image.width as usize + column as usize) * RGBA_BYTES;
				let covering = match part {
					Some((Some(pick), _)) => self.at(pick, frame_x, frame_y),
					Some((None, _)) => continue,
					None => None,
				};
				match covering {
					Some(pixel) => {
						for channel in 0..3 {
							cut.rgba[at + channel] = (f32::from(image.rgba[at + channel])
								* pixel.darkening)
								.round() as u8;
						}
						cut.rgba[at + 3] =
							(f32::from(image.rgba[at + 3]) * pixel.alpha).round() as u8;
					}
					None => cut.rgba[at + 3] = 0,
				}
			}
		}
		cut
	}
}
