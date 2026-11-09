/// What stands at the next position of a DirectX text file between data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BlockHeader<'a> {
	/// A closing brace: the enclosing block ends here.
	Close,
	/// A block opens: `kind [name] {` (the opening brace is consumed).
	Block { kind: &'a [u8], name: &'a [u8] },
	/// A reference to a block defined elsewhere: `{ name }` (the closing brace is consumed).
	Reference { name: &'a [u8] },
	/// The end of the file.
	End,
}
