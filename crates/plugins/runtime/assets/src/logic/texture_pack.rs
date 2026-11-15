//! The texture pack container: pages, their named sub-textures and their PNG images (spec texture-packs.md C1 to
//! C6).

use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

/// The four bytes a versioned pack starts with (C2).
const MAGIC: &[u8; 4] = b"PZPK";
/// The only version accepted after the magic (C2).
const SUPPORTED_VERSION: i32 = 1;
/// C5: the bytes that end a page image in a version 0 pack.
const VERSION_0_IMAGE_END: [u8; 4] = [0xEF, 0xBE, 0xAD, 0xDE];

/// A named rectangle on a page (C4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubTexture {
	pub name: String,
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
	pub offset_x: i32,
	pub offset_y: i32,
	pub frame_width: i32,
	pub frame_height: i32,
}

/// One page: its sub-textures and where its PNG image is in the pack (C3, C5). The image bytes stay in the file until a page is
/// decoded ([`PackFile::page_png`]), so a pack held open costs its page lists and no pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackPage {
	pub name: String,
	/// The stored alpha number; non-zero means the page has transparency.
	pub alpha: i32,
	pub sub_textures: Vec<SubTexture>,
	/// The bytes of the PNG image, as positions in the pack file.
	pub png: Range<u64>,
}

/// Why a pack cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
	UnsupportedVersion(i32),
	/// A count or length below 0, beyond the file, or an end of file inside a page.
	Truncated {
		at: usize,
	},
	/// Bytes are left after the last page (C6).
	TrailingBytes {
		at: usize,
	},
	/// The file could not be read.
	Unreadable(String),
}

impl fmt::Display for PackError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			PackError::UnsupportedVersion(v) => write!(f, "unsupported texture pack version {v}"),
			PackError::Truncated {
				at,
			} => {
				write!(f, "texture pack ends or is malformed at byte {at}")
			}
			PackError::TrailingBytes {
				at,
			} => {
				write!(f, "texture pack has bytes after its last page, at {at}")
			}
			PackError::Unreadable(why) => write!(f, "texture pack cannot be read: {why}"),
		}
	}
}

impl std::error::Error for PackError {}

/// A pack file kept open, with its page lists. Page images are read from the file when asked for.
pub struct PackFile {
	file: File,
	pages: Vec<PackPage>,
}

impl PackFile {
	/// Opens a pack and reads its page lists, skipping over the images.
	pub fn open(path: &Path) -> Result<PackFile, PackError> {
		let file = File::open(path).map_err(unreadable)?;
		let pages = read_texture_pack(BufReader::new(&file))?;
		Ok(PackFile {
			file,
			pages,
		})
	}

	pub fn pages(&self) -> &[PackPage] {
		&self.pages
	}

	/// The open file and the page lists, for a holder that reads images with [`read_range`].
	pub fn into_parts(self) -> (File, Vec<PackPage>) {
		(self.file, self.pages)
	}

	/// The PNG bytes of a page of this pack, read from the file.
	pub fn page_png(
		&self,
		page: usize,
	) -> Result<Vec<u8>, PackError> {
		let page = self.pages.get(page).ok_or(PackError::Truncated {
			at: 0,
		})?;
		read_range(&self.file, &page.png)
	}
}

/// The bytes of `range` of a file, read without moving the file's own position.
pub fn read_range(
	file: &File,
	range: &Range<u64>,
) -> Result<Vec<u8>, PackError> {
	let length = usize::try_from(range.end - range.start)
		.map_err(|_| PackError::Unreadable("image too large".to_owned()))?;
	let mut bytes = vec![0; length];
	read_exact_at(file, &mut bytes, range.start).map_err(unreadable)?;
	Ok(bytes)
}

#[cfg(unix)]
fn read_exact_at(
	file: &File,
	buffer: &mut [u8],
	at: u64,
) -> io::Result<()> {
	std::os::unix::fs::FileExt::read_exact_at(file, buffer, at)
}

#[cfg(windows)]
fn read_exact_at(
	file: &File,
	mut buffer: &mut [u8],
	mut at: u64,
) -> io::Result<()> {
	while !buffer.is_empty() {
		let read = std::os::windows::fs::FileExt::seek_read(file, buffer, at)?;
		if read == 0 {
			return Err(io::ErrorKind::UnexpectedEof.into());
		}
		buffer = &mut buffer[read..];
		at += read as u64;
	}
	Ok(())
}

fn unreadable(error: io::Error) -> PackError {
	PackError::Unreadable(error.to_string())
}

