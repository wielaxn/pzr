//! A short text a part keeps (a bandage's kind, a splint's item, the name of the player treating it), held in a fixed buffer so that the injuries of a
//! body stay plain `Copy` data.

/// The most bytes a short text keeps; a longer text is cut at a character boundary.
const MOST_BYTES: usize = 40;

/// A text of at most [`MOST_BYTES`] bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortText {
	bytes: [u8; MOST_BYTES],
	length: u8,
}

impl Default for ShortText {
	fn default() -> Self {
		ShortText {
			bytes: [0; MOST_BYTES],
			length: 0,
		}
	}
}

impl ShortText {
	/// The text, cut to what fits.
	pub fn new(text: &str) -> ShortText {
		let mut end = text.len().min(MOST_BYTES);
		while !text.is_char_boundary(end) {
			end -= 1;
		}
		let mut bytes = [0; MOST_BYTES];
		bytes[..end].copy_from_slice(&text.as_bytes()[..end]);
		ShortText {
			bytes,
			length: end as u8,
		}
	}

	pub fn as_str(&self) -> &str {
		std::str::from_utf8(&self.bytes[..usize::from(self.length)]).unwrap_or_default()
	}

	pub fn is_empty(&self) -> bool {
		self.length == 0
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_short_text_keeps_what_fits_and_cuts_at_a_character() {
		assert_eq!(ShortText::new("Base.Bandage").as_str(), "Base.Bandage");
		assert!(ShortText::default().is_empty());
		let long = "é".repeat(30);
		let kept = ShortText::new(&long);
		assert_eq!(kept.as_str().len(), 40);
		assert!(kept.as_str().chars().all(|c| c == 'é'));
	}
}
