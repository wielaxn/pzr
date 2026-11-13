//! A native category and the stock category it also appears under, if any.

use crate::stock_category::StockCategory;

/// What a log call is about. The name is the native category, a dotted path (`net.packet`); `stock` is the stock category the same line is
/// also written under in the compat set, set only where the stock logs the same thing (spec section G). A call with no stock
/// category goes to the native set only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Category {
	name: &'static str,
	stock: Option<StockCategory>,
}

impl Category {
	/// A category the stock has nothing like.
	pub const fn native_only(name: &'static str) -> Category {
		Category { name, stock: None }
	}

	/// A category whose name the table of stock categories lists as the native name of one of them. Fails to compile when it does not.
	pub const fn mapped(name: &'static str) -> Category {
		match StockCategory::by_native_name(name) {
			Some(stock) => Category {
				name,
				stock: Some(stock),
			},
			None => panic!("no stock category maps to this native name"),
		}
	}

	/// A category that writes to the stock category of that stock name. Fails to compile when there is none.
	pub const fn also_stock(name: &'static str, stock_name: &str) -> Category {
		match StockCategory::by_name(stock_name) {
			Some(stock) => Category {
				name,
				stock: Some(stock),
			},
			None => panic!("unknown stock category name"),
		}
	}

	/// The native name.
	pub const fn name(&self) -> &'static str {
		self.name
	}

	/// The stock category the lines also go to, if any.
	pub const fn stock(&self) -> Option<StockCategory> {
		self.stock
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const NET: Category = Category::mapped("net");
	const ARGS: Category = Category::also_stock("engine.args", "General");
	const PATH: Category = Category::native_only("nav.path");

	#[test]
	fn a_mapped_category_knows_its_stock_one() {
		assert_eq!(NET.stock().unwrap().name(), "Network");
	}

	#[test]
	fn a_sub_category_can_name_its_stock_category() {
		assert_eq!(ARGS.stock().unwrap().name(), "General");
		assert_eq!(ARGS.name(), "engine.args");
	}

	#[test]
	fn a_native_only_category_has_no_stock_one() {
		assert_eq!(PATH.stock(), None);
	}
}
