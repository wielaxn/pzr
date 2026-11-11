// The shader of the interface painter: coloured, optionally textured quads in window pixels, over the screen, with an optional test of the
// alpha. The clip is the stencil test of the pipeline, not this shader.

struct Globals {
	window: vec2<f32>,
	unused: vec2<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_filter: sampler;

// Whether pixels whose final alpha is 0 are dropped (the interface frame has the test on; a suspended clip turns it off).
override ALPHA_TEST: bool = true;

struct VertexInput {
	@location(0) position: vec2<f32>,
	@location(1) uv: vec2<f32>,
	@location(2) colour: vec4<f32>,
}

struct VertexOutput {
	@builtin(position) clip_position: vec4<f32>,
	@location(0) uv: vec2<f32>,
	@location(1) colour: vec4<f32>,
}

// A pixel whose centre is exactly on the left or top edge of a quad is covered, and on the right or bottom edge it is not (spec/ui/drawing.md
// D19, D22, D33). The GPU's own rule for such ties differs between drivers and for slanted edges, so every vertex is moved a small step up and
// to the left (more than the 1/256 pixel the GPU snaps vertices to), which decides every tie that way. The same step makes a texture sample that
// falls exactly between two texels take the later one.
// pzr:dev D180 every vertex moves 1/64 pixel up-left so ties go covered-left and covered-top as the stock's; centres within 1/64 pixel of an edge may differ
const TIE_STEP_PIXELS: f32 = 0.015625;

@vertex
fn vertex_main(input: VertexInput) -> VertexOutput {
	var output: VertexOutput;
	let position = input.position - vec2<f32>(TIE_STEP_PIXELS);
	let x = position.x / globals.window.x * 2.0 - 1.0;
	let y = 1.0 - position.y / globals.window.y * 2.0;
	output.clip_position = vec4<f32>(x, y, 0.0, 1.0);
	output.uv = input.uv;
	output.colour = input.colour;
	return output;
}

@fragment
fn fragment_main(input: VertexOutput) -> @location(0) vec4<f32> {
	let colour = textureSample(picture, picture_filter, input.uv) * input.colour;
	if (ALPHA_TEST && colour.a <= 0.0) {
		discard;
	}
	return colour;
}
