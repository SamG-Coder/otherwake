// Distant trees: eight pictures per species, taken once at start-up and shown on
// upright cards. Lives in the same module as scene.wgsl.

@group(3) @binding(1) var imp_albedo: texture_2d_array<f32>;
@group(3) @binding(2) var imp_normal: texture_2d_array<f32>;
@group(3) @binding(3) var<uniform> imp_info: array<vec4f, 16>;   // half width, half height, centre height

struct IOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) @interpolate(flat) view: vec4f,   // first view, second view, blend, layer
  @location(2) @interpolate(flat) rot: vec4f,
  @location(3) @interpolate(flat) par: vec4f,
  @location(4) cur: vec4f,
  @location(5) prev: vec4f,
  @location(6) @interpolate(flat) dist: f32,
};

struct Billboard { p: vec3f, uv: vec2f, view: vec4f };
fn billboard(i: Inst, vi: u32, to: vec3f) -> Billboard {
  let layer = i.par.w;
  let info = imp_info[i32(layer + 0.5)];
  let c = vec2f(f32(vi & 1u), f32(vi >> 1u)) * 2.0 - 1.0;
  let f = normalize(vec3f(to.x, 0.0, to.z) + vec3f(1e-5, 0.0, 0.0));
  let right = vec3f(f.z, 0.0, -f.x);
  let p = i.ps.xyz + vec3f(0.0, info.z * i.ps.w, 0.0) + (right * c.x * info.x + vec3f(0.0, c.y * info.y, 0.0)) * i.ps.w;
  let l = qrot(vec4f(-i.rot.xyz, i.rot.w), f);
  let a = fract(atan2(l.x, l.z) / TAU + 1.0) * 8.0;
  let k = floor(a);
  return Billboard(p, vec2f(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5), vec4f(k, (k + 1.0) % 8.0, a - k, layer));
}
fn imp_uv(uv: vec2f, k: f32) -> vec2f {
  // Four across, two down, with a sliver of padding.
  let u = clamp(uv, vec2f(0.004), vec2f(0.996));
  return (u + vec2f(k % 4.0, floor(k / 4.0))) * vec2f(0.25, 0.5);
}

@vertex fn vs_imp(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> IOut {
  let i = insts[ii];
  let to = frame.cam.xyz - i.ps.xyz;
  let b = billboard(i, vi, to);
  var o: IOut;
  o.pos = frame.view_proj * vec4f(b.p, 1.0);
  o.uv = b.uv;
  o.view = b.view;
  o.rot = i.rot;
  o.par = i.par;
  o.cur = frame.view_proj_clean * vec4f(b.p, 1.0);
  o.prev = frame.prev_view_proj * vec4f(b.p, 1.0);
  o.dist = length(to);
  return o;
}

@fragment fn fs_imp(v: IOut) -> GBuf {
  let k = select(v.view.x, v.view.y, ign(v.pos.xy + 31.0) < v.view.z);
  let dx = dpdx(v.uv) * vec2f(0.25, 0.5);
  let dy = dpdy(v.uv) * vec2f(0.25, 0.5);
  let uv = imp_uv(v.uv, k);
  let layer = i32(v.view.w + 0.5);
  let a = textureSampleGrad(imp_albedo, samp_clamp, uv, layer, dx, dy);
  let n = textureSampleGrad(imp_normal, samp_clamp, uv, layer, dx, dy);
  if (a.a < mix(0.42, 0.24, smoothstep(150.0, 900.0, v.dist)) || cut(v.pos.xy, v.par.y)) { discard; }
  let wn = normalize(qrot(v.rot, n.xyz * 2.0 - 1.0));
  var o: GBuf;
  o.albedo = vec4f(a.rgb * a.rgb * v.par.x, n.a);
  o.normal = vec4f(oct_enc(wn), 0.6, 1.0 / 3.0);
  o.mat = vec4f(0.75, 0.0, 0.0, 0.0);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

struct ISOut { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) layer: i32 };
@vertex fn vs_imp_shadow(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> ISOut {
  let i = insts[ii];
  let b = billboard(i, vi, frame.light_dir.xyz);
  // Behind the crown, or the card would cut the picture of the tree in two.
  let back = normalize(vec3f(frame.light_dir.x, 0.0, frame.light_dir.z) + vec3f(1e-5, 0.0, 0.0)) * imp_info[i32(i.par.w + 0.5)].x * i.ps.w * 0.55;
  return ISOut(frame.shadow_mat[cascade.x] * vec4f(b.p - back, 1.0), imp_uv(b.uv, b.view.x), i32(b.view.w + 0.5));
}
@fragment fn fs_imp_shadow(v: ISOut) {
  if (textureSampleLevel(imp_albedo, samp_clamp, v.uv, v.layer, 1.0).a < 0.35) { discard; }
}

// ---- Taking the pictures ------------------------------------------------------

struct Bake { right: vec4f, up: vec4f, fwd: vec4f, center: vec4f };
@group(2) @binding(0) var<uniform> bake: Bake;
struct BOut {
  @builtin(position) pos: vec4f,
  @location(0) normal: vec3f,
  @location(1) uv: vec2f,
  @location(2) color: vec4f,
  @location(3) @interpolate(flat) layer: i32,
  @location(4) p: vec3f,
};
@vertex fn vs_bake(v: VIn) -> BOut {
  var p = v.pos;
  var n = v.normal.xyz;
  if (is_spray(v.mat)) {
    let s = spray(v, vec4f(0.0, 0.0, 0.0, 1.0), 1.0, bake.fwd.xyz, n, 0.0);
    p += s.off;
    n = s.n;
  }
  let q = p - bake.center.xyz;
  let c = vec3f(dot(q, bake.right.xyz) * bake.right.w, dot(q, bake.up.xyz) * bake.up.w, 0.5 + 0.5 * dot(q, bake.fwd.xyz) * bake.fwd.w);
  return BOut(vec4f(c, 1.0), n, v.uv, v.color, i32(v.mat.x & 31u), p);
}
struct BakeOut { @location(0) albedo: vec4f, @location(1) normal: vec4f };
@fragment fn fs_bake(v: BOut, @builtin(front_facing) front: bool) -> BakeOut {
  let t = lay(clamp(v.layer, 0, 15), v.uv * LAYER_SCALE[clamp(v.layer, 0, 15)]);
  let la = textureSample(leaf_albedo, samp_clamp, v.uv, clamp(v.layer - 16, 0, 14));
  let ln = textureSample(leaf_normal, samp_clamp, v.uv, clamp(v.layer - 16, 0, 14));
  var c = v.color.rgb * v.color.rgb;
  var ao = v.color.a;
  if (v.layer < 16) { c *= t.alb; } else if (v.layer < 28) {
    if (la.a < 0.42) { discard; }
    c *= la.rgb * la.rgb;
    ao *= ln.w;
  }
  return BakeOut(vec4f(sqrt(c), 1.0), vec4f(normalize(v.normal) * 0.5 + 0.5, ao));
}
