// The world picture scaled up to the window by a whole number with square pixels, except the sprites the stock draws one by one (furniture,
// windows, whatever fades): those are read with a smooth filter at the window's resolution, over the ground beneath them
// (spec/render/edges-and-shadows.md E3a, E4; the stock's frames at zoom 0.5 and 0.25). The output goes through the final pass at the window's size.

// The world picture of the part (the late sprites and any body in it), the same before the bodies were drawn over it, and the late layer: the
// colour of the late sprites that cover a pixel, premultiplied by their alpha, with their alpha in the fourth channel.
@group(0) @binding(0) var world: texture_2d<f32>;
@group(0) @binding(1) var before_bodies: texture_2d<f32>;
@group(0) @binding(2) var late: texture_2d<f32>;

struct Settings {
    window: vec2<f32>,
    // the window pixels the picture sits right of its whole pixel
    phase: vec2<f32>,
}
@group(0) @binding(3) var<uniform> settings: Settings;

// A late texel at least this opaque hides what lies under it, so the ground there cannot be told from the picture.
const HIDES_GROUND: f32 = 0.98;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

fn clamped(at: vec2<i32>) -> vec2<i32> {
    return clamp(at, vec2<i32>(0, 0), vec2<i32>(textureDimensions(world)) - vec2<i32>(1, 1));
}

// The picture at a texel without its late sprites: the world picture with the late colour taken out of it (the late sprite is laid over the ground
// by premultiplied blending, so the ground is what is left once its share is taken away).
fn ground_under(at: vec2<i32>) -> vec3<f32> {
    let picture = textureLoad(world, at, 0).rgb;
    let sprite = textureLoad(late, at, 0);
    if (sprite.a >= HIDES_GROUND) {
        return picture;
    }
    return clamp((picture - sprite.rgb) / (1.0 - sprite.a), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(world));
    let scale = vec2<f32>(size) / settings.window;
    // the world picture's coordinates at the middle of this window pixel; the texel under it is the square-pixel reading
    let source = (position.xy + settings.phase) * scale;
    let nearest = clamped(vec2<i32>(floor(source)));
    let picture = textureLoad(world, nearest, 0);
    if (any(picture.rgb != textureLoad(before_bodies, nearest, 0).rgb)) {
        // a body is drawn here: it stays as drawn
        return vec4<f32>(picture.rgb, 1.0);
    }
    // the late layer read bilinearly (premultiplied colour and alpha interpolated together, which is the stock's weighting of colour by alpha)
    let corner = source - vec2<f32>(0.5);
    let first = vec2<i32>(floor(corner));
    let across = corner - floor(corner);
    var smooth_late = vec4<f32>(0.0);
    var clearest = nearest;
    var clearest_alpha = 2.0;
    for (var dy = 0; dy < 2; dy++) {
        for (var dx = 0; dx < 2; dx++) {
            let at = clamped(first + vec2<i32>(dx, dy));
            let texel = textureLoad(late, at, 0);
            let weight = select(1.0 - across.x, across.x, dx == 1) * select(1.0 - across.y, across.y, dy == 1);
            smooth_late += weight * texel;
            if (texel.a < clearest_alpha) {
                clearest_alpha = texel.a;
                clearest = at;
            }
        }
    }
    if (smooth_late.a <= 0.0) {
        return vec4<f32>(picture.rgb, 1.0);
    }
    // the ground the sprite's edge blends with: that of this texel, or of the clearest texel round the pixel where this one is covered
    let own = textureLoad(late, nearest, 0);
    var ground = picture.rgb;
    if (own.a < HIDES_GROUND) {
        ground = ground_under(nearest);
    } else if (clearest_alpha < HIDES_GROUND) {
        ground = ground_under(clearest);
    }
    // what the smooth reading changes against the square one is laid on the picture as it is, so whatever was drawn over the sprite (a lamp's glow,
    // a faint blade of grass) stays over it
    let smoothed = smooth_late.rgb + (1.0 - smooth_late.a) * ground;
    let squared = own.rgb + (1.0 - own.a) * ground;
    return vec4<f32>(clamp(picture.rgb + smoothed - squared, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