/// Reads a texture pack's page lists from a seekable source; the images are skipped, not read. Never panics.
pub fn read_texture_pack<R: Read + Seek>(mut source: R) -> Result<Vec<PackPage>, PackError> {
	let length = source.seek(SeekFrom::End(0)).map_err(unreadable)?;
	source.rewind().map_err(unreadable)?;
	let mut reader = Reader {
		source,
		at: 0,
		length,
	};
	let version = if reader.starts_with_magic()? {
		let version = reader.number()?;
		if version != SUPPORTED_VERSION {
			return Err(PackError::UnsupportedVersion(version));
		}
		version
	} else {
		reader.seek_to(0)?;
		0
	};
	let page_count = reader.count()?;
	let mut pages = Vec::new();
	for _ in 0..page_count {
		pages.push(read_page(&mut reader, version)?);
	}
	if reader.at != length {
		return Err(PackError::TrailingBytes {
			at: reader.position(),
		});
	}
	Ok(pages)
}

fn read_page<R: Read + Seek>(
	reader: &mut Reader<R>,
	version: i32,
) -> Result<PackPage, PackError> {
	let name = reader.text()?;
	let count = reader.count()?;
	let alpha = reader.number()?;
	let mut sub_textures = Vec::new();
	for _ in 0..count {
		sub_textures.push(read_sub_texture(reader)?);
	}
	let png = if version == 0 {
		reader.until_marker()?
	} else {
		reader.sized_range()?
	};
	Ok(PackPage {
		name,
		alpha,
		sub_textures,
		png,
	})
}

fn read_sub_texture<R: Read + Seek>(reader: &mut Reader<R>) -> Result<SubTexture, PackError> {
	let name = reader.text()?;
	let mut n = [0i32; 8];
	for value in &mut n {
		*value = reader.number()?;
	}
	let [x, y, width, height, offset_x, offset_y, frame_width, frame_height] = n;
	Ok(SubTexture {
		name,
		x,
		y,
		width,
		height,
		offset_x,
		offset_y,
		frame_width,
		frame_height,
	})
}

/// How many bytes `until_marker` reads at a time.
const SCAN_CHUNK_BYTES: usize = 64 * 1024;

struct Reader<R> {
	source: R,
	/// Where the source is, in bytes from the start.
	at: u64,
	length: u64,
}

impl<R: Read + Seek> Reader<R> {
	fn position(&self) -> usize {
		usize::try_from(self.at).unwrap_or(usize::MAX)
	}

	fn truncated(&self) -> PackError {
		PackError::Truncated {
			at: self.position(),
		}
	}

	fn seek_to(
		&mut self,
		at: u64,
	) -> Result<(), PackError> {
		self.source.seek(SeekFrom::Start(at)).map_err(unreadable)?;
		self.at = at;
		Ok(())
	}

	/// Whether the file starts with the magic; the magic is consumed when it does.
	fn starts_with_magic(&mut self) -> Result<bool, PackError> {
		let mut start = [0u8; MAGIC.len()];
		if self.length < MAGIC.len() as u64 {
			return Ok(false);
		}
		self.source.read_exact(&mut start).map_err(unreadable)?;
		self.at = MAGIC.len() as u64;
		Ok(&start == MAGIC)
	}

	/// Checks that `count` more bytes exist and returns where they end.
	fn end_of(
		&self,
		count: u64,
	) -> Result<u64, PackError> {
		self.at.checked_add(count).filter(|end| *end <= self.length).ok_or(self.truncated())
	}

	fn take(
		&mut self,
		count: u64,
	) -> Result<Vec<u8>, PackError> {
		let end = self.end_of(count)?;
		let mut bytes = vec![0; usize::try_from(count).map_err(|_| self.truncated())?];
		self.source.read_exact(&mut bytes).map_err(unreadable)?;
		self.at = end;
		Ok(bytes)
	}

