struct Fragment {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
    @location(1) distance: f32,
    @location(2) @interpolate(flat) period: f32,
}

@vertex
fn vs_main(@location(0) position: vec2f, @location(1) color: vec3f, @location(2) dash: vec2f) -> Fragment {
    return Fragment(vec4f(position, 0.0, 1.0), color, dash.x, dash.y);
}

@fragment
fn fs_main(input: Fragment) -> @location(0) vec4f {
    if input.period > 0.0 && fract(input.distance / input.period) > 0.58 {
        discard;
    }
    return vec4f(input.color, 1.0);
}
