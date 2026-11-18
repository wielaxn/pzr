// What the final pass is given: the world picture, the settings, and the constants of the colour curve and the neighbour blend.

struct Settings {
    // 1.0 blends with the neighbours (the faithful picture), 0.0 reads each pixel alone.
    blend_neighbours: f32,
    // The window's size in pixels; the world picture is `zoom` times as large.
    window_width: f32,
    window_height: f32,
    // 1.0 scales a zoomed picture with the stock's smooth filter, 0.0 reads one world pixel per window pixel.
    smooth_zoom: f32,
    // The window pixels the world picture sits right of its whole pixel when it is read by nearest (zero otherwise): the stock puts its square
    // pixels at the exact camera, to the window's pixel.
    phase_x: f32,
    phase_y: f32,
    // How far the finished picture is moved toward its own luminance (Li13: the climate's desaturation times its daylight strength).
    season_tint: f32,
    spare: f32,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<uniform> settings: Settings;

// F1: a tenth of the luminance is mixed into every channel, then the contrast of 1.2 about a grey of 0.4.
const LUMINANCE_WEIGHTS: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const DESATURATION: f32 = 0.1;
const CONTRAST: f32 = 1.2;
const CONTRAST_GREY: f32 = 0.4;

// F2: each output pixel takes its own pixel with weight 5/6 and its right neighbour with 1/6 across, and the same
// with its upper neighbour down; the two directions combine as a product.
const NEAR_WEIGHT: f32 = 5.0 / 6.0;
const FAR_WEIGHT: f32 = 1.0 / 6.0;
