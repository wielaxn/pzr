// The outline round the objects that have one (spec/render/object-highlight.md OH12, OH15), laid over the finished picture of the window in two passes.
//
// The first pass reads the canvas's outline layer (the silhouettes of the objects, each pixel the outline's drawn colour and a mark in the alpha) at the
// window's pixels, as the final pass reads the world picture, into a picture of the window's size. A window pixel is part of a silhouette when half of
// the picture pixels under it are. The second pass thickens that picture by the pixel profile of the zoom: a pixel outside every silhouette takes the
// profile of the ring (the whole number of pixels, rounded up, of the straight distance) it lies on from the nearest silhouette pixel; the pixel keeps nothing inside a silhouette. An outline of an
// object that lies behind the character is cut by the picture of the bodies.

struct Outline {
    // The alpha of the outline at 1, 2, 3 and 4 window pixels from the silhouette: 1 where solid, a fraction where faint.
    profile: vec4<f32>,
    // The window's size, and how many picture pixels a window pixel is across.
    window: vec2<f32>,
    scale: vec2<f32>,
    // Where the part starts in the canvas, and the window pixels the picture sits right of its whole pixel when it is read by nearest.
    origin: vec2<f32>,
    phase: vec2<f32>,
    // 1 when the picture of the bodies cuts the outlines of the objects behind the character.
    has_bodies: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

@group(0) @binding(0) var<uniform> outline: Outline;
// The first pass: the canvas's outline layer. The second: the silhouettes at the window's resolution, and the bodies drawn over a clear picture.
@group(0) @binding(1) var layer: texture_2d<f32>;
@group(0) @binding(2) var bodies: texture_2d<f32>;

// The widest footprint of a window pixel that is read, in picture pixels on a side.
const MAX_FOOTPRINT: i32 = 8;
// The marks: a silhouette's alpha holds the outline's alpha in 127 steps, and 128 more when the object does not lie behind the character.
const MARK_STEPS: f32 = 127.0;
const MARK_FRONT: f32 = 128.0;
const BYTE: f32 = 255.0;
const REACH: i32 = 4;
// A silhouette counts at a window pixel when at least this share of the picture pixels under it are part of one.
const SILHOUETTE_SHARE: f32 = 0.5;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_silhouette(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = floor(position.xy);
    let low = (pixel + outline.phase) * outline.scale;
    let high = (pixel + vec2<f32>(1.0) + outline.phase) * outline.scale;
    let first = vec2<i32>(floor(low + vec2<f32>(1e-4)));
    let last = max(first, vec2<i32>(ceil(high - vec2<f32>(1e-4))) - vec2<i32>(1, 1));
    let size = vec2<i32>(textureDimensions(layer));
    var covered = 0.0;
    var counted = 0.0;
    var mark = vec4<f32>(0.0);
    for (var y = first.y; y <= min(last.y, first.y + MAX_FOOTPRINT - 1); y++) {
        for (var x = first.x; x <= min(last.x, first.x + MAX_FOOTPRINT - 1); x++) {
            let at = vec2<i32>(x, y) + vec2<i32>(outline.origin);
            if (at.x < 0 || at.y < 0 || at.x >= size.x || at.y >= size.y) {
                continue;
            }
            counted += 1.0;
            let sample = textureLoad(layer, at, 0);
            if (sample.a > 0.0) {
                covered += 1.0;
                mark = sample;
            }
        }
    }
    if (counted <= 0.0 || covered < counted * SILHOUETTE_SHARE) {
        return vec4<f32>(0.0);
    }
    return mark;
}

// The silhouette picture at a window pixel (nothing outside the window).
fn silhouette_at(at: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(layer));
    if (at.x < 0 || at.y < 0 || at.x >= size.x || at.y >= size.y) {
        return vec4<f32>(0.0);
    }
    return textureLoad(layer, at, 0);
}

// The silhouette pixel the nearest to a window pixel (by the straight distance between pixel centres) with the ring it lies on: ring 1 up to a distance of 1, ring 2 up to 2,
// and so on; no ring (0) where none is within reach. The stock's outline round a slanted side is as thick as a disc of the radius round the silhouette makes it (checked against
// its picture of a container: 1,043 pixels, 10 differ), a square or a diamond is not.
struct Nearest {
    ring: i32,
    silhouette: vec4<f32>,
}

// Rounds a distance that is a whole number in the square root of a whole number up, not past.
const RING_SLACK: f32 = 1e-3;

fn nearest_silhouette(here: vec2<i32>) -> Nearest {
    var best = f32(REACH * REACH + 1);
    var nearest = vec4<f32>(0.0);
    for (var dy = -REACH; dy <= REACH; dy++) {
        for (var dx = -REACH; dx <= REACH; dx++) {
            let distance_squared = f32(dx * dx + dy * dy);
            if (distance_squared >= best) {
                continue;
            }
            let silhouette = silhouette_at(here + vec2<i32>(dx, dy));
            if (silhouette.a > 0.0) {
                best = distance_squared;
                nearest = silhouette;
            }
        }
    }
    let ring = i32(ceil(sqrt(best) - RING_SLACK));
    if (ring < 1 || ring > REACH) {
        return Nearest(0, vec4<f32>(0.0));
    }
    return Nearest(ring, nearest);
}

@fragment
fn fragment_outline(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let here = vec2<i32>(floor(position.xy));
    if (silhouette_at(here).a > 0.0) {
        return vec4<f32>(0.0);
    }
    let nearest = nearest_silhouette(here);
    if (nearest.ring == 0) {
        return vec4<f32>(0.0);
    }
    let weight = outline.profile[nearest.ring - 1];
    let mark = round(nearest.silhouette.a * BYTE);
    let in_front = mark >= MARK_FRONT;
    let alpha = (mark - select(0.0, MARK_FRONT, in_front)) / MARK_STEPS;
    // a solid pixel keeps the outline's colour whatever its alpha; the alpha thins only the faint pixels
    var strength = select(weight * alpha, 1.0, weight >= 0.999);
    if (!in_front && outline.has_bodies > 0.5) {
        strength *= 1.0 - textureLoad(bodies, here, 0).a;
    }
    return vec4<f32>(nearest.silhouette.rgb, strength);
}
