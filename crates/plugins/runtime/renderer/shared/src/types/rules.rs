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
	/// spec objects.md D2a, models-scene.md MS22, Q272: a gate or fence door the stock draws from a 3D model shows the picture the model
	/// camera makes of it, not the flat sprite the artists made of the model. Off: the flat sprite.
	pub gates_from_model: bool,
	/// spec final-pass.md F2, Q063: the last pass mixes each pixel with its right and upper neighbours (weights 1/6). Off: the colour
	/// curve alone.
	pub final_pass_blends_neighbours: bool,
	/// spec final-pass.md S2, S2a, Q113: the world picture is scaled to the window the way the stock does for the zoom factor. Off: every
	/// zoom factor reads the zoom-1 picture by nearest neighbour, never a smooth filter.
	pub zoom_filter_is_the_stocks: bool,
	/// Whether the bodies of a picture and their ground shadows are drawn at the window's own resolution over the picture scaled to the window, as the stock
	/// draws its 3D bodies, and not into the picture before it is scaled. Not a profile's choice: set for the zoom of each picture by `rules_for_zoom` of the
	/// window (every level but 1 where the stock's averaging filter scales the picture, the whole magnifications where the picture is read by nearest and the profile
	/// asks for the sharp pixels). Off here, so a harness picture keeps its bodies in the picture.
	pub bodies_are_drawn_at_the_windows_scale: bool,
	/// spec edges-and-shadows.md E3a, E4 and the stock's frames at zoom 0.5 and 0.25 (Q344): furniture, windows and whatever is fading are drawn one
	/// by one at the window's scale with a smooth filter, while the chunk pictures stay square pixels, so zoomed in by a whole number these objects
	/// have smooth edges beside sharp tiles. On: the window reads the sprites of the late layers of the canvas with a smooth filter at its own
	/// resolution. Off: they are square pixels like everything else. Only where the picture is read by nearest (`zoom_filter_is_the_stocks` off):
	/// with the stock's smooth filter the whole picture is smooth already.
	pub late_objects_are_smooth_when_zoomed_in: bool,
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
	/// Q182: a view with no character (the viewer's free camera) cuts no wall and collapses no building: every roof and wall is drawn whole.
	/// Off: the camera stands in for a player, and the buildings in front of that stand-in are cut away as for a real player.
	pub free_camera_shows_whole_buildings: bool,
	/// spec edges-and-shadows.md E5: the dark outline of a faded tree is drawn on the leaf layer only; the bare branches under the leaves
	/// get none, as in the stock picture. On: the branches get the outline too (an extension the owner likes, off in `FAITHFUL`).
	pub tree_branches_get_outlines: bool,
	/// spec tree-fade.md TF13 to TF15, Q265: a tall tree (JUMBOXL, JUMBOXXL) loses its crown near a building, inside a room, when aiming at it and
	/// beside a vehicle: only its trunk piece is drawn. Off (the `clean` profile): a tall tree has the ordinary fade only and never loses its crown.
	pub tall_trees_lose_their_crown: bool,
	/// Q297: the fade of a tree near the player (in and out, and a new tree's fade-in) is drawn as a dissolve: each pixel of the picture inside the
	/// zone is whole or at the faded floor by a fixed noise against the fade value, so the tree dissolves as the value moves, instead of one alpha
	/// over the whole picture as in the stock picture. Off in `FAITHFUL`.
	pub tree_fade_dissolves: bool,
	/// Q300: the fade of a tree near the player runs at the lengths below (going out, coming in) instead of the stock's 0.70 s both ways. Off in
	/// `FAITHFUL`, which keeps 0.045 per unit of the frame multiplier exactly.
	pub tree_fade_is_quick: bool,
	/// Q300: the length of a fade going out (a tree becoming see-through), in milliseconds, when the fade is quick.
	pub tree_fade_out_millis: u32,
	/// Q300: the length of a fade coming in (a tree becoming whole, and a new tree appearing), in milliseconds, when the fade is quick.
	pub tree_fade_in_millis: u32,
	/// Q298, tree-fade.md TF11: a tree drawn for the first time (every tree of the map when a world is first drawn, in the stock's road trace)
	/// has crown value 0 and fades in over 44 frames, where it comes into view. Off (the `clean` profile): it comes whole.
	pub new_trees_fade_in: bool,
	/// Q299, tree-fade.md TF2: a tree whose square's middle is outside the window by more than the margins (about 100 units to the sides, 64
	/// above) is not drawn at all, though its crown may reach well into the window. Off (the `clean` profile): a tree is drawn whenever any of
	/// its picture is in the window.
	pub trees_are_culled_by_their_foot: bool,
	/// Q226, cutout-audit.md CO-L5: the roof pieces of the tile types `WestRoofB`, `WestRoofM` and `WestRoofT` on the camera's level, outside
	/// every building, inside a collapsed building's rectangle grown by one square, fade to alpha 0.05, as in the stock picture. Off (the
	/// `clean` profile): only the gutters and eaves of the `roofs_accents_` sheets fade, within two squares of it, on any level, so the whole
	/// roof stays drawn.
	pub roof_overhangs_fade_by_tile_type: bool,
	/// The played character is drawn as the placeholder capsule with a facing mark, standing at its feet, until the real model and animations
	/// exist (`logic/character`). The stock draws the 3D character; the parity harnesses and offscreen shots force this off (`FAITHFUL`).
	pub placeholder_character: bool,
	/// The played character is drawn as the stock body model (unclothed, in the bind pose until a pose is given) through the 3D pass, where the stock
	/// draws its clothed and animated one; when the model cannot be read the placeholder capsule stays. The parity harnesses and offscreen shots force this off
	/// (`FAITHFUL`).
	pub character_model_3d: bool,
	/// Q290, lighting-sky.md LS6: the sky light reaches the squares with the climate colour's red and blue channels exchanged, so a pure red
	/// climate colour lights the ground blue (and dawn reads warm, dusk cold, only because of it). Off (the `clean` profile): red lights red.
	pub sky_light_swaps_red_and_blue: bool,
	/// Q295, lighting-draw.md LD2: two of the four corner colours of a wall quad are nudged by 4.5 percent, so a wall at uniform light is not
	/// uniformly lit. Source only (open question LD-Q1). Off (the `clean` profile): the wall takes its vertex colours as they are.
	pub walls_nudge_their_corners: bool,
	/// Q333: a character above the highest glyph code of the font a text is drawn in takes its glyph from the Japanese, Chinese, Korean or Thai font of
	/// the install, at the same size level and on the same baseline, where the stock draws `?`. Drawing only: the measure of the text is the
	/// stock's. Off in `FAITHFUL`.
	pub fallback_glyph_font: bool,
	/// The hour of the day the sky light is made for, in hundredths of an hour (0 to 2,400), when a run fixes it (the setting that tests use,
	/// lighting-sky.md LS12). `None`: the picture asks the climate: the game's own when it gives one (`LiveClimate`), else a clear noon. A fixed hour wins over the game's climate.
	pub fixed_hour_hundredths: Option<u16>,
	/// The window client follows the scene file's debug option that switches the lighting off. The stock's own pictures of the controlled
	/// scenes were taken with it, and the window harness compares against them; a player's window lights the world whatever the scene says.
	/// Off in every profile: only the harness asks for it.
	pub scene_lighting_option_is_honoured: bool,
}