	/// C1: a 32-bit signed little-endian number.
	fn number(&mut self) -> Result<i32, PackError> {
		let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| self.truncated())?;
		Ok(i32::from_le_bytes(bytes))
	}

	fn count(&mut self) -> Result<usize, PackError> {
		usize::try_from(self.number()?).map_err(|_| self.truncated())
	}

	/// C1: a length and that many Latin-1 bytes.
	fn text(&mut self) -> Result<String, PackError> {
		let length = self.count()?;
		Ok(self.take(length as u64)?.iter().map(|&b| char::from(b)).collect())
	}

	/// C5, version 1: the place of the image, which is skipped.
	fn sized_range(&mut self) -> Result<Range<u64>, PackError> {
		let length = self.count()? as u64;
		let start = self.at;
		let end = self.end_of(length)?;
		self.seek_to(end)?;
		Ok(start..end)
	}

	/// C5, version 0: the place of the bytes up to the end marker, which is skipped.
	fn until_marker(&mut self) -> Result<Range<u64>, PackError> {
		let start = self.at;
		let mut window: Vec<u8> = Vec::new();
		let mut window_start = start;
		let mut chunk = vec![0u8; SCAN_CHUNK_BYTES];
		loop {
			let read = self.source.read(&mut chunk).map_err(unreadable)?;
			if read == 0 {
				return Err(self.truncated());
			}
			window.extend_from_slice(&chunk[..read]);
			self.at += read as u64;
			if let Some(found) = window.windows(4).position(|w| w == VERSION_0_IMAGE_END) {
				let end = window_start + found as u64;
				self.seek_to(end + VERSION_0_IMAGE_END.len() as u64)?;
				return Ok(start..end);
			}
			let dropped = window.len().saturating_sub(VERSION_0_IMAGE_END.len() - 1);
			window.drain(..dropped);
			window_start += dropped as u64;
		}
	}
}

#[cfg(test)]
pub(crate) mod tests {
	use std::io::Cursor;

	use super::*;

	/// An invented version 1 pack with one page.
	pub fn pack_bytes(
		page: &str,
		subs: &[(&str, [i32; 8])],
		png: &[u8],
	) -> Vec<u8> {
		let mut out = b"PZPK".to_vec();
		let text = |out: &mut Vec<u8>, t: &str| {
			out.extend((t.len() as i32).to_le_bytes());
			out.extend(t.bytes());
		};
		out.extend(1i32.to_le_bytes());
		out.extend(1i32.to_le_bytes());
		text(&mut out, page);
		out.extend((subs.len() as i32).to_le_bytes());
		out.extend(1i32.to_le_bytes());
		for (name, numbers) in subs {
			text(&mut out, name);
			numbers.iter().for_each(|n| out.extend(n.to_le_bytes()));
		}
		out.extend((png.len() as i32).to_le_bytes());
		out.extend(png);
		out
	}

	#[test]
	fn reads_pages_and_sub_textures() {
		let bytes = pack_bytes("page", &[("tile_0", [1, 2, 3, 4, 5, 6, 7, 8])], b"img");
		let pages = read_texture_pack(Cursor::new(&bytes)).unwrap();
		assert_eq!(pages[0].name, "page");
		assert_eq!(pages[0].sub_textures[0].frame_height, 8);
		assert_eq!(&bytes[pages[0].png.start as usize..pages[0].png.end as usize], b"img");
	}

	#[test]
	fn a_version_0_pack_ends_each_image_at_its_marker() {
		let mut bytes = Vec::new();
		bytes.extend(1i32.to_le_bytes());
		bytes.extend(1i32.to_le_bytes());
		bytes.extend(b"p");
		bytes.extend(0i32.to_le_bytes());
		bytes.extend(1i32.to_le_bytes());
		let image: Vec<u8> =
			(0..SCAN_CHUNK_BYTES as u32 * 2 + 5).map(|i| (i % 200) as u8).collect();
		bytes.extend(&image);
		bytes.extend(VERSION_0_IMAGE_END);
		let pages = read_texture_pack(Cursor::new(&bytes)).unwrap();
		assert_eq!(&bytes[pages[0].png.start as usize..pages[0].png.end as usize], image);
	}

	#[test]
	fn an_image_is_read_from_the_file_by_its_range() {
		let bytes = pack_bytes("page", &[], b"image bytes");
		let path = std::env::temp_dir().join(format!("pz_pack_{}.pack", std::process::id()));
		std::fs::write(&path, &bytes).unwrap();
		let pack = PackFile::open(&path).unwrap();
		std::fs::remove_file(&path).unwrap();
		assert_eq!(pack.page_png(0).unwrap(), b"image bytes");
		assert!(pack.page_png(1).is_err());
	}

	#[test]
	fn malformed_packs_are_errors_not_panics() {
		let bytes = pack_bytes("page", &[("tile_0", [1, 2, 3, 4, 5, 6, 7, 8])], b"img");
		for end in 0..bytes.len() {
			assert!(read_texture_pack(Cursor::new(&bytes[..end])).is_err(), "{end}");
		}
		let mut extra = bytes.clone();
		extra.push(0);
		assert_eq!(
			read_texture_pack(Cursor::new(&extra)),
			Err(PackError::TrailingBytes {
				at: bytes.len()
			})
		);
	}
}
