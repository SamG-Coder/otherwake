// Surface textures and terrain maps (group 1), and how to sample them.

@group(1) @binding(0) var m_albedo: texture_2d_array<f32>;
@group(1) @binding(1) var m_normal: texture_2d_array<f32>;
@group(1) @binding(2) var leaf_albedo: texture_2d_array<f32>;
@group(1) @binding(3) var leaf_normal: texture_2d_array<f32>;
@group(1) @binding(4) var t_height: texture_2d<f32>;
@group(1) @binding(5) var t_normal: texture_2d<f32>;
@group(1) @binding(6) var t_biome: texture_2d<f32>;

// Texture repeats per metre, one per layer.
const LAYER_SCALE: array<f32, 16> = array<f32, 16>(
  0.42, 0.34, 0.36, 0.13, 0.42, 0.18, 0.52, 0.62, 0.75, 0.30, 0.55, 0.62, 0.60, 1.10, 6.50, 6.00);

struct Lay { alb: vec3f, h: f32, n: vec2f, r: f32, ao: f32 };

// Rock comes as slopes: how light a facet is, where its lit edge runs, how near a crack is.
// The borders are drawn here, so that they are clean lines right up close.
fn drawn_rock(h: f32, lip: f32, crack: f32, n: vec2f) -> Lay {
  let w = clamp(fwidth(h) * 0.8, 0.004, 0.25);
  let tone = 0.5 * (smoothstep(0.34 - w, 0.34 + w, h) + smoothstep(0.65 - w, 0.65 + w, h));
  let we = clamp(fwidth(lip) * 0.8, 0.010, 0.40);
  let wc = clamp(fwidth(crack) * 0.8, 0.010, 0.40);
  let ink = smoothstep(0.5 - wc, 0.5 + wc, crack);
  var c = mix(vec3f(0.245, 0.230, 0.275), vec3f(0.470, 0.440, 0.450), tone);
  c = mix(c, vec3f(0.640, 0.600, 0.560), smoothstep(0.5 - we, 0.5 + we, lip) * 0.6);
  c = mix(c, vec3f(0.115, 0.105, 0.160), ink * 0.85);
  return Lay(c, 0.35 + 0.45 * tone, n, 0.92, 1.0 - 0.3 * ink);
}
fn lay(layer: i32, uv: vec2f) -> Lay {
  let a = textureSample(m_albedo, samp, uv, layer);
  let b = textureSample(m_normal, samp, uv, layer);
  if (layer == 3) { return drawn_rock(a.a, b.z, 1.0 - b.w, b.xy * 2.0 - 1.0); }
  return Lay(a.rgb * a.rgb, a.a, b.xy * 2.0 - 1.0, b.z, b.w);
}
fn lay_grad(layer: i32, uv: vec2f, dx: vec2f, dy: vec2f) -> Lay {
  let a = textureSampleGrad(m_albedo, samp, uv, layer, dx, dy);
  let b = textureSampleGrad(m_normal, samp, uv, layer, dx, dy);
  if (layer == 3) { return drawn_rock(a.a, b.z, 1.0 - b.w, b.xy * 2.0 - 1.0); }
  return Lay(a.rgb * a.rgb, a.a, b.xy * 2.0 - 1.0, b.z, b.w);
}
fn lay_mix(a: Lay, b: Lay, k: f32) -> Lay {
  return Lay(mix(a.alb, b.alb, k), mix(a.h, b.h, k), mix(a.n, b.n, k), mix(a.r, b.r, k), mix(a.ao, b.ao, k));
}
// Blends by weight, letting the taller texture win where they meet.
fn lay_over(a: Lay, b: Lay, w: f32) -> Lay {
  let k = smoothstep(0.32, 0.68, w + (b.h - a.h) * 0.55 * (1.0 - abs(2.0 * w - 1.0)));
  return lay_mix(a, b, k);
}

fn height_at(p: vec2f) -> f32 {
  let f = (p + WORLD * 0.5) * (GRID / WORLD);
  let i = floor(f);
  let t = f - i;
  let m = vec2i(i32(GRID) - 1);
  let c = vec2i(i);
  let a = textureLoad(t_height, clamp(c, vec2i(0), m), 0).r;
  let b = textureLoad(t_height, clamp(c + vec2i(1, 0), vec2i(0), m), 0).r;
  let d = textureLoad(t_height, clamp(c + vec2i(0, 1), vec2i(0), m), 0).r;
  let e = textureLoad(t_height, clamp(c + vec2i(1, 1), vec2i(0), m), 0).r;
  return mix(mix(a, b, t.x), mix(d, e, t.x), t.y);
}
fn ground_normal(p: vec2f) -> vec3f {
  let n = textureSampleLevel(t_normal, samp_clamp, (p + WORLD * 0.5) / WORLD + 0.5 / GRID, 0.0).xy;
  return vec3f(n.x, sqrt(max(1.0 - dot(n, n), 0.01)), n.y);
}
// The same over a wider reach: the lie of the land without its wrinkles.
fn broad_normal(p: vec2f, r: f32) -> vec3f {
  let x = height_at(p - vec2f(r, 0.0)) - height_at(p + vec2f(r, 0.0));
  let z = height_at(p - vec2f(0.0, r)) - height_at(p + vec2f(0.0, r));
  return normalize(vec3f(x, 2.0 * r, z));
}
fn biome_at(p: vec2f) -> vec4f {
  return textureSampleLevel(t_biome, samp_clamp, (p + WORLD * 0.5) / WORLD, 0.0);
}

// Normal mapping without stored tangents (after Mikkelsen).
fn perturb(n: vec3f, p: vec3f, uv: vec2f, t: vec2f, strength: f32) -> vec3f {
  let dp1 = dpdx(p);
  let dp2 = dpdy(p);
  let du1 = dpdx(uv);
  let du2 = dpdy(uv);
  let a = cross(dp2, n);
  let b = cross(n, dp1);
  let tt = a * du1.x + b * du2.x;
  let bb = a * du1.y + b * du2.y;
  let s = 1.0 / sqrt(max(max(dot(tt, tt), dot(bb, bb)), 1e-20));
  return normalize(n + (tt * t.x + bb * t.y) * s * strength);
}
