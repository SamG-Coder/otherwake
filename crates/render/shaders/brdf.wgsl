// Sunlight, shadows and reflectance. Shared by the lighting, water and gel passes.

fn d_ggx(nh: f32, a: f32) -> f32 {
  let a2 = a * a;
  let d = nh * nh * (a2 - 1.0) + 1.0;
  return a2 / (PI * d * d);
}
fn v_smith(nv: f32, nl: f32, a: f32) -> f32 {
  let k = a * 0.5;
  return 0.25 / ((nv * (1.0 - k) + k) * (nl * (1.0 - k) + k));
}
fn fresnel(f0: vec3f, c: f32) -> vec3f { return f0 + (1.0 - f0) * pow(1.0 - c, 5.0); }
// Karis' analytic fit for the environment BRDF.
fn env_brdf(f0: vec3f, rough: f32, nv: f32) -> vec3f {
  let r = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
  let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  let ab = vec2f(-1.04, 1.04) * a + r.zw;
  return f0 * ab.x + ab.y;
}
fn spec(n: vec3f, v: vec3f, l: vec3f, rough: f32, f0: vec3f) -> vec3f {
  let h = normalize(v + l);
  let a = max(rough * rough, 0.004);
  let nl = sat(dot(n, l));
  let nv = max(dot(n, v), 1e-3);
  return min(d_ggx(sat(dot(n, h)), a), 900.0) * v_smith(nv, nl, a) * fresnel(f0, sat(dot(v, h))) * nl;
}

fn vogel(i: f32, n: f32, rot: f32) -> vec2f {
  let r = sqrt((i + 0.5) / n);
  let a = i * 2.39996323 + rot;
  return vec2f(cos(a), sin(a)) * r;
}

// Cascaded shadow map, softened with a rotating disc that TAA resolves.
fn sun_shadow(pos: vec3f, n: vec3f, px: vec2f, taps: f32) -> f32 {
  return sun_shadow_wide(pos, n, px, taps, 1.0);
}
// `wide` times as soft.
fn sun_shadow_wide(pos: vec3f, n: vec3f, px: vec2f, taps: f32, wide: f32) -> f32 {
  let z = dot(pos - frame.cam.xyz, frame.cam_fwd.xyz);
  let noise = ign(px);
  var c = 0;
  // Dither the borders between cascades.
  let zz = z * (1.0 + 0.10 * noise);
  if (zz > frame.shadow_far.x) { c = 1; }
  if (zz > frame.shadow_far.y) { c = 2; }
  if (zz > frame.shadow_far.z) { c = 3; }
  if (zz > frame.shadow_far.w) { return 1.0; }
  let texel = frame.shadow_texel[c];
  let nl = sat(dot(n, frame.light_dir.xyz));
  let p = pos + n * texel * (1.2 + 2.2 * (1.0 - nl)) + frame.light_dir.xyz * texel * 0.6;
  let s = frame.shadow_mat[c] * vec4f(p, 1.0);
  let uv = vec2f(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
  if (any(uv < vec2f(0.001)) || any(uv > vec2f(0.999)) || s.z > 1.0) { return 1.0; }
  let inv = 1.0 / f32(textureDimensions(shadow_map).x);
  // Same blur in metres for every cascade, but never under a texel and a half.
  let r = max(frame.light_col.w * wide / texel, 1.5) * inv;
  var sum = 0.0;
  for (var i = 0.0; i < taps; i += 1.0) {
    let o = vogel(i, taps, noise * TAU) * r;
    sum += textureSampleCompareLevel(shadow_map, samp_cmp, uv + o, c, s.z);
  }
  return mix(sum / taps, 1.0, smoothstep(0.85, 1.0, z / frame.shadow_far.w));
}

// Clouds drifting past the sun: the same field the sky pass marches through.
fn cloud_cover(p: vec2f) -> f32 {
  let w = frame.wind.xy * frame.cam.w * 9.0;
  let a = textureSampleLevel(noise_tex, samp, (p + w) / 11000.0, 5.0);
  let b = textureSampleLevel(noise_tex, samp, (p + w * 1.3) / 5200.0 + 0.3, 5.5);
  let c = a.r * 0.62 + b.g * 0.38;
  let k = frame.moon_dir.w;
  return smoothstep(0.66 - 0.34 * k, 0.86 - 0.30 * k, c);
}
fn cloud_shadow(pos: vec3f) -> f32 {
  let l = frame.light_dir.xyz;
  let p = pos.xz + l.xz / max(l.y, 0.12) * (1500.0 - pos.y);
  return 1.0 - cloud_cover(p) * frame.tiles.w;
}
