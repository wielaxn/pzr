//! Which view draws (`--renderer`) and the render rules the settings decide.

use pz_render_shared::rules::RenderRules;
use pz_render_shared::switches::resolve_render_settings;

use crate::logic::options::Options;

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

/// The render rules the settings file and the `--set` and `--profile` pairs decide. With nothing written down the profile is
/// `faithful-cosmetic`: the stock picture's content with the cleaner look. `--profile faithful` gives the stock picture.
pub fn render_rules(options: &Options) -> Result<RenderRules, String> {
	let file_text = match &options.settings_file {
		Some(path) => Some(
			std::fs::read_to_string(path)
				.map_err(|e| format!("cannot read {}: {e}", path.display()))?,
		),
		None => None,
	};
	let settings = resolve_render_settings(file_text.as_deref(), &options.settings)
		.map_err(|e| e.to_string())?;
	Ok(RenderRules::from_settings(&settings))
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