/// Q300: the starting lengths of the quick fade, for the owner to tune by eye: out 0.25 s, in 0.5 s.
pub const DEFAULT_QUICK_FADE_OUT_MILLIS: u32 = 250;
pub const DEFAULT_QUICK_FADE_IN_MILLIS: u32 = 500;

impl RenderRules {
	/// The stock picture: the rules the stock shows on, the fixes off.
	pub const FAITHFUL: RenderRules = RenderRules {
		trees_have_one_depth: true,
		faint_roof_edge_pixels_lose_to_the_south: false,
		west_doors_from_skin: true,
		gates_from_model: true,
		final_pass_blends_neighbours: true,
		zoom_filter_is_the_stocks: true,
		bodies_are_drawn_at_the_windows_scale: false,
		late_objects_are_smooth_when_zoomed_in: true,
		late_pass_reads_bilinear: false,
		late_pass_sits_lower: false,
		ground_cover_stays_behind_objects: false,
		depth_picture_holes_are_closed: false,
		translucent_objects_are_ordinary: false,
		free_camera_shows_whole_buildings: false,
		tree_branches_get_outlines: false,
		tall_trees_lose_their_crown: true,
		tree_fade_dissolves: false,
		trees_are_culled_by_their_foot: true,
		new_trees_fade_in: true,
		tree_fade_is_quick: false,
		tree_fade_out_millis: DEFAULT_QUICK_FADE_OUT_MILLIS,
		tree_fade_in_millis: DEFAULT_QUICK_FADE_IN_MILLIS,
		roof_overhangs_fade_by_tile_type: true,
		placeholder_character: false,
		character_model_3d: false,
		sky_light_swaps_red_and_blue: true,
		walls_nudge_their_corners: true,
		fallback_glyph_font: false,
		fixed_hour_hundredths: None,
		scene_lighting_option_is_honoured: false,
	};
}

impl Default for RenderRules {
	fn default() -> Self {
		RenderRules::FAITHFUL
	}
}
