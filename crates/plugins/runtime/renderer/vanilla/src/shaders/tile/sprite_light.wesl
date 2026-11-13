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

// A corner wall piece is two rectangles that meet in the middle of its picture: the left half is shaded between the left end's colours and the
// apex colours, the right half between the apex colours and the right end's. The corners list the two ends (top left, top right, bottom right,
// bottom left), `apex` the colours where the halves meet (top, bottom); the third word's top byte carries the mark.
const SPLIT_MARK: u32 = 1u;

fn split_rectangle_light(corners: vec4<u32>, apex: vec2<u32>, at: vec2<f32>) -> vec3<f32> {
    let apex_top = corner_colour(apex.x);
    let apex_bottom = corner_colour(apex.y);
    if (at.x < 0.5) {
        let across = at.x * 2.0;
        let top = mix(corner_colour(corners.x), apex_top, across);
        let bottom = mix(corner_colour(corners.w), apex_bottom, across);
        return mix(top, bottom, at.y);
    }
    let across = (at.x - 0.5) * 2.0;
    let top = mix(apex_top, corner_colour(corners.y), across);
    let bottom = mix(apex_bottom, corner_colour(corners.z), across);
    return mix(top, bottom, at.y);
}

// The place is interpolated between the corners of the quad, and the interpolation's rounding depends on the picture the quad is drawn in (a canvas
// and the window over it differ in the last bits). Rounded to a 4096th the place is the same in both: a floor's place over its diamond is a
// multiple of a 256th and is kept exactly, and the colour moves by less than a thirtieth of a level.
const PLACE_STEPS: f32 = 4096.0;

fn sprite_light(corners: vec4<u32>, apex: vec2<u32>, interpolated_at: vec2<f32>) -> vec3<f32> {
    let at = round(interpolated_at * PLACE_STEPS) / PLACE_STEPS;
    if ((corners.x >> 24u) == DIAMOND_MARK) {
        return diamond_light(corners, at);
    }
    if ((corners.z >> 24u) == SPLIT_MARK) {
        return split_rectangle_light(corners, apex, at);
    }
    return rectangle_light(corners, at);
}
