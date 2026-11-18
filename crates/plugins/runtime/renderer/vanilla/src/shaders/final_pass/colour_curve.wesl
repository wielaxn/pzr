// F1: the desaturation and contrast curve.

import package::final_pass::globals::{CONTRAST, CONTRAST_GREY, DESATURATION, LUMINANCE_WEIGHTS, settings};

fn colour_curve(colour: vec3<f32>) -> vec3<f32> {
    let luminance = dot(colour, LUMINANCE_WEIGHTS);
    let desaturated = (1.0 - DESATURATION) * colour + vec3<f32>(DESATURATION * luminance);
    return clamp(CONTRAST * (desaturated - vec3<f32>(CONTRAST_GREY)) + vec3<f32>(CONTRAST_GREY),
                 vec3<f32>(0.0), vec3<f32>(1.0));
}

// Li13: after the curve the whole picture is moved toward its own luminance by the season's tint, the same for every colour and brightness.
fn season_tint(colour: vec3<f32>) -> vec3<f32> {
    let luminance = dot(colour, LUMINANCE_WEIGHTS);
    return mix(colour, vec3<f32>(luminance), settings.season_tint);
}
