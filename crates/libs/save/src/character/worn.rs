//! A container with the clothing worn from it, as bodies and mannequins save it
//! (spec save.corpse.001 K2, save.mannequin.001 M1).

use crate::error::SaveResult;
use crate::item::{Container, ItemKindSource};
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::Writer;

/// The most worn or attached items a body saves.
pub const MAX_WORN_ITEMS: usize = 127;

/// A body location and the position of the item worn or attached there in the container's saved order.
#[derive(Debug, Clone, PartialEq)]
pub struct WornItem {
	/// The body location (`base:tshirt`, `Belt Left`).
	pub location: SaveString,
	/// Position in the container's saved item order; -1 for an attached item outside the container.
	pub index: i16,
}

impl WornItem {
	pub(crate) fn read_list(reader: &mut Reader) -> SaveResult<Vec<Self>> {
		reader.list_u8(|r| {
			Ok(Self {
				location: r.text()?,
				index: r.i16()?,
			})
		})
	}

	pub(crate) fn write_list(
		writer: &mut Writer,
		items: &[Self],
		what: &'static str,
	) -> SaveResult<()> {
		if items.len() > MAX_WORN_ITEMS {
			return Err(crate::writer::too_many(what, items.len()));
		}
		writer.list_u8(items, what, |w, item| {
			w.text(&item.location)?;
			w.i16(item.index);
			Ok(())
		})
	}
}

/// What a body or mannequin carries: its container and the items worn from it.
#[derive(Debug, Clone, PartialEq)]
pub struct CarriedItems {
	/// The container's id (-1 in every file seen).
	pub container_id: i32,
	/// Everything carried.
	pub container: Container,
	/// The items worn, by position in the container.
	pub worn: Vec<WornItem>,
}

impl CarriedItems {
	pub(crate) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		Ok(Self {
			container_id: reader.i32()?,
			container: Container::read(reader, kinds)?,
			worn: WornItem::read_list(reader)?,
		})
	}

	pub(crate) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(self.container_id);
		self.container.write(writer)?;
		WornItem::write_list(writer, &self.worn, "worn items")
	}
}
