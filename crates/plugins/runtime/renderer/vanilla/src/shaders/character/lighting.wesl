// The light on a surface facing a direction: the five lights' colours by the cosine, plus the ambient, at most 1 per channel (models-materials.md MM14).

import package::character::globals::body;

fn lighting(normal: vec3<f32>) -> vec3<f32> {
    let facing = normalize(normal);
    var sum = body.ambient.rgb;
    for (var light = 0; light < 5; light = light + 1) {
        let direction = normalize(body.light_direction[light].xyz);
        sum = sum + body.light_colour[light].rgb * max(0.0, dot(facing, direction));
    }
    return min(vec3<f32>(1.0), sum);
}
