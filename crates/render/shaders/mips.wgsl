// Box-filters one mip level into the next, for texture arrays.
@group(0) @binding(0) var src: texture_2d_array<f32>;
@group(0) @binding(1) var dst: texture_storage_2d_array<rgba8unorm, write>;

@compute @workgroup_size(8, 8) fn cs_mip(@builtin(global_invocation_id) id: vec3u) {
  let size = textureDimensions(dst);
  if (any(id.xy >= size)) { return; }
  let p = vec2i(id.xy) * 2;
  let l = i32(id.z);
  let m = vec2i(textureDimensions(src)) - 1;
  let c = textureLoad(src, min(p, m), l, 0) + textureLoad(src, min(p + vec2i(1, 0), m), l, 0)
    + textureLoad(src, min(p + vec2i(0, 1), m), l, 0) + textureLoad(src, min(p + vec2i(1, 1), m), l, 0);
  textureStore(dst, id.xy, l, c * 0.25);
}
