// The label raster uses the display projection. Keep the world's original projection in
// Out.proj for sampling terrain depth, including its subpixel temporal jitter.
@group(1) @binding(2) var<uniform> label_projection: mat4x4<f32>;
@group(1) @binding(3) var label_depth: texture_depth_2d;

@vertex fn vs_player_label(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
    @location(2) layer: u32, @location(3) color: vec4<f32>, @location(4) light: vec4<u32>,
    @location(5) normal: vec4<f32>, @location(6) glint_uv: vec2<f32>) -> Out {
    var out = entity_vertex(position, uv, layer & 0xffffu, color, light, normal);
    out.glint_uv = glint_uv;
    out.tier = (layer >> 16u) & 0xffu;
    out.clip = label_projection * vec4(position, 1.0);
    return out;
}

@fragment fn fs_player_label(in: Out, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let color = entity_color(in, front);
    let extent = vec2<i32>(textureDimensions(label_depth));
    let uv = in.proj.xy / in.proj.w;
    let pixel = clamp(vec2<i32>(vec2(uv.x, 1.0 - uv.y) * vec2<f32>(extent)), vec2(0), extent - 1);
    // Layer 2 is the faint, see-through copy. Sneaking players have only the depth-tested copy.
    if in.overlay != 2u && in.proj.z / in.proj.w < textureLoad(label_depth, pixel, 0) { discard; }
    return frame_stored(color);
}
