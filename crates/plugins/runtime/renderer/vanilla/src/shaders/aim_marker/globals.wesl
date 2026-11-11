// What the marker pass is given beside the final pass's own bindings (the world picture and the window's size are `scene` and `settings`
// of `final_pass/globals`): the sprite's picture, its filter and where it lies.

struct Sprite {
    // The sprite's rectangle in window pixels: left, top, width, height (the corner may lie outside the window).
    rect: vec4<f32>,
    // x: the look (LOOK_INVERSE or white), y: the alpha of the inverse look.
    look: vec4<f32>,
}

@group(0) @binding(2) var marker_picture: texture_2d<f32>;
@group(0) @binding(3) var marker_sampler: sampler;
@group(0) @binding(4) var<uniform> sprite: Sprite;

const LOOK_INVERSE: f32 = 1.0;
// AR10: a picture pixel is part of the marker when its alpha is above this.
const MASK_ALPHA: f32 = 0.1;
// A reticle tile pixel is drawn, white and opaque, when the averaged alpha of the picture pixels it stands for is above this: the stock's tiles
// have only pure white and untouched pixels, and this cutoff reproduces its pixels to within about a tenth of the edge pixels (measured on its
// frames; no one cutoff reproduces all of the five pictures).
const TILE_COVERAGE_CUTOFF: f32 = 0.25;
// AR11: a world pixel this close to mid grey (the distance of the three channels) makes the marker white.
const MID_GREY: f32 = 0.5;
const NEAR_GREY_DISTANCE: f32 = 0.2;
