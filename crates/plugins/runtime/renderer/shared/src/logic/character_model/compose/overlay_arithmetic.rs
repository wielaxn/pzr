//! The arithmetic of a dirt or blood layer: the overlay picture drawn through the part's mask with an intensity. spec: render.models.materials.001
//! MM9. The numbers are those of the install's `overlayMask.frag` (blood) and `dirtMask.frag` (dirt), which a test reads at run time.

/// The red the blood overlay is set to before the layer is made (`bloodDark`, the default of the blood shader's uniform).
pub const BLOOD_DARK: f32 = 0.73;
/// The curve both pictures' alpha go through: `1 - (1 - x)^3`.
const ALPHA_CURVE_POWER: i32 = 3;
/// How far an intensity above 1 still adds to the layer (the clamp of `intensity - 1`).
pub const MOST_EXTRA_INTENSITY: f32 = 0.6;

/// One texel of a layer: the colour already multiplied by the alpha, and the alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerTexel {
	pub premultiplied_rgb: [f32; 3],
	pub alpha: f32,
}

/// Which of the two shaders makes the layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind {
	Blood,
	Dirt,
}

/// `1 - (1 - x)^3`.
fn alpha_curve(alpha: f32) -> f32 {
	1.0 - (1.0 - alpha).powi(ALPHA_CURVE_POWER)
}

/// The alpha of a layer from the overlay's alpha and the mask's alpha (both 0 to 1) at an intensity (above 1 the layer still thickens by up to
/// `0.6` of the mask). An intensity of 0 or less gives no layer.
pub fn layer_alpha(
	overlay_alpha: f32,
	mask_alpha: f32,
	intensity: f32,
) -> f32 {
	let clamped = intensity.clamp(0.0, 1.0);
	if clamped <= 0.0 {
		return 0.0;
	}
	let mask = alpha_curve(mask_alpha);
	let extra = (intensity - 1.0).clamp(0.0, MOST_EXTRA_INTENSITY);
	let thick = (alpha_curve(overlay_alpha) * mask + mask * extra).clamp(0.0, 1.0);
	(thick - (1.0 - clamped)).clamp(0.0, 1.0) / clamped
}

/// One texel of a layer: the overlay's colour (its red set to `bloodDark` for blood) times the layer's alpha, and that alpha.
pub fn layer_texel(
	kind: LayerKind,
	overlay_rgba: [f32; 4],
	mask_alpha: f32,
	intensity: f32,
) -> LayerTexel {
	let alpha = layer_alpha(overlay_rgba[3], mask_alpha, intensity);
	let mut colour = [overlay_rgba[0], overlay_rgba[1], overlay_rgba[2]];
	if kind == LayerKind::Blood {
		colour[0] = BLOOD_DARK;
	}
	LayerTexel {
		premultiplied_rgb: colour.map(|channel| channel * alpha),
		alpha,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The values the install's blood and dirt shaders carry, read at run time; without an install the test does nothing.
	#[test]
	fn the_constants_are_the_ones_the_install_shaders_carry() {
		let Ok(install) = pz_core::local_config::oracle_install() else {
			return;
		};
		let read = |name: &str| std::fs::read_to_string(install.join("media/shaders").join(name));
		let (Ok(blood), Ok(dirt)) = (read("overlayMask.frag"), read("dirtMask.frag")) else {
			return;
		};
		assert!(blood.contains(&format!("uniform float bloodDark = {BLOOD_DARK};")), "bloodDark");
		for shader in [&blood, &dirt] {
			assert!(
				shader.contains("1 - pow(1 - col4.a, 3)")
					&& shader.contains("1 - pow(1 - colmask.a, 3)")
			);
			assert!(shader.contains(&format!("clamp(intensity2, 0, {MOST_EXTRA_INTENSITY})")));
			assert!(shader.contains("uniform float intensity = 1.0;"));
		}
		assert!(!dirt.contains("bloodDark"));
	}

	#[test]
	fn a_full_intensity_gives_the_curved_overlay_through_the_curved_mask() {
		let curved = |x: f32| 1.0 - (1.0 - x).powi(3);
		let alpha = layer_alpha(0.5, 0.8, 1.0);
		assert!((alpha - curved(0.5) * curved(0.8)).abs() < 1e-6, "{alpha}");
		assert_eq!(layer_alpha(1.0, 1.0, 1.0), 1.0);
		assert_eq!(layer_alpha(0.7, 0.0, 1.0), 0.0);
	}

	#[test]
	fn a_lower_intensity_thins_the_layer_and_an_intensity_above_one_thickens_it_up_to_the_cap() {
		let full = layer_alpha(0.5, 1.0, 1.0);
		let half = layer_alpha(0.5, 1.0, 0.5);
		assert!(half < full && half >= 0.0);
		let thick = layer_alpha(0.0, 1.0, 1.6);
		assert!((thick - MOST_EXTRA_INTENSITY).abs() < 1e-6, "{thick}");
		assert_eq!(layer_alpha(0.0, 1.0, 5.0), thick);
		assert_eq!(layer_alpha(1.0, 1.0, 0.0), 0.0);
	}

	#[test]
	fn the_intensity_formula_matches_the_shader_by_hand() {
		// overlay alpha 0.2, mask alpha 0.5, intensity 0.5: a = 0.488, m = 0.875, thick = 0.427, minus 0.5 is below 0
		assert_eq!(layer_alpha(0.2, 0.5, 0.5), 0.0);
		// overlay alpha 1, mask alpha 1, intensity 0.5: thick 1, minus 0.5, divided by 0.5
		assert!((layer_alpha(1.0, 1.0, 0.5) - 1.0).abs() < 1e-6);
		// overlay alpha 0.8, mask alpha 0.8, intensity 0.75: a = m = 0.992, thick = 0.984064, minus 0.25, divided by 0.75
		let expected = (0.992f32 * 0.992 - 0.25) / 0.75;
		assert!((layer_alpha(0.8, 0.8, 0.75) - expected).abs() < 1e-5);
	}

	#[test]
	fn blood_sets_the_red_and_dirt_keeps_it_and_both_premultiply() {
		let overlay = [0.2, 0.4, 0.6, 1.0];
		let blood = layer_texel(LayerKind::Blood, overlay, 1.0, 1.0);
		assert_eq!(blood.premultiplied_rgb, [BLOOD_DARK, 0.4, 0.6]);
		let dirt = layer_texel(LayerKind::Dirt, overlay, 1.0, 0.5);
		assert!((dirt.alpha - 1.0).abs() < 1e-6 && (dirt.premultiplied_rgb[0] - 0.2).abs() < 1e-6);
		let thin = layer_texel(LayerKind::Dirt, overlay, 0.5, 0.5);
		assert!((thin.premultiplied_rgb[1] - 0.4 * thin.alpha).abs() < 1e-6);
	}
}
