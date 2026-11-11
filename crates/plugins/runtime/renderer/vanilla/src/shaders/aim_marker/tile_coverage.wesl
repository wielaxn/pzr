// How much of a reticle tile pixel its picture covers: the picture is shrunk to the tile by averaging the block of picture pixels that
// the tile pixel stands for (the stock's tiles are shrunk this way: measured on its frames, spec/render/aim-ring.md AR16).

import package::aim_marker::globals::{marker_picture, sprite};

fn tile_coverage(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(marker_picture));
    // Picture pixels across and down for one tile pixel (1 when the tile is as large as the picture or larger).
    let block = max(size / sprite.rect.zw, vec2<f32>(1.0));
    let first = vec2<i32>(round(uv * size - block * 0.5));
    let count = vec2<i32>(round(block));
    let last = vec2<i32>(size) - vec2<i32>(1, 1);
    var covered = 0.0;
    for (var y = 0; y < count.y; y++) {
        for (var x = 0; x < count.x; x++) {
            let at = clamp(first + vec2<i32>(x, y), vec2<i32>(0, 0), last);
            covered += textureLoad(marker_picture, at, 0).a;
        }
    }
    return covered / f32(count.x * count.y);
}
