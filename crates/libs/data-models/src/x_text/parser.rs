//! The walk over the blocks of a DirectX text file: top level, frames and materials.

use super::block_header::BlockHeader;
use super::parts::XParts;
use super::scanner::Scanner;
use crate::ModelError;
use crate::types::{Frame, Material, XFile};

const SIGNATURE_START: &[u8] = b"xof ";
const SIGNATURE_FORMAT: &[u8] = b"txt";
const SIGNATURE_FORMAT_AT: usize = 8;

pub(super) struct XParser<'a> {
	pub(super) scan: Scanner<'a>,
	pub(super) parts: XParts,
	pub(super) file: XFile,
}

pub(super) fn parse(bytes: &[u8], parts: XParts) -> Result<XFile, ModelError> {
	let is_text = bytes.starts_with(SIGNATURE_START)
		&& bytes.get(SIGNATURE_FORMAT_AT..SIGNATURE_FORMAT_AT + 3) == Some(SIGNATURE_FORMAT);
	if !is_text {
		return Err(ModelError::WrongSignature {
			expected: "DirectX text",
		});
	}
	let mut parser = XParser {
		scan: Scanner::new(bytes),
		parts,
		file: XFile::default(),
	};
	// The signature line (`xof 0303txt 0032`) is not a block.
	parser.scan.skip_line();
	parser.read_items(None)?;
	Ok(parser.file)
}

impl<'a> XParser<'a> {
	/// Reads blocks until the end of the enclosing block (`frame` is the frame they hang under, `None` at the top).
	fn read_items(&mut self, frame: Option<usize>) -> Result<(), ModelError> {
		loop {
			match self.scan.next_header()? {
				BlockHeader::End if frame.is_none() => return Ok(()),
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of a frame",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Close if frame.is_some() => return Ok(()),
				BlockHeader::Close => {
					return Err(ModelError::Unexpected {
						what: "closing brace at the top level",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Reference { .. } => {}
				BlockHeader::Block { kind, name } => self.read_block(kind, name, frame)?,
			}
		}
	}

	fn read_block(
		&mut self,
		kind: &[u8],
		name: &[u8],
		frame: Option<usize>,
	) -> Result<(), ModelError> {
		match kind {
			b"Frame" => self.read_frame(name, frame),
			b"FrameTransformMatrix" => self.read_frame_matrix(frame),
			b"Mesh" if self.parts.meshes => self.read_mesh(name, frame),
			b"Material" => self.read_material(name).map(|_| ()),
			b"AnimTicksPerSecond" => self.read_tick_rate(),
			b"AnimationSet" if self.parts.clips => self.read_animation_set(name),
			_ => self.scan.skip_to_close(),
		}
	}

	fn read_frame(&mut self, name: &[u8], parent: Option<usize>) -> Result<(), ModelError> {
		let index = self.file.frames.len();
		self.file.frames.push(Frame::new(latin1(name), parent));
		self.read_items(Some(index))
	}

	fn read_frame_matrix(&mut self, frame: Option<usize>) -> Result<(), ModelError> {
		let matrix = self.scan.floats::<16>("frame matrix")?;
		self.scan.skip_to_close()?;
		if let Some(frame) = frame {
			self.file.frames[frame].rest = matrix;
		}
		Ok(())
	}

	/// Reads a material block, records it and returns its name.
	pub(super) fn read_material(&mut self, name: &[u8]) -> Result<String, ModelError> {
		self.skip_material_colours()?;
		let mut texture = None;
		loop {
			match self.scan.next_header()? {
				BlockHeader::Close => break,
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of a material",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Block {
					kind: b"TextureFilename",
					..
				} => {
					texture = Some(latin1(self.scan.word("texture file name")?));
					self.scan.skip_to_close()?;
				}
				BlockHeader::Block { .. } => self.scan.skip_to_close()?,
				BlockHeader::Reference { .. } => {}
			}
		}
		let name = latin1(name);
		self.file.materials.push(Material {
			name: name.clone(),
			texture,
		});
		Ok(name)
	}

	/// A material starts with its colours: face colour (4 numbers), power (1), specular (3) and emissive (3). The renderer takes its
	/// colours from the texture and the shader, so the numbers are read past and not kept.
	fn skip_material_colours(&mut self) -> Result<(), ModelError> {
		self.scan.floats::<4>("material face colour")?;
		self.scan.float("material power")?;
		self.scan.floats::<3>("material specular colour")?;
		self.scan.floats::<3>("material emissive colour")?;
		Ok(())
	}

	fn read_tick_rate(&mut self) -> Result<(), ModelError> {
		self.file.ticks_per_second = Some(self.scan.unsigned("ticks per second")?);
		self.scan.skip_to_close()
	}
}

/// A name from the file's bytes. The files are Latin-1 text; every stock name is plain ASCII.
pub(super) fn latin1(bytes: &[u8]) -> String {
	bytes.iter().map(|&b| char::from(b)).collect()
}
