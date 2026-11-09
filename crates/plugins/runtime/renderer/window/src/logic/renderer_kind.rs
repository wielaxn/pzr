//! Which view draws (`--renderer`).

/// Which view the player asked for (`--renderer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererKind {
	/// The isometric view that reproduces the vanilla look: the parity target and the default.
	Vanilla,
	/// The far-future enhanced view; it is a placeholder in this tree, so asking for it is an error when the window opens.
	Enhanced,
}

impl RendererKind {
	/// The words of `--renderer`.
	pub const NAMES: &'static str = "vanilla, enhanced";

	/// The word `--renderer` takes for this view.
	pub fn name(self) -> &'static str {
		match self {
			RendererKind::Vanilla => "vanilla",
			RendererKind::Enhanced => "enhanced",
		}
	}

	/// Reads the value of `--renderer`.
	pub fn parse(text: &str) -> Result<RendererKind, String> {
		match text {
			"vanilla" => Ok(RendererKind::Vanilla),
			"enhanced" => Ok(RendererKind::Enhanced),
			other => Err(format!("--renderer is one of {}, not {other:?}", RendererKind::NAMES)),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_renderer_option_names_the_views() {
		assert_eq!(RendererKind::parse("vanilla"), Ok(RendererKind::Vanilla));
		assert_eq!(RendererKind::parse("enhanced"), Ok(RendererKind::Enhanced));
		assert!(RendererKind::parse("opengl").is_err());
	}
}
