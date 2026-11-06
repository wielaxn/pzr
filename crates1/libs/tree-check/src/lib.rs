//! Placeholder of the new tree. It exists so that the second workspace has a member and so that a test proves the path
//! dependency on a crate of the old workspace builds, links and resolves its own workspace inheritance.

/// The SHA-256 of a text, through the shared `pz-core`.
pub fn fingerprint(text: &str) -> String {
	pz_core::hash::sha256_hex(text.as_bytes())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_shared_crate_of_the_old_tree_links_into_the_new_one() {
		assert_eq!(
			fingerprint(""),
			"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
		);
	}
}
