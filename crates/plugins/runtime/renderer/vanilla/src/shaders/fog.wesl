// The row fog (spec/render/weather-draw.md WD7): one rectangle of 192 pixels per run of outdoor squares of a diagonal row, drawn with the noise
// of the fog texture. The shader is the shipped fog shader's function (read from the install as data) on our picture's pixels: the noise of the
// texture's channels drifted by the wind, an irregular fade at the rectangle's border, and the clear ellipse round the player.

struct Fog {
    // The picture's size in pixels (the world picture, drawn at the zoom), the zoom, and the fog's colour factor of the layer.
    picture: vec4<f32>,
    // The camera's offset in picture pixels (the noise is fixed to the world) and the drift of the noise by the wind.
    world: vec4<f32>,
    colour: vec4<f32>,
    // The border's top and bottom height, the clear ellipse's alpha at the centre and its radius.
    border: vec4<f32>,
    // The pan of the view in pixels (right-click view), the fog's intensity.
    pan: vec4<f32>,
}

@group(0) @binding(0) var<uniform> fog: Fog;
@group(0) @binding(1) var noise: texture_2d<f32>;
@group(0) @binding(2) var noise_filter: sampler;

struct Corner {
    @location(0) position: vec2<f32>,
    @location(1) rectangle: vec4<f32>,
    // The row's offset into the noise, the layer's alpha and the row's depth in the depth buffer's units.
    @location(2) row: vec3<f32>,
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) pixel: vec2<f32>,
    @location(1) @interpolate(flat) rectangle: vec4<f32>,
    @location(2) @interpolate(flat) row: vec3<f32>,
}

const TIP_SCALING: f32 = 0.0008;
const NOISE_ZOOM: f32 = 0.25;
const SIDE_FADE_PIXELS: f32 = 32.0;

@vertex
fn vertex_main(corner: Corner) -> Varying {
    let unit = corner.position / fog.picture.xy;
    var out: Varying;
    out.clip = vec4<f32>(unit.x * 2.0 - 1.0, 1.0 - unit.y * 2.0, corner.row.z, 1.0);
    out.pixel = corner.position;
    out.rectangle = corner.rectangle;
    out.row = corner.row;
    return out;
}

fn noise_at(uv: vec2<f32>) -> vec4<f32> {
    return textureSample(noise, noise_filter, uv);
}

// The fog's noise at a pixel: three reads of the texture's red, green and blue channels, the last at three times the frequency.
fn fog_noise(pixel: vec2<f32>) -> f32 {
    let uv = (pixel + fog.world.xy) * TIP_SCALING * NOISE_ZOOM;
    let drift = fog.world.zw;
    var value = 0.0;
    var amplitude = 0.5;
    var total = amplitude;
    value += amplitude * noise_at(uv + drift * 0.00035).r;
    amplitude *= 0.5;
    total += amplitude;
    value += amplitude * noise_at(uv + drift * 0.00070).g;
    amplitude *= 0.5;
    total += amplitude;
    value += amplitude * noise_at((uv + drift * 0.00040) * 3.0).b;
    return clamp(0.5 + 0.5 * (value / total), 0.0, 1.0);
}

// The irregular fade at the top and bottom of the rectangle and the linear fade at its sides.
fn border_alpha(pixel: vec2<f32>, rectangle: vec4<f32>, row_offset: f32) -> f32 {
    let world_pixel = pixel + fog.world.xy;
    let uv = world_pixel * 0.00035 + vec2<f32>(row_offset, row_offset);
    let n = noise_at(uv).a;
    let n2 = noise_at(uv + vec2<f32>(0.5, 0.5)).a;
    let p = (pixel - rectangle.xy) / rectangle.zw;
    var height = fog.border.x - (fog.border.x * 0.5 * n);
    var alpha = min(p.y / height, 1.0);
    height = fog.border.y - (fog.border.y * 0.5 * n2);
    alpha = min(max((1.0 - p.y) / height, 0.0), alpha);
    let sides = SIDE_FADE_PIXELS / rectangle.z;
    alpha = min(max((1.0 - p.x) / sides, 0.0), alpha);
    alpha = min(p.x / sides, alpha);
    let finer = noise_at(world_pixel * 0.00085 + vec2<f32>(row_offset, row_offset)).a;
    alpha += (1.0 - alpha) * (finer * alpha);
    alpha *= alpha;
    return clamp(alpha, 0.0, 1.0);
}

// The clear ellipse round the player: `a0` at the centre, 1 beyond the radius, in units of the picture's width and height.
fn clear_ellipse(pixel: vec2<f32>) -> f32 {
    let coord = pixel / fog.picture.xy;
    let centre = vec2<f32>(0.5, 0.5) + vec2<f32>(-fog.pan.x, fog.pan.y) / fog.picture.xy;
    let dist = distance(coord, centre);
    let base = smoothstep(0.01, 0.99, dist * fog.border.w * fog.picture.z);
    return fog.border.z + (1.0 - fog.border.z) * base;
}

@fragment
fn fragment_main(in: Varying) -> @location(0) vec4<f32> {
    let n = fog_noise(in.pixel);
    var alpha = max(0.0, (n - 0.5) / 0.5);
    alpha *= fog.pan.z * clear_ellipse(in.pixel) * border_alpha(in.pixel, in.rectangle, in.row.x) * in.row.y;
    return vec4<f32>(n * fog.colour.rgb, clamp(alpha, 0.0, 1.0));
}
