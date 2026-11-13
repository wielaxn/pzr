//! String comparison usable in `const` code (the category constants look names up at compile time).

/// True when the two strings are equal.
pub(crate) const fn same(a: &str, b: &str) -> bool {
	let (a, b) = (a.as_bytes(), b.as_bytes());
	if a.len() != b.len() {
		return false;
	}
	let mut i = 0;
	while i < a.len() {
		if a[i] != b[i] {
			return false;
		}
		i += 1;
	}
	true
}

#[cfg(test)]
mod tests {
	use super::same;

	#[test]
	fn equal_and_different_strings() {
		assert!(same("net", "net"));
		assert!(!same("net", "nets"));
		assert!(!same("net", "nex"));
	}
}
