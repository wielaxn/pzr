//! Meshes: vertices, faces, normals, texture coordinates, materials and skin weights.

use super::block_header::BlockHeader;
use super::parser::{XParser, latin1};
use crate::ModelError;
use crate::types::{Mesh, Skin, SkinBone};

impl XParser<'_> {
	pub(super) fn read_mesh(
		&mut self,
		name: &[u8],
		frame: Option<usize>,
	) -> Result<(), ModelError> {
		let mut mesh = Mesh {
			name: latin1(name),
			frame,
			..Mesh::default()
		};
		self.read_vertices_and_faces(&mut mesh)?;
		loop {
			match self.scan.next_header()? {
				BlockHeader::Close => break,
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of a mesh",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Reference { .. } => {}
				BlockHeader::Block { kind, .. } => self.read_mesh_part(&mut mesh, kind)?,
			}
		}
		self.file.meshes.push(mesh);
		Ok(())
	}

	fn read_vertices_and_faces(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		let vertex_count = self.scan.count("vertex count")?;
		mesh.positions.reserve_exact(vertex_count);
		for _ in 0..vertex_count {
			mesh.positions.push(self.scan.floats::<3>("vertex")?);
		}
		mesh.face_count = self.scan.count("face count")? as u32;
		mesh.indices.reserve(mesh.face_count as usize * 3);
		for _ in 0..mesh.face_count {
			self.read_face(mesh, vertex_count)?;
		}
		Ok(())
	}

	/// Reads one face and appends its triangles (a polygon with more than three corners becomes a fan).
	fn read_face(&mut self, mesh: &mut Mesh, vertex_count: usize) -> Result<(), ModelError> {
		let corners = self.scan.count("face corner count")?;
		let mut first = 0;
		let mut previous = 0;
		for corner in 0..corners {
			let offset = self.scan.offset();
			let index = self.scan.unsigned("face corner")?;
			if index as usize >= vertex_count {
				return Err(ModelError::IndexOutOfRange {
					what: "face corner",
					offset,
				});
			}
			match corner {
				0 => first = index,
				1 => previous = index,
				_ => {
					mesh.indices.extend_from_slice(&[first, previous, index]);
					previous = index;
				}
			}
		}
		Ok(())
	}

	fn read_mesh_part(&mut self, mesh: &mut Mesh, kind: &[u8]) -> Result<(), ModelError> {
		match kind {
			b"MeshNormals" => self.read_normals(mesh),
			b"MeshTextureCoords" => self.read_texture_coords(mesh),
			b"MeshMaterialList" => self.read_material_list(mesh),
			b"XSkinMeshHeader" => self.read_skin_header(mesh),
			b"SkinWeights" => self.read_skin_weights(mesh),
			_ => self.scan.skip_to_close(),
		}
	}

	fn read_normals(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		let count = self.scan.count("normal count")?;
		mesh.normals.reserve_exact(count);
		for _ in 0..count {
			mesh.normals.push(self.scan.floats::<3>("normal")?);
		}
		self.scan.skip_to_close()
	}

	fn read_texture_coords(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		mesh.texture_coord_sets += 1;
		if mesh.texture_coord_sets == 1 {
			let count = self.scan.count("texture coordinate count")?;
			mesh.texture_coords.reserve_exact(count);
			for _ in 0..count {
				mesh.texture_coords
					.push(self.scan.floats::<2>("texture coordinate")?);
			}
		}
		self.scan.skip_to_close()
	}

	fn read_material_list(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		let _material_count = self.scan.unsigned("material count")?;
		let face_count = self.scan.count("face material count")?;
		mesh.face_materials.reserve_exact(face_count);
		for _ in 0..face_count {
			mesh.face_materials
				.push(self.scan.unsigned("face material")?);
		}
		loop {
			match self.scan.next_header()? {
				BlockHeader::Close => return Ok(()),
				BlockHeader::End => {
					return Err(ModelError::UnexpectedEnd {
						what: "closing brace of a material list",
						offset: self.scan.offset(),
					});
				}
				BlockHeader::Reference { name } => mesh.material_names.push(latin1(name)),
				BlockHeader::Block {
					kind: b"Material",
					name,
				} => {
					let name = self.read_material(name)?;
					mesh.material_names.push(name);
				}
				BlockHeader::Block { .. } => self.scan.skip_to_close()?,
			}
		}
	}

	fn read_skin_header(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		let max_per_vertex = self.scan.unsigned("most influences per vertex")?;
		let _max_per_face = self.scan.unsigned("most influences per face")?;
		let bone_count = self.scan.unsigned("skin bone count")?;
		let skin = mesh.skin.get_or_insert_with(Skin::default);
		skin.declared_max_influences = max_per_vertex;
		skin.declared_bone_count = bone_count;
		self.scan.skip_to_close()
	}

	fn read_skin_weights(&mut self, mesh: &mut Mesh) -> Result<(), ModelError> {
		let bone = latin1(self.scan.word("skin bone name")?);
		let count = self.scan.count("skin weight count")?;
		let mut vertices = Vec::with_capacity(count);
		for _ in 0..count {
			let offset = self.scan.offset();
			let vertex = self.scan.unsigned("skin vertex")?;
			if vertex as usize >= mesh.positions.len() {
				return Err(ModelError::IndexOutOfRange {
					what: "skin vertex",
					offset,
				});
			}
			vertices.push(vertex);
		}
		let mut weights = Vec::with_capacity(count);
		for _ in 0..count {
			weights.push(self.scan.float("skin weight")?);
		}
		let offset = self.scan.floats::<16>("skin offset matrix")?;
		self.scan.skip_to_close()?;
		mesh.skin
			.get_or_insert_with(Skin::default)
			.bones
			.push(SkinBone {
				bone,
				vertices,
				weights,
				offset,
			});
		Ok(())
	}
}
