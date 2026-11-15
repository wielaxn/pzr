//! How far a character got in each book it reads, by the book's full type (`getAlreadyReadPages`).

/// The pages read so far per title. A title never read counts 0 pages; a book that is read again starts from this page (spec timed-actions TA53).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AlreadyReadPages {
	titles: Vec<(String, i32)>,
}

impl AlreadyReadPages {
	pub fn pages(
		&self,
		title: &str,
	) -> i32 {
		self.titles.iter().find(|(held, _)| held == title).map_or(0, |(_, pages)| *pages)
	}

	pub fn set_pages(
		&mut self,
		title: &str,
		pages: i32,
	) {
		match self.titles.iter_mut().find(|(held, _)| held == title) {
			Some(entry) => entry.1 = pages,
			None => self.titles.push((title.to_owned(), pages)),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_title_never_read_counts_no_pages_and_a_set_count_is_kept() {
		let mut read = AlreadyReadPages::default();
		assert_eq!(read.pages("Base.BookCarpentry1"), 0);
		read.set_pages("Base.BookCarpentry1", 40);
		read.set_pages("Base.BookCarpentry1", 55);
		assert_eq!(read.pages("Base.BookCarpentry1"), 55);
		assert_eq!(read.pages("Base.BookFirstAid1"), 0);
	}
}
