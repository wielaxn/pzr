//! Reading a binary glTF 2.0 file: the first mesh with its skin, the nodes, the animation clips and the embedded texture.

use serde_json::Value;

const GLB_MAGIC: &[u8; 4] = b"glTF";
const JSON_CHUNK: u32 = 0x4E4F_534A;
const BIN_CHUNK: u32 = 0x004E_4942;
const HEADER_BYTES: usize = 12;
const CHUNK_HEADER_BYTES: usize = 8;

const COMPONENT_U8: u64 = 5121;
const COMPONENT_U16: u64 = 5123;
const COMPONENT_U32: u64 = 5125;
const COMPONENT_F32: u64 = 5126;

/// A node of the skeleton: its local transform and its parent.
#[derive(Debug, Clone)]
pub struct Node {
	pub translation: [f32; 3],
	/// x, y, z, w.
	pub rotation: [f32; 4],
	pub scale: [f32; 3],
	pub parent: Option<usize>,
}

/// What a channel of a clip moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
	Translation,
	Rotation,
	Scale,
}

/// The values of one node property over time.
#[derive(Debug, Clone)]
pub struct Channel {
	pub node: usize,
	pub target: Target,
	pub times: Vec<f32>,
	/// Three or four numbers per key, flat.
	pub values: Vec<f32>,
	/// Whether the value holds until the next key (`STEP`) instead of blending.
	pub holds: bool,
}

/// A named animation.
#[derive(Debug, Clone)]
pub struct Clip {
	pub name: String,
	pub channels: Vec<Channel>,
}

/// The joints of the skin and the matrices that bring the mesh into each joint's space (column-major).
#[derive(Debug, Clone)]
pub struct Skin {
	pub joints: Vec<usize>,
	pub inverse_bind: Vec<[f32; 16]>,
}

/// A skinned mesh with its texture.
#[derive(Debug, Clone)]
pub struct Mesh {
	pub positions: Vec<[f32; 3]>,
	pub uvs: Vec<[f32; 2]>,
	pub joints: Vec<[u16; 4]>,
	pub weights: Vec<[f32; 4]>,
	pub indices: Vec<u32>,
	pub nodes: Vec<Node>,
	pub skin: Option<Skin>,
	pub clips: Vec<Clip>,
	/// The PNG file of the mesh's colour texture, as embedded in the model file.
	pub texture_png: Vec<u8>,
}

/// Reads a model file; the error says what is missing.
pub fn read_glb(bytes: &[u8]) -> Result<Mesh, String> {
	let (json_text, binary) = split_chunks(bytes)?;
	let json: Value = serde_json::from_slice(json_text).map_err(|e| format!("model JSON: {e}"))?;
	let reader = Reader {
		json: &json,
		binary,
	};
	let primitive = json["meshes"][0]["primitives"][0].clone();
	let attribute = |name: &str| primitive["attributes"][name].as_u64().map(|i| i as usize);
	let positions = reader.vec3s(attribute("POSITION").ok_or("model has no positions")?)?;
	let count = positions.len();
	let uvs = match attribute("TEXCOORD_0") {
		Some(i) => reader.numbers(i, 2)?.chunks(2).map(|c| [c[0], c[1]]).collect(),
		None => vec![[0.0; 2]; count],
	};
	let joints = match attribute("JOINTS_0") {
		Some(i) => reader
			.numbers(i, 4)?
			.chunks(4)
			.map(|c| [c[0] as u16, c[1] as u16, c[2] as u16, c[3] as u16])
			.collect(),
		None => vec![[0; 4]; count],
	};
	let weights = match attribute("WEIGHTS_0") {
		Some(i) => reader.numbers(i, 4)?.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(),
		None => vec![[1.0, 0.0, 0.0, 0.0]; count],
	};
	let index_accessor = primitive["indices"].as_u64().ok_or("model has no indices")? as usize;
	let indices = reader.numbers(index_accessor, 1)?.into_iter().map(|v| v as u32).collect();
	Ok(Mesh {
		positions,
		uvs,
		joints,
		weights,
		indices,
		nodes: read_nodes(&json),
		skin: read_skin(&json, &reader)?,
		clips: read_clips(&json, &reader)?,
		// a mesh made to be skinned with another picture (a runtime door) has no texture of its own
		texture_png: reader.image(0).unwrap_or_default(),
	})
}

