/// A 4x4 matrix as the files write it: sixteen numbers, row by row.
///
/// In the DirectX text files the matrices are in the row-vector convention: a point is a row that is multiplied from the left, so
/// the translation is the last row (elements 12 to 14). Nothing is transposed by the readers; the skeleton maths converts.
pub type Matrix4 = [f32; 16];

/// The identity matrix.
pub const IDENTITY_MATRIX: Matrix4 = [
	1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
