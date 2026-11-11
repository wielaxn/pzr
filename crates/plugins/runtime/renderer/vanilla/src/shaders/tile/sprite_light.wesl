// The colour a sprite is multiplied by (lighting-draw.md LD1 to LD3): four corner colours that the picture shades between.
//
// The corners come packed, one word each with red in the low byte, then green and blue. A light on the sprite's rectangle lists them top left,
// top right, bottom right, bottom left and shades them bilinearly over the rectangle (a wall). A light on a floor tile lists them top (the square's
// north-west corner), right (north-east), bottom (south-east) and left (south-west), is marked by a 1 in the top byte of the first word, and shades
// over the tile's diamond as the two triangles a quad of that order is split into, the diagonal running from the top to the bottom corner.

const DIAMOND_MARK: u32 = 1u;

fn corner_colour(packed: u32) -> vec3<f32> {
    return unpack4x8unorm(packed).rgb;
}

// `at` is the pixel's place over the rectangle, 0 to 1 across and down.
fn rectangle_light(corners: vec4<u32>, at: vec2<f32>) -> vec3<f32> {
    let top = mix(corner_colour(corners.x), corner_colour(corners.y), at.x);
    let bottom = mix(corner_colour(corners.w), corner_colour(corners.z), at.x);
    return mix(top, bottom, at.y);
}

// `at` is the pixel's place over the tile's 128 by 64 diamond, 0 to 1 across and down: u runs from the top corner to the right one, v from the top
// corner to the left one. FLOOR_SPLIT chooses how the four corner colours are shaded: 0 two triangles cut from the top to the bottom corner, 1 two
// triangles cut from the left to the right corner, 2 bilinear in u and v.
const FLOOR_SPLIT: u32 = 1u;

fn diamond_light(corners: vec4<u32>, at: vec2<f32>) -> vec3<f32> {
    let u = at.x + at.y - 0.5;
    let v = at.y - at.x + 0.5;
    let top = corner_colour(corners.x);
    let right = corner_colour(corners.y);
    let bottom = corner_colour(corners.z);
    let left = corner_colour(corners.w);
    if (FLOOR_SPLIT == 2u) {
        return mix(mix(top, right, u), mix(left, bottom, u), v);
    }
    if (FLOOR_SPLIT == 1u) {
        if (u + v <= 1.0) {
            return top + (right - top) * u + (left - top) * v;
        }
        return bottom + (left - bottom) * (1.0 - u) + (right - bottom) * (1.0 - v);
    }
    if (u >= v) {
        return top + (right - top) * u + (bottom - right) * v;
    }
    return top + (left - top) * v + (bottom - left) * u;
}

fn sprite_light(corners: vec4<u32>, at: vec2<f32>) -> vec3<f32> {
    if ((corners.x >> 24u) == DIAMOND_MARK) {
        return diamond_light(corners, at);
    }
    return rectangle_light(corners, at);
}
