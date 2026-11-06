//! Choosing the view that draws: the one place the client names a renderer.
//!
//! Everything else in the client holds a `Box<dyn RenderView>` and the shared types of `pz-render-shared`. A new view is added
//! here and nowhere else.

use std::path::Path;
use std::sync::Arc;

use pz_render_shared::gpu::GpuContext;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::switches::resolve_render_settings;
use pz_render_shared::view::{RenderError, RenderView, WorldPainter};

use crate::options::Options;

/// Which view the player asked for (`--renderer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererKind {
	/// The isometric view that reproduces the vanilla look: the parity target and the default.
	Vanilla,
	/// The far-future enhanced view; only in a build with the `enhanced` cargo feature.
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
			other => Err(format!(
				"--renderer is one of {}, not {other:?}",
				RendererKind::NAMES
			)),
		}
	}
}

/// Creates the chosen view on a device.
pub fn choose_view<'a>(
	kind: RendererKind,
	context: &'a GpuContext,
	install: &Path,
) -> Result<Box<dyn RenderView + 'a>, RenderError> {
	match kind {
		RendererKind::Vanilla => pz_render_vanilla::create_view(context, install),
		#[cfg(feature = "enhanced")]
		RendererKind::Enhanced => pz_render_enhanced::create_view(context, install),
		#[cfg(not(feature = "enhanced"))]
		RendererKind::Enhanced => Err(RenderError(
			"this build has no enhanced view (build with --features enhanced)".to_owned(),
		)),
	}
}

/// Creates the GPU half of the chosen view, for the scrolling picture.
pub fn choose_painter(
	kind: RendererKind,
	context: &GpuContext,
) -> Result<Arc<dyn WorldPainter>, RenderError> {
	match kind {
		RendererKind::Vanilla => Ok(pz_render_vanilla::create_painter(context)),
		#[cfg(feature = "enhanced")]
		RendererKind::Enhanced => pz_render_enhanced::create_painter(context),
		#[cfg(not(feature = "enhanced"))]
		RendererKind::Enhanced => Err(RenderError(
			"this build has no enhanced view (build with --features enhanced)".to_owned(),
		)),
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
