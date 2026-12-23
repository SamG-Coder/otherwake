// Bakes the shared noise texture, a tiling fBm.
@group(0) @binding(0) var out2: texture_storage_2d<rgba8unorm, write>;

fn h3(p: vec3i, per: i32, seed: f32) -> vec3f {
  let q = vec3f(((p % per) + per) % per) + seed * 13.7;
  var a = fract(q * vec3f(0.1031, 0.1030, 0.0973));
  a += dot(a, a.yxz + 33.33);
  return fract((a.xxy + a.yxx) * a.zyx);
}
fn grad3(p: vec3f, per: i32, seed: f32) -> f32 {
  let i = vec3i(floor(p));
  let f = fract(p);
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var v: array<f32, 8>;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1) & 1, (k >> 2) & 1);
    v[k] = dot(h3(i + o, per, seed) * 2.0 - 1.0, f - vec3f(o));
  }
  let a = mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y);
  let b = mix(mix(v[4], v[5], u.x), mix(v[6], v[7], u.x), u.y);
  return clamp(mix(a, b, u.z) * 0.9 + 0.5, 0.0, 1.0);
}
fn fbm3(p: vec3f, per: i32, oct: i32, seed: f32) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var n = 0.0;
  var q = p;
  var pr = per;
  for (var i = 0; i < oct; i++) {
    s += grad3(q, pr, seed + f32(i)) * a;
    n += a;
    a *= 0.5;
    q *= 2.0;
    pr *= 2;
  }
  return s / n;
}
@compute @workgroup_size(8, 8) fn cs_2d(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec2f(textureDimensions(out2));
  if (any(vec2f(id.xy) >= dim)) { return; }
  let uv = (vec2f(id.xy) + 0.5) / dim;
  // Stretch contrast so that values fill 0..1.
  let c = vec3f(
    fbm3(vec3f(uv * 4.0, 0.5), 4, 7, 1.0),
    fbm3(vec3f(uv * 5.0, 0.5), 5, 6, 21.0),
    fbm3(vec3f(uv * 12.0, 0.5), 12, 5, 41.0));
  let k = clamp((c - 0.5) * 1.75 + 0.5, vec3f(0.0), vec3f(1.0));
  textureStore(out2, id.xy, vec4f(k, h3(vec3i(vec2i(id.xy), 7), 4096, 3.0).x));
}
