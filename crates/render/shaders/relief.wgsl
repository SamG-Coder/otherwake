// Second half of surface baking: heights to normals.

struct Params { layer: u32, size: u32, pad0: u32, pad1: u32 };
@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var relief: texture_2d<f32>;
@group(0) @binding(2) var out_normal: texture_storage_2d_array<rgba8unorm, write>;

fn at(p: vec2i) -> f32 {
  let n = i32(P.size);
  return textureLoad(relief, (p + n) % n, 0).x;
}

@compute @workgroup_size(8, 8) fn cs_normal(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let s = textureLoad(relief, p, 0);
  // Slope per 1/768 of a tile, so the relief looks the same at every resolution.
  let k = f32(P.size) / 768.0 * s.w * 4.0;
  let hx = at(p + vec2i(1, 0)) - at(p - vec2i(1, 0));
  let hy = at(p + vec2i(0, 1)) - at(p - vec2i(0, 1));
  let n = normalize(vec3f(-hx * k, -hy * k, 1.0));
  textureStore(out_normal, id.xy, P.layer, vec4f(n.xy * 0.5 + 0.5, s.y, s.z));
}