fn split_chunks(bytes: &[u8]) -> Result<(&[u8], &[u8]), String> {
	if bytes.len() < HEADER_BYTES || &bytes[..4] != GLB_MAGIC {
		return Err("not a binary glTF file".to_owned());
	}
	let (mut json, mut binary) = (None, &bytes[0..0]);
	let mut at = HEADER_BYTES;
	while at + CHUNK_HEADER_BYTES <= bytes.len() {
		let length = u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes")) as usize;
		let kind = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().expect("four bytes"));
		let body = bytes
			.get(at + CHUNK_HEADER_BYTES..at + CHUNK_HEADER_BYTES + length)
			.ok_or("a chunk runs past the end of the file")?;
		match kind {
			JSON_CHUNK => json = Some(body),
			BIN_CHUNK => binary = body,
			_ => {}
		}
		at += CHUNK_HEADER_BYTES + length;
	}
	Ok((json.ok_or("model has no JSON chunk")?, binary))
}

fn read_nodes(json: &Value) -> Vec<Node> {
	let listed = json["nodes"].as_array().cloned().unwrap_or_default();
	let mut nodes: Vec<Node> = listed
		.iter()
		.map(|n| Node {
			translation: floats(&n["translation"], [0.0, 0.0, 0.0]),
			rotation: floats(&n["rotation"], [0.0, 0.0, 0.0, 1.0]),
			scale: floats(&n["scale"], [1.0, 1.0, 1.0]),
			parent: None,
		})
		.collect();
	for (index, node) in listed.iter().enumerate() {
		for child in node["children"].as_array().into_iter().flatten().filter_map(Value::as_u64) {
			if let Some(child) = nodes.get_mut(child as usize) {
				child.parent = Some(index);
			}
		}
	}
	nodes
}

fn floats<const N: usize>(
	value: &Value,
	default: [f32; N],
) -> [f32; N] {
	let Some(list) = value.as_array() else {
		return default;
	};
	let mut out = default;
	for (slot, v) in out.iter_mut().zip(list) {
		*slot = v.as_f64().unwrap_or(0.0) as f32;
	}
	out
}

fn read_skin(
	json: &Value,
	reader: &Reader<'_>,
) -> Result<Option<Skin>, String> {
	let skin = &json["skins"][0];
	let Some(joints) = skin["joints"].as_array() else {
		return Ok(None);
	};
	let joints: Vec<usize> = joints.iter().filter_map(Value::as_u64).map(|j| j as usize).collect();
	let matrices = match skin["inverseBindMatrices"].as_u64() {
		Some(i) => reader.numbers(i as usize, 16)?,
		None => Vec::new(),
	};
	let mut inverse_bind: Vec<[f32; 16]> =
		matrices.chunks(16).map(|c| c.try_into().expect("sixteen numbers")).collect();
	inverse_bind.resize(joints.len(), IDENTITY);
	Ok(Some(Skin {
		joints,
		inverse_bind,
	}))
}

