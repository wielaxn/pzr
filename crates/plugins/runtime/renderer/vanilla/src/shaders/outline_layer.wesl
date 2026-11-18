// The silhouettes of the objects that have an outline, drawn into the outline layer of a canvas (spec/render/object-highlight.md OH12): every pixel of the
// object's sprites whose alpha is at least a half leaves the outline's drawn colour and its mark (see `silhouette_mark`) and nothing else. The depth of the
// picture is not consulted: the outline is the object's whole shape. A region of a canvas that is drawn again is first emptied with the same triangle the
// clear of the other layers uses.

// The frame's uniforms, as the tile shader has them (only the first two numbers are read here), and the colour atlas of the sprites.
struct Globals {
    viewport: vec2<f32>,
    atlas_size: vec2<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var colour_atlas: texture_2d<f32>;

// Pixels with less alpha than this are not part of the silhouette.
const SILHOUETTE_ALPHA: f32 = 0.5;

struct SilhouetteIn {
    @location(0) position: vec2<f32>,
    @location(1) texel: vec2<f32>,
    // The drawn colour of the outline, and the mark that goes in the alpha.
    @location(2) look: vec4<f32>,
}

struct SilhouetteOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) @interpolate(flat) look: vec4<f32>,
}

@vertex
fn vertex_silhouette(in: SilhouetteIn) -> SilhouetteOut {
    var out: SilhouetteOut;
    let ndc = vec2<f32>(
        in.position.x / globals.viewport.x * 2.0 - 1.0,
        1.0 - in.position.y / globals.viewport.y * 2.0,
    );
    out.clip = vec4<f32>(ndc, 0.0, 1.0);
    out.texel = in.texel;
    out.look = in.look;
    return out;
}

@fragment
fn fragment_silhouette(in: SilhouetteOut) -> @location(0) vec4<f32> {
    let alpha = textureLoad(colour_atlas, vec2<i32>(floor(in.texel)), 0).a;
    if (alpha < SILHOUETTE_ALPHA) {
        discard;
    }
    return in.look;
}

@vertex
fn vertex_clear(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4<f32> {
    let across = f32((corner << 1u) & 2u);
    let down = f32(corner & 2u);
    return vec4<f32>(across * 2.0 - 1.0, down * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_clear() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0);
}
