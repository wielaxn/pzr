//! The reading order of a text model: header, vertex layout, vertices, triangles and, for a skinned file, bones, bind poses,
//! inverse bind poses, skin offsets and animations.

use super::lines::DataLines;
use super::{TextAnimation, TextAnimationFrame, TextBone, TextModel, VertexElement};
use crate::ModelError;

const SIGNATURE_STATIC: &str = "# Project Zomboid Mesh";
const SIGNATURE_SKINNED: &str = "# Project Zomboid Animated Mesh";
const NO_PARENT: i64 = -1;

/// Reads a text model.
pub fn read_text_model(bytes: &[u8]) -> Result<TextModel, ModelError> {
	let text = String::from_utf8_lossy(bytes);
	let mut lines = DataLines::new(&text);
	let skinned = read_signature(&mut lines)?;
	let mut model = TextModel {
		skinned,
		..TextModel::default()
	};
	let _version = lines.float("file version")?;
	model.name = lines.next("model name")?.to_owned();
	read_layout(&mut lines, &mut model)?;
	read_vertices(&mut lines, &mut model)?;
	read_triangles(&mut lines, &mut model)?;
	if model.skinned {
		read_skeleton(&mut lines, &mut model)?;
	}
	Ok(model)
}

fn read_signature(lines: &mut DataLines) -> Result<bool, ModelError> {
	match lines.first_line().map(str::trim) {
		Some(SIGNATURE_STATIC) => Ok(false),
		Some(SIGNATURE_SKINNED) => Ok(true),
		_ => Err(ModelError::WrongSignature {
			expected: "Project Zomboid text model",
		}),
	}
}

fn read_layout(lines: &mut DataLines, model: &mut TextModel) -> Result<(), ModelError> {
	let element_count = lines.unsigned("vertex element count")?;
	model.declared_stride_bytes = lines.unsigned("vertex size")?;
	for _ in 0..element_count {
		let _offset = lines.unsigned("vertex element offset")?;
		let name = lines.next("vertex element kind")?;
		let element = VertexElement::from_name(name)
			.ok_or_else(|| lines.unexpected("vertex element kind"))?;
		model.elements.push(element);
	}
	Ok(())
}

fn read_vertices(lines: &mut DataLines, model: &mut TextModel) -> Result<(), ModelError> {
	let count = lines.unsigned("vertex count")? as usize;
	for _ in 0..count {
		for index in 0..model.elements.len() {
			read_vertex_element(lines, model, model.elements[index])?;
		}
	}
	Ok(())
}

fn read_vertex_element(
	lines: &mut DataLines,
	model: &mut TextModel,
	element: VertexElement,
) -> Result<(), ModelError> {
	match element {
		VertexElement::Position => model.positions.push(lines.floats("vertex position")?),
		VertexElement::Normal => model.normals.push(lines.floats("vertex normal")?),
		VertexElement::Tangent => model.tangents.push(lines.floats("vertex tangent")?),
		VertexElement::TextureCoord => model
			.texture_coords
			.push(lines.floats("texture coordinate")?),
		VertexElement::BlendWeight => model.blend_weights.push(lines.floats("blend weights")?),
		VertexElement::BlendIndex => model.blend_indices.push(lines.unsigneds("blend indices")?),
	}
	Ok(())
}

fn read_triangles(lines: &mut DataLines, model: &mut TextModel) -> Result<(), ModelError> {
	let count = lines.unsigned("triangle count")? as usize;
	for _ in 0..count {
		for corner in lines.unsigneds::<3>("triangle")? {
			if corner as usize >= model.positions.len() {
				return Err(lines.unexpected("triangle corner beyond the vertices"));
			}
			model.indices.push(corner);
		}
	}
	Ok(())
}

fn read_skeleton(lines: &mut DataLines, model: &mut TextModel) -> Result<(), ModelError> {
	let bone_count = lines.unsigned("bone count")? as usize;
	for _ in 0..bone_count {
		let _index = lines.unsigned("bone index")?;
		let parent: i64 = lines
			.next("bone parent")?
			.parse()
			.map_err(|_| lines.bad_number("bone parent"))?;
		let name = lines.next("bone name")?.to_owned();
		let parent = (parent != NO_PARENT).then_some(parent as usize);
		model.bones.push(TextBone { name, parent });
	}
	model.bind_poses = read_matrices(lines, bone_count, "bind pose")?;
	model.inverse_bind_poses = read_matrices(lines, bone_count, "inverse bind pose")?;
	if lines.has_more() {
		model.skin_offsets = read_matrices(lines, bone_count, "skin offset")?;
	}
	if lines.has_more() {
		read_animations(lines, model)?;
	}
	Ok(())
}

fn read_matrices(
	lines: &mut DataLines,
	count: usize,
	what: &'static str,
) -> Result<Vec<[f32; 16]>, ModelError> {
	let mut out = Vec::with_capacity(count);
	for _ in 0..count {
		let _bone = lines.unsigned(what)?;
		out.push(lines.matrix(what)?);
	}
	Ok(out)
}

fn read_animations(lines: &mut DataLines, model: &mut TextModel) -> Result<(), ModelError> {
	let count = lines.unsigned("animation count")?;
	for _ in 0..count {
		let name = lines.next("animation name")?.to_owned();
		let duration_seconds = lines.float("animation duration")?;
		let frame_count = lines.unsigned("animation frame count")?;
		let mut frames = Vec::new();
		for _ in 0..frame_count {
			frames.push(read_animation_frame(lines)?);
		}
		model.animations.push(TextAnimation {
			name,
			duration_seconds,
			frames,
		});
	}
	Ok(())
}

fn read_animation_frame(lines: &mut DataLines) -> Result<TextAnimationFrame, ModelError> {
	Ok(TextAnimationFrame {
		bone: lines.unsigned("frame bone")? as usize,
		bone_name: lines.next("frame bone name")?.to_owned(),
		seconds: lines.float("frame time")?,
		translation: lines.floats("frame translation")?,
		rotation: lines.floats("frame rotation")?,
	})
}
