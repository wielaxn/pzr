//! The renderer's separable rules: each quirk of the stock picture that the faithful (parity) renderer reproduces has its own switch
//! (`docs/design/parity-policy.md`, "Renderer bugs"; `docs/parity/fixes.md`), and each look-only improvement has one too.
//!
//! This struct is plain data. It holds no profile logic: [`crate::switches`] declares the switches for `pz-settings`, which decides
//! their values from the profile, the settings file and the command line, and [`RenderRules::from_settings`] copies the answers here.

/// One flag per rule. [`RenderRules::FAITHFUL`] is the picture the parity harnesses measure their limits on and force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderRules {
	/// spec draw-order.md O4c, ledger `render.order.tree.001`: every pixel of a tree sprite has one depth, its square's key plus 3.0.
	/// Off: a tree is ordered by its own depth picture like any other sprite.
	pub trees_have_one_depth: bool,
	/// spec draw-order.md O4b (d), Q082, ledger `render.order.ties.faint.001`: a faint pixel (alpha 1 to 254) of a roof-edge sprite that
	/// ties exactly in depth with the opaque pixel of the next tile south loses to it (the later drawn tile wins), so the faint pixel
	/// never cuts a hole in the next tile. Measured on the 28 eave pixels of `r_doorway`: the stock shows the southern pixel at 16 of
	/// them and the rule reproduces 16, while the roof-edge bias of O4b (b) alone reproduces 18, so the rule is a fix of the stock's
	/// holes, not the stock picture: off in `FAITHFUL`. Set by either the plain tie switch or the cosmetic exact-tie switch.
	pub faint_roof_edge_pixels_lose_to_the_south: bool,
	/// spec objects.md D2a, Q076, ledger `render.objects.door.001`: a closed west-edge door is drawn from its skin, the picture of the
	/// model the stock draws, not from its flat west sprite. Off: the flat (darker) sprite.
	pub west_doors_from_skin: bool,
	/// spec final-pass.md F2, Q063: the last pass mixes each pixel with its right and upper neighbours (weights 1/6). Off: the colour
	/// curve alone.
	pub final_pass_blends_neighbours: bool,
	/// spec final-pass.md S2, S2a, Q113: the world picture is scaled to the window the way the stock does for the zoom factor. Off: every
	/// zoom factor reads the zoom-1 picture by nearest neighbour, never a smooth filter.
	pub zoom_filter_is_the_stocks: bool,
	/// spec edges-and-shadows.md E4, Q081a: the objects of the late pass that the stock draws each frame are read with a bilinear filter
	/// that weights colour by alpha. An extra, off in every profile (the limits of `render_scene` are measured without it). Off: nearest,
	/// like the cached sprites. Alone it changes nothing visible (a bilinear read at a
	/// texel's centre is that texel); it softens the edges together with the shift below.
	pub late_pass_reads_bilinear: bool,
	/// spec edges-and-shadows.md E3, Q081b: those objects are placed 0.44 pixel lower than the whole-pixel place. Off: whole pixels.
	/// Read by nearest, the shifted picture is the unshifted one, so the softness needs the bilinear read too.
	pub late_pass_sits_lower: bool,
	/// Q114: ground cover (grass tufts and small plants) of one square never hides an object of the late pass standing on another square:
	/// it takes part in the depth test but leaves no depth behind. Off in `FAITHFUL`, where the blades cover the pallet's edge the way they
	/// do in the stock frame.
	pub ground_cover_stays_behind_objects: bool,
	/// Q070: a pixel that is opaque in a sprite but not drawn in its depth picture, and is surrounded by drawn depth pixels, is given the
	/// depth of its neighbours, so the wall behind no longer shows through it. Found by a rule when the atlas is built. Off in `FAITHFUL`.
	pub depth_picture_holes_are_closed: bool,
	/// Q115: furniture and other tiles whose geometry is `Translucent` are painted in square order with the ordinary objects, not in the
	/// late pass, so the faint edge pixels of grass on the squares in front of a crate cannot cut holes in it. Windows, doors, curtains
	/// and the fade near the player stay in the late pass. Look only; off in `FAITHFUL`, which keeps the stock order of objects.md T1.
	pub translucent_objects_are_ordinary: bool,
}

impl RenderRules {
	/// The stock picture: the rules the stock shows on, the fixes off.
	pub const FAITHFUL: RenderRules = RenderRules {
		trees_have_one_depth: true,
		faint_roof_edge_pixels_lose_to_the_south: false,
		west_doors_from_skin: true,
		final_pass_blends_neighbours: true,
		zoom_filter_is_the_stocks: true,
		late_pass_reads_bilinear: false,
		late_pass_sits_lower: false,
		ground_cover_stays_behind_objects: false,
		depth_picture_holes_are_closed: false,
		translucent_objects_are_ordinary: false,
	};
}

impl Default for RenderRules {
	fn default() -> Self {
		RenderRules::FAITHFUL
	}
}
