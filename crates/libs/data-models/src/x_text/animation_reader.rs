//! Animation sets: one clip per set, one bone track per animation.

use super::block_header::BlockHeader;
use super::parser::{XParser, latin1};
use crate::ModelError;
use pz_skeleton::{BoneTrack, Clip, RotationKey, VectorKey};

const KEY_KIND_ROTATION: u32 = 0;
const KEY_KIND_SCALE: u32 = 1;
const KEY_KIND_POSITION: u32 = 2;
const ROTATION_VALUES: u32 = 4;
const VECTOR_VALUES: u32 = 3;

impl XParser<'_> {
	pub(super) fn read_animation_set(&mut self, name: &[u8]) -> Result<(), ModelError> {
		let mut clip = Clip {
			name: latin1(name),
			ticks_per_second: 0,
			last_tick: 0,
			bones: Vec::new(),
			rotation_keys: Vec::new(),
			scale_keys: Vec::new(),
			position_keys: Vec::new(),
		};
		loop {
			match self.scan.next_header()? {
				BlockHeader::Close => break,
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of an animation set",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Reference { .. } => {}
				BlockHeader::Block {
					kind: b"Animation", ..
				} => self.read_animation(&mut clip)?,
				BlockHeader::Block { .. } => self.scan.skip_to_close()?,
			}
		}
		clip.ticks_per_second = self.file.ticks_per_second.unwrap_or(0);
		self.file.clips.push(clip);
		Ok(())
	}

	fn read_animation(&mut self, clip: &mut Clip) -> Result<(), ModelError> {
		let mut track = BoneTrack {
			bone: String::new(),
			rotation: empty_range(clip.rotation_keys.len()),
			scale: empty_range(clip.scale_keys.len()),
			position: empty_range(clip.position_keys.len()),
		};
		let mut seen_bone = false;
		loop {
			match self.scan.next_header()? {
				BlockHeader::Close => break,
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of an animation",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Reference { name } if !seen_bone => {
					track.bone = latin1(name);
					seen_bone = true;
				}
				BlockHeader::Reference { .. } => {}
				BlockHeader::Block {
					kind: b"AnimationKey",
					..
				} => {
					self.read_animation_key(clip, &mut track)?;
				}
				BlockHeader::Block { .. } => self.scan.skip_to_close()?,
			}
		}
		clip.bones.push(track);
		Ok(())
	}

	fn read_animation_key(
		&mut self,
		clip: &mut Clip,
		track: &mut BoneTrack,
	) -> Result<(), ModelError> {
		let key_kind = self.scan.unsigned("animation key kind")?;
		let key_count = self.scan.count("animation key count")?;
		match key_kind {
			KEY_KIND_ROTATION => {
				let start = clip.rotation_keys.len() as u32;
				for _ in 0..key_count {
					let (tick, value) = self.read_key::<4>(key_kind, ROTATION_VALUES)?;
					clip.last_tick = clip.last_tick.max(tick);
					clip.rotation_keys.push(RotationKey { tick, value });
				}
				track.rotation = start..clip.rotation_keys.len() as u32;
			}
			KEY_KIND_SCALE => {
				let start = clip.scale_keys.len() as u32;
				for _ in 0..key_count {
					let (tick, value) = self.read_key::<3>(key_kind, VECTOR_VALUES)?;
					clip.last_tick = clip.last_tick.max(tick);
					clip.scale_keys.push(VectorKey { tick, value });
				}
				track.scale = start..clip.scale_keys.len() as u32;
			}
			KEY_KIND_POSITION => {
				let start = clip.position_keys.len() as u32;
				for _ in 0..key_count {
					let (tick, value) = self.read_key::<3>(key_kind, VECTOR_VALUES)?;
					clip.last_tick = clip.last_tick.max(tick);
					clip.position_keys.push(VectorKey { tick, value });
				}
				track.position = start..clip.position_keys.len() as u32;
			}
			other => {
				return Err(ModelError::UnsupportedKey {
					key_kind: other,
					values: 0,
				});
			}
		}
		self.scan.skip_to_close()
	}

	fn read_key<const N: usize>(
		&mut self,
		key_kind: u32,
		expected: u32,
	) -> Result<(u32, [f32; N]), ModelError> {
		let tick = self.scan.unsigned("key time")?;
		let values = self.scan.unsigned("key value count")?;
		if values != expected {
			return Err(ModelError::UnsupportedKey { key_kind, values });
		}
		Ok((tick, self.scan.floats::<N>("key value")?))
	}
}

fn empty_range(at: usize) -> std::ops::Range<u32> {
	at as u32..at as u32
}
