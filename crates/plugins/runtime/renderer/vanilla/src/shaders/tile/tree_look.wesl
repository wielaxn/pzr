// The look of a tree near the player (tree-fade.md TF9, TF12, TF14, TF15): the fade, the cut, the dissolve of Q297 and the outline.

import package::tile::globals::globals;
import package::tile::tree_mask::inside_the_zone;
import package::tile::tree_outline::tree_outline;
import package::tile::vertex::VertexOut;

// The alpha floor of a fading tree (tree-fade.md TF9).
const FADED_ALPHA: f32 = 0.05;

// A fixed noise in [0, 1) for one 2 by 2 cell of a sprite's texels (the cell size of the see-through picture's speckle). The cell is counted in the
// sprite's own texels, so the pattern belongs to the tree and does not slide when the camera moves.
fn cell_noise(texel: vec2<f32>) -> f32 {
    let cell = vec2<i32>(floor(texel * 0.5));
    var h = u32(cell.x) * 747796405u + u32(cell.y) * 2891336453u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h >> 8u) / 16777216.0;
}

// How far a fading value has come from its floor to 1: 0 at the floor, 1 when whole.
fn dissolve_level(value: f32) -> f32 {
    let floor_alpha = min(value, FADED_ALPHA);
    return clamp((value - floor_alpha) / (1.0 - floor_alpha), 0.0, 1.0);
}

// The colour and alpha of a pixel of a tree near the player (tree-fade.md TF12, TF14, TF15): a tree whose crown value is below 1 is drawn at the
// lower of the two values everywhere with no outline; otherwise the pixels inside the zone get the fade value and the dark outline, those
// outside are whole. A cut tree is drawn as its trunk piece (zone rules) and its crown piece (the lower of the two values, no outline).
// When the fade dissolves (Q297) a pixel is either whole or at the floor, by its noise against how far the value has come, and the outline
// stays on the pixels that are not whole yet.
fn tree_near_player(in: VertexOut, sprite: vec4<f32>, light: vec3<f32>) -> vec4<f32> {
    let fade = in.tree_a.x;
    let crown = in.tree_a.y;
    var factor = 1.0;
    var outline_here = 0.0;
    let in_pieces = in.tree_b.x > 0.5;
    let crown_piece = in_pieces && in.tree_b.x < 1.5;
    let dissolves = in.tree_b.y > 0.5;
    var ramp_value = 1.0;
    var ramping = false;
    if (crown_piece || (!in_pieces && crown < 1.0)) {
        ramp_value = min(crown, fade);
        ramping = true;
    } else if (in.tree_a.z > 0.5 && inside_the_zone(in.picture, in.tree_b.zw)) {
        ramp_value = fade;
        ramping = true;
        outline_here = in.tree_a.w;
    }
    factor = ramp_value;
    if (ramping && dissolves) {
        let whole = cell_noise(in.texel) < dissolve_level(ramp_value);
        factor = select(min(ramp_value, FADED_ALPHA), 1.0, whole);
        outline_here = select(outline_here, 0.0, whole);
    }
    let canopy_alpha = sprite.a * in.alpha * factor;
    let outline = tree_outline(in.texel, sprite.a) * outline_here;
    let alpha = outline + canopy_alpha * (1.0 - outline);
    let outline_colour = vec3<f32>(globals.outline.y);
    let colour = (outline_colour * outline + sprite.rgb * light * canopy_alpha * (1.0 - outline)) / max(alpha, 1e-6);
    return vec4<f32>(colour, alpha);
}