/// The identity, column-major.
pub const IDENTITY: [f32; 16] =
	[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn read_clips(
	json: &Value,
	reader: &Reader<'_>,
) -> Result<Vec<Clip>, String> {
	let mut clips = Vec::new();
	for animation in json["animations"].as_array().into_iter().flatten() {
		let samplers = animation["samplers"].as_array().cloned().unwrap_or_default();
		let mut channels = Vec::new();
		for channel in animation["channels"].as_array().into_iter().flatten() {
			let Some(sampler) =
				samplers.get(channel["sampler"].as_u64().unwrap_or(u64::MAX) as usize)
			else {
				continue;
			};
			let target = match channel["target"]["path"].as_str() {
				Some("translation") => Target::Translation,
				Some("rotation") => Target::Rotation,
				Some("scale") => Target::Scale,
				_ => continue,
			};
			let per_key = if target == Target::Rotation {
				4
			} else {
				3
			};
			let input = sampler["input"].as_u64().ok_or("a sampler has no input")? as usize;
			let output = sampler["output"].as_u64().ok_or("a sampler has no output")? as usize;
			channels.push(Channel {
				node: channel["target"]["node"].as_u64().unwrap_or(0) as usize,
				target,
				times: reader.numbers(input, 1)?,
				values: reader.numbers(output, per_key)?,
				holds: sampler["interpolation"].as_str() == Some("STEP"),
			});
		}
		clips.push(Clip {
			name: animation["name"].as_str().unwrap_or_default().to_owned(),
			channels,
		});
	}
	Ok(clips)
}

struct Reader<'a> {
	json: &'a Value,
	binary: &'a [u8],
}

impl Reader<'_> {
	/// The bytes of a buffer view.
	fn view(
		&self,
		index: usize,
	) -> Result<(&[u8], usize), String> {
		let view = &self.json["bufferViews"][index];
		let start = view["byteOffset"].as_u64().unwrap_or(0) as usize;
		let length = view["byteLength"].as_u64().ok_or("a buffer view has no length")? as usize;
		let bytes =
			self.binary.get(start..start + length).ok_or("a buffer view runs past the data")?;
		Ok((bytes, view["byteStride"].as_u64().unwrap_or(0) as usize))
	}

	/// Every component of an accessor as a number, `width` components per element (a check against its type).
	fn numbers(
		&self,
		accessor: usize,
		width: usize,
	) -> Result<Vec<f32>, String> {
		let a = &self.json["accessors"][accessor];
		let count = a["count"].as_u64().ok_or("an accessor has no count")? as usize;
		let component = a["componentType"].as_u64().unwrap_or(0);
		let size = match component {
			COMPONENT_U8 => 1,
			COMPONENT_U16 => 2,
			COMPONENT_U32 | COMPONENT_F32 => 4,
			other => return Err(format!("component type {other} is not read")),
		};
		let (bytes, stride) =
			self.view(a["bufferView"].as_u64().ok_or("an accessor has no view")? as usize)?;
		let first = a["byteOffset"].as_u64().unwrap_or(0) as usize;
		let step = if stride == 0 {
			size * width
		} else {
			stride
		};
		let mut out = Vec::with_capacity(count * width);
		for element in 0..count {
			for part in 0..width {
				let at = first + element * step + part * size;
				let raw = bytes.get(at..at + size).ok_or("an accessor runs past its view")?;
				out.push(match component {
					COMPONENT_U8 => f32::from(raw[0]),
					COMPONENT_U16 => f32::from(u16::from_le_bytes([raw[0], raw[1]])),
					COMPONENT_U32 => u32::from_le_bytes(raw.try_into().expect("four bytes")) as f32,
					_ => f32::from_le_bytes(raw.try_into().expect("four bytes")),
				});
			}
		}
		Ok(out)
	}

	fn vec3s(
		&self,
		accessor: usize,
	) -> Result<Vec<[f32; 3]>, String> {
		Ok(self.numbers(accessor, 3)?.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
	}

	/// The PNG bytes of an embedded image.
	fn image(
		&self,
		index: usize,
	) -> Result<Vec<u8>, String> {
		let view = self.json["images"][index]["bufferView"]
			.as_u64()
			.ok_or("the model has no embedded texture")?;
		Ok(self.view(view as usize)?.0.to_vec())
	}
}
