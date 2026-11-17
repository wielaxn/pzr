// The weather's particle layers laid over a world picture (spec/render/weather-draw.md WD2): rectangles of the weather atlas (rain streaks,
// snow flakes, cloud sprites) in picture pixels, blended over what the world drew by their alpha.

struct Picture {
    size: vec2<f32>,
    // Where the picture starts in the mask's pixels (the mask is made for the whole canvas a picture is a part of).
    mask_origin: vec2<f32>,
}

@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var atlas_filter: sampler;
@group(0) @binding(2) var<uniform> picture: Picture;
// 1 where the player's building is: the precipitation and the clouds leave those pixels alone (WD8).
@group(0) @binding(3) var building_mask: texture_2d<f32>;

struct Particle {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) colour: vec4<f32>,
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
}

@vertex
fn vertex_main(particle: Particle) -> Varying {
    let unit = particle.position / picture.size;
    var out: Varying;
    out.clip = vec4<f32>(unit.x * 2.0 - 1.0, 1.0 - unit.y * 2.0, 0.0, 1.0);
    out.uv = particle.uv;
    out.colour = particle.colour;
    return out;
}

@fragment
fn fragment_main(in: Varying) -> @location(0) vec4<f32> {
    let texel = textureSample(atlas, atlas_filter, in.uv);
    let at = vec2<i32>(floor(in.clip.xy + picture.mask_origin));
    let inside = all(at >= vec2<i32>(0, 0)) && all(at < vec2<i32>(textureDimensions(building_mask)));
    var masked = 0.0;
    if (inside) {
        masked = textureLoad(building_mask, at, 0).r;
    }
    return vec4<f32>(in.colour.rgb, in.colour.a * texel.a * (1.0 - masked));
}
