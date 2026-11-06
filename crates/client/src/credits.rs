//! The credit lines the client shows. FMOD is used from the player's own game install, loaded at run time and never
//! shipped, but its licence asks for its credit wherever it is in use (docs/legal-notes.md, "FMOD (2026-11-04)").
//!
//! The client has no About screen yet, so the lines are printed by `--credits` and, when FMOD is running, once at start.
//! The screen, when it comes, shows [`credit_lines`].

/// The FMOD credit line (wording from the installed game's own credit text and FMOD's attribution rule, to confirm with
/// FMOD's current terms).
pub const FMOD_CREDIT: &str = "FMOD Studio by Firelight Technologies Pty Ltd";

/// Every credit line of the client, in the order a credits screen shows them.
pub fn credit_lines() -> Vec<&'static str> {
	vec![FMOD_CREDIT]
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_credits_name_fmod_and_its_maker() {
		let lines = credit_lines();
		assert!(lines.iter().any(|line| line.contains("FMOD Studio")));
		assert!(
			lines
				.iter()
				.any(|line| line.contains("Firelight Technologies Pty Ltd"))
		);
	}
}
