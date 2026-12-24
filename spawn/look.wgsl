// What stands in for the parts of the game's picture that are not here yet.
fn on_screen() -> f32 { return 1.0 / max(frame.jitter.w, 1e-3); }
fn sky(dir: vec3f) -> vec3f {
  let day = smoothstep(-0.10, 0.22, frame.sun_dir.y);
  let low = smoothstep(0.35, 0.02, abs(frame.sun_dir.y));
  let up = pow(sat(dir.y), 0.55);
  var c = mix(vec3f(0.17, 0.42, 0.58), vec3f(0.022, 0.20, 0.54), smoothstep(0.0, 0.80, up));
  let toward = pow(sat(dot(dir, frame.sun_dir.xyz) * 0.5 + 0.5), 5.0);
  c = mix(c, vec3f(1.0, 0.52, 0.26), low * toward * (1.0 - up) * 0.8);
  c = mix(vec3f(0.012, 0.024, 0.075), c, day);
  return c * on_screen();
}
fn irradiance(n: vec3f) -> vec3f {
  if (frame.ambient.w > 0.5) { return max(frame.ambient.rgb * PI, vec3f(0.0)); }
  return vec3f(0.23, 0.29, 0.40) * max(lum(frame.light_col.rgb), 0.9 * on_screen()) * (0.72 + 0.28 * n.y);
}
fn transmittance(h_km: f32, mu: f32) -> vec3f { return vec3f(1.0, 0.97, 0.92); }
// Spawn keeps pictures that lie one behind the other as a block: this is the middle of one of them.
fn sheet(uv: vec2f, layer: i32, n: f32) -> vec3f { return vec3f(uv, (f32(layer) + 0.5) / n); }
// Small textures: a coarser one takes over where a texel is smaller than a pixel.
fn lay(layer: i32, uv: vec2f) -> Lay { return lay_grad(layer, uv, dpdx(uv), dpdy(uv)); }
fn lay_grad(layer: i32, uv: vec2f, dx: vec2f, dy: vec2f) -> Lay {
  let k = sat(log2(max(max(length(dx), length(dy)) * 128.0, 1e-4)) / 3.0);
  let a = mix(textureSampleLevel(owAlbedo, samp, sheet(uv, layer, 16.0), 0.0), textureSampleLevel(owAlbedoFar, samp, sheet(uv, layer, 16.0), 0.0), k);
  let b = mix(textureSampleLevel(owNormal, samp, sheet(uv, layer, 16.0), 0.0), textureSampleLevel(owNormalFar, samp, sheet(uv, layer, 16.0), 0.0), k);
  if (layer == 3) { return drawn_rock(a.a, b.z, 1.0 - b.w, b.xy * 2.0 - 1.0); }
  return Lay(a.rgb * a.rgb, a.a, b.xy * 2.0 - 1.0, b.z, b.w);
}
fn leaf_a(uv: vec2f, layer: i32) -> vec4f {
  let k = sat(log2(max(max(length(dpdx(uv)), length(dpdy(uv))) * 256.0, 1e-4)) / 3.0);
  return mix(textureSampleLevel(owLeaf, samp_clamp, sheet(uv, layer, 8.0), 0.0), textureSampleLevel(owLeafFar, samp_clamp, sheet(uv, layer, 8.0), 0.0), k);
}
fn far_pic(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f {
  let k = sat(log2(max(max(length(dx * vec2f(512.0, 256.0)), length(dy * vec2f(512.0, 256.0))), 1e-4)) / 2.0);
  return mix(textureSampleLevel(owFar, samp_clamp, sheet(uv, layer, 12.0), 0.0), textureSampleLevel(owFarFar, samp_clamp, sheet(uv, layer, 12.0), 0.0), k);
}
fn far_nor(uv: vec2f, layer: i32) -> vec4f { return textureSampleLevel(owFarNormal, samp_clamp, sheet(uv, layer, 12.0), 0.0); }
fn leaf_n(uv: vec2f, layer: i32) -> vec4f { return textureSampleLevel(owLeafNormal, samp_clamp, sheet(uv, layer, 8.0), 0.0); }
// The game's own light, on one thing at a time.
fn shine_on(g: GBuf, pos: vec3f) -> vec3f { return onto(lit_up(g, pos).rgb); }
// What the sun sees: the nearest slice in one picture, the next two side by side in another, the farthest in a third.
fn cast_seat(p: vec4f, c: u32) -> vec3f {
  let z = 0.95 - 1.9 * sat(p.z);
  if (c == 1u || c == 2u) { return vec3f(p.xy * 0.5 + vec2f(f32(c) - 1.5, 0.0), z); }
  return vec3f(p.xy, z);
}
struct Slices { mat: array<mat4x4f, 4>, texel: vec4f, want: vec4f }
var<uniform> owSlices: Slices;
fn sun_shadow_wide(pos: vec3f, n: vec3f, px: vec2f, taps0: f32, wide: f32) -> f32 {
  let taps = max(4.0, floor(taps0 * sat(owSlices.want.x)));
  let z = dot(pos - frame.cam.xyz, frame.cam_fwd.xyz);
  var c = 0u;
  if (z > frame.shadow_far.x) { c = 1u; }
  if (z > frame.shadow_far.y) { c = 2u; }
  if (z > frame.shadow_far.z) { c = 3u; }
  if (z > frame.shadow_far.w) { return 1.0; }
  let nl = sat(dot(n, frame.light_dir.xyz));
  var s = vec4f(0.0); var texel = 1.0;
  // A picture of a moment ago may end before its slice does: the next one goes on.
  for (; c < 4u; c++) {
    texel = owSlices.texel[c];
    s = owSlices.mat[c] * vec4f(pos + n * texel * (1.2 + 2.2 * (1.0 - nl)) + frame.light_dir.xyz * texel * (0.6 + 1.2 * (1.0 - nl)), 1.0);
    if (all(abs(s.xy) < vec2f(0.995)) && s.z < 1.0) { break; }
  }
  if (c > 3u) { return 1.0; }
  let r = max(frame.light_col.w * wide / texel, 1.5) / 2048.0;
  let ref_z = project(cast_seat(s, c), owShade0_camera).z - 0.0002;
  let uv = vec2f(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
  var sum = 0.0;
  if (c == 0u) { for (var i = 0.0; i < taps; i += 1.0) { sum += textureSampleCompareLevel(owShade0, shadowSampler, uv + vogel(i, taps, 0.6) * r, ref_z); } }
  else if (c == 3u) { for (var i = 0.0; i < taps; i += 1.0) { sum += textureSampleCompareLevel(owShade3, shadowSampler, uv + vogel(i, taps, 0.6) * r, ref_z); } }
  else { for (var i = 0.0; i < taps; i += 1.0) { let q = clamp(uv + vogel(i, taps, 0.6) * r, vec2f(0.0005), vec2f(0.9995)); sum += textureSampleCompareLevel(owShade1, shadowSampler, vec2f((q.x + f32(c) - 1.0) * 0.5, q.y), ref_z); } }
  return mix(sum / taps, 1.0, smoothstep(0.85, 1.0, z / frame.shadow_far.w));
}
// From the light of the scene to the colours of the screen.
fn onto(c0: vec3f) -> vec3f {
  var c = tonemap(c0 * frame.jitter.w);
  let y = lum(c);
  c = mix(vec3f(y), c, frame.mood.w);
  c = mix(c, c * vec3f(0.94, 0.99, 1.07), sat(1.0 - y * 3.0) * 0.5);
  c = mix(c, c * vec3f(1.03, 1.00, 0.95), smoothstep(0.35, 0.95, y) * 0.6);
  return mix(c, smoothstep(vec3f(0.0), vec3f(1.0), c), 0.08);
}
fn background(dir: vec3f) -> vec3f { return onto(clouds(sky_full(dir), dir)); }
// The colours of the screen back into light.
fn back(c: vec3f) -> vec3f {
  let top = min(max(c.r, max(c.g, c.b)), 0.985);
  let peak = select(top, 0.0784 / (1.0 - top) + 0.44, top > 0.72);
  return (c * (peak / max(top, 1e-4)) + 0.02) / max(frame.jitter.w, 1e-4);
}
fn lake(pos: vec3f, uv: vec2f) -> vec4f {
  var v: water_VOut;
  v.w = pos; v.pos = vec4f(uv * frame.size.xy, frame.cam_fwd.w / max(dot(pos - frame.cam.xyz, frame.cam_fwd.xyz), 0.01), 1.0);
  return water_fs(v);
}

// ---- The game's corners, read from its own memory
var<storage, read> owModels: array<u32>;
var<storage, read> owModelIdx: array<u32>;
var<storage, read> owBodies: array<u32>;
var<storage, read> owBodyIdx: array<u32>;
var<storage, read> owProps: array<vec4u>;
var<storage, read> owFolk: array<vec4u>;
var<storage, read> owNodes: array<vec4f>;
var<storage, read> owDistant: array<u32>;
fn distant(k: u32, j: u32) -> IOut {
  var c = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
  let who = owDistant[j];
  var o = vs_imp(c[k], who);
  let i = insts[who];
  o.pos = vec4f(billboard(i, c[k], frame.cam.xyz - i.ps.xyz).p, 1.0);
  return o;
}
fn half4(a: u32, b: u32) -> vec4f { return vec4f(unpack2x16snorm(a), unpack2x16snorm(b)); }
fn bytes(a: u32) -> vec4u { return vec4u(a & 255u, (a >> 8u) & 255u, (a >> 16u) & 255u, a >> 24u); }
fn prop(k: u32, j: u32) -> VOut {
  let p = owProps[j];
  let on = k < p.w;
  let c = select(0u, k, on);
  let o = (owModelIdx[p.x + c] + p.y) * 9u;
  let o0 = (owModelIdx[p.x + c - c % 3u] + p.y) * 9u;
  let v = VIn(p.z, vec3f(bitcast<f32>(owModels[o]), bitcast<f32>(owModels[o + 1u]), bitcast<f32>(owModels[o + 2u])), vec2f(bitcast<f32>(owModels[o + 3u]), bitcast<f32>(owModels[o + 4u])),
    half4(owModels[o + 5u], owModels[o + 6u]), unpack4x8unorm(owModels[o + 7u]), bytes(owModels[o + 8u]));
  var r = vs_static(v);
  r.mat = vec4u(bytes(owModels[o0 + 8u]));
  if (!on) { r.wpos = vec3f(0.0); }
  return r;
}
fn person(k: u32, j: u32) -> VOut {
  let p = owFolk[j];
  let n = p.w & 0xffffu;
  let on = k < n;
  let c = select(0u, k, on);
  let o = (owBodyIdx[p.x + c] + p.y) * 12u;
  let o0 = (owBodyIdx[p.x + c - c % 3u] + p.y) * 12u;
  let v = SIn(p.z, vec3f(bitcast<f32>(owBodies[o]), bitcast<f32>(owBodies[o + 1u]), bitcast<f32>(owBodies[o + 2u])), vec2f(bitcast<f32>(owBodies[o + 3u]), bitcast<f32>(owBodies[o + 4u])),
    half4(owBodies[o + 5u], owBodies[o + 6u]), unpack4x8unorm(owBodies[o + 7u]), bytes(owBodies[o + 8u]), bytes(owBodies[o + 9u]), unpack4x8unorm(owBodies[o + 10u]), unpack4x8snorm(owBodies[o + 11u]));
  var r: VOut;
  if ((p.w >> 16u) == 1u) { r = vs_ink(v); } else { r = vs_skin(v); }
  r.mat = vec4u(bytes(owBodies[o0 + 8u]));
  if (!on) { r.wpos = vec3f(0.0); }
  return r;
}
fn land(k: u32, j: u32) -> vec3f { return land_of(k, owNodes[j * 2u], owNodes[j * 2u + 1u]); }
fn land_of(k: u32, node: vec4f, morph: vec4f) -> vec3f {
  let q = k / 6u;
  let x = q % 32u;
  let y = q / 32u;
  let i = k % 6u;
  // Two triangles, the cut now one way, now the other.
  var a = array<vec2u, 6>(vec2u(0u, 0u), vec2u(0u, 1u), vec2u(1u, 1u), vec2u(0u, 0u), vec2u(1u, 1u), vec2u(1u, 0u));
  var b = array<vec2u, 6>(vec2u(0u, 0u), vec2u(0u, 1u), vec2u(1u, 0u), vec2u(1u, 0u), vec2u(0u, 1u), vec2u(1u, 1u));
  let g = vec2f(vec2u(x, y) + select(b[i], a[i], (x + y) % 2u == 0u));
  let raw = node.xy + g * node.z;
  let m = sat((distance(raw, frame.cam.xz) - morph.x) / (morph.y - morph.x));
  let p = node.xy + (g - fract(g * 0.5) * 2.0 * m) * node.z;
  return vec3f(p.x, height_at(p), p.y);
}

// ---- What glows, smokes and marks the ground
// How far it is to what stands there, as the game keeps it: the near plane over the depth, nothing for the sky.
fn depth_at(uv: vec2f) -> f32 {
  let d = ray_dir(uv);
  let z = depth(uv) / max(length(d), 1e-3);
  return select(frame.cam_fwd.w / max(z, 1e-3), 0.0, z > 6000.0);
}
fn scene_z(px: vec2f) -> f32 { return view_z(max(depth_at(px * frame.size.zw), 1e-6)); }
fn seen(uv: vec2f) -> vec3f { return scene(uv).rgb; }
fn gain() -> f32 { return pow(clamp(frame.jitter.w / max(frame.fog_col.w, 1e-3) / 0.55, 0.45, 8.0), -0.68); }
// Light with its share of cover, as the screen shows it.
fn fx_out(c: vec4f) -> vec4f {
  let k = clamp(max(c.a, max(c.r, max(c.g, c.b)) * frame.jitter.w), 1e-3, 1.0);
  return vec4f(onto(c.rgb / k) * k, c.a);
}
// Two triangles for a strip of four corners.
fn strip4(k: u32) -> u32 { var c = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u); return c[k]; }
fn spark(k: u32, j: u32) -> POut { return vs_part(strip4(k), j); }
var<storage, read> owTrails: array<f32>;
fn trail(k: u32) -> ROut {
  let o = k * 13u;
  return vs_ribbon(RIn(vec3f(owTrails[o], owTrails[o + 1u], owTrails[o + 2u]), vec2f(owTrails[o + 3u], owTrails[o + 4u]),
    vec4f(owTrails[o + 5u], owTrails[o + 6u], owTrails[o + 7u], owTrails[o + 8u]), vec4f(owTrails[o + 9u], owTrails[o + 10u], owTrails[o + 11u], owTrails[o + 12u])));
}
struct MarkOut { o: MOut, w: vec3f }
fn mark(k: u32, j: u32) -> MarkOut {
  let t = k / 3u; let c = k % 3u;
  let vi = t + select(c, select(0u, 3u - c, c > 0u), t % 2u == 1u);
  let b = 1u << vi;
  let e = vec3f(f32((0x287au & b) != 0u), f32((0x02afu & b) != 0u), f32((0x31e3u & b) != 0u)) * 2.0 - 1.0;
  let m = marks[j];
  return MarkOut(vs_mark(vi, j), m.pos.xyz + e * vec3f(m.pos.w * 1.05, max(m.pos.w * 0.4, 2.5), m.pos.w * 1.05));
}
var<storage, read> owShapeVerts: array<u32>;
var<storage, read> owShapeIdx: array<u32>;
var<storage, read> owShapePieces: array<vec4u>;
fn glow_shape(k: u32, j: u32) -> fx_SOut {
  let p = owShapePieces[j];
  let on = k < p.w;
  let o = (owShapeIdx[p.x + select(0u, k, on)] + p.y) * 9u;
  var r = vs_shape(SVIn(p.z, vec3f(bitcast<f32>(owShapeVerts[o]), bitcast<f32>(owShapeVerts[o + 1u]), bitcast<f32>(owShapeVerts[o + 2u])),
    vec2f(bitcast<f32>(owShapeVerts[o + 3u]), bitcast<f32>(owShapeVerts[o + 4u])), half4(owShapeVerts[o + 5u], owShapeVerts[o + 6u])));
  if (!on) { r.w = frame.cam.xyz; }
  return r;
}
// Edges without steps: along each border between light and dark, the picture is read a little to the side,
// as far as the step it belongs to asks (after Timothy Lottes' FXAA).
fn bright_at(uv: vec2f) -> f32 { return sqrt(lum(max(seen(uv), vec3f(0.0)))); }
fn smoothed(uv: vec2f) -> vec3f {
  let e = 1.0 / mainCamera.resolution;
  let m0 = seen(uv);
  let m = sqrt(lum(max(m0, vec3f(0.0))));
  let n = bright_at(uv - vec2f(0.0, e.y)); let s = bright_at(uv + vec2f(0.0, e.y));
  let w = bright_at(uv - vec2f(e.x, 0.0)); let o = bright_at(uv + vec2f(e.x, 0.0));
  let hi = max(m, max(max(n, s), max(w, o)));
  let span = hi - min(m, min(min(n, s), min(w, o)));
  if (span < max(0.024, hi * 0.085)) { return m0; }
  let nw = bright_at(uv - e); let se = bright_at(uv + e);
  let no = bright_at(uv + vec2f(e.x, -e.y)); let sw = bright_at(uv + vec2f(-e.x, e.y));
  let flat_ = abs(n + s - 2.0 * m) * 2.0 + abs(no + se - 2.0 * o) + abs(nw + sw - 2.0 * w) >= abs(w + o - 2.0 * m) * 2.0 + abs(nw + no - 2.0 * n) + abs(sw + se - 2.0 * s);
  // Towards the side where the border is.
  let l1 = select(w, n, flat_); let l2 = select(o, s, flat_);
  let first = abs(l1 - m) >= abs(l2 - m);
  let off = select(vec2f(e.x, 0.0), vec2f(0.0, e.y), flat_) * select(1.0, -1.0, first);
  let half = 0.5 * (m + select(l2, l1, first));
  let steep = 0.25 * max(abs(l1 - m), abs(l2 - m));
  let along = select(vec2f(0.0, e.y), vec2f(e.x, 0.0), flat_);
  let at = uv + off * 0.5;
  var a = 0.0; var b = 0.0; var da = 0.0; var db = 0.0; var ea = false; var eb = false;
  for (var i = 0; i < 12; i++) {
    let go = select(select(1.0, 2.0, i > 3), 4.0, i > 8);
    if (!ea) { a += go; da = bright_at(at - along * a) - half; ea = abs(da) >= steep; }
    if (!eb) { b += go; db = bright_at(at + along * b) - half; eb = abs(db) >= steep; }
    if (ea && eb) { break; }
  }
  let near = min(a, b);
  let good = (select(db, da, a < b) < 0.0) != (m - half < 0.0);
  let shift = select(0.0, 0.5 - near / (a + b), good);
  // Single dots and lines thinner than a pixel.
  let mean = (2.0 * (n + s + w + o) + nw + no + sw + se) / 12.0;
  let q = smoothstep(0.0, 1.0, sat(abs(mean - m) / span));
  return seen(uv + off * max(shift, q * q * 0.55));
}
// Over the finished picture: a street that is wet, and rain before the lens.
fn weather(c0: vec3f, uv: vec2f) -> vec3f {
  var c = smoothed(uv);
  if (frame.ambient.w < 0.5) { return c; }
  let v = Full(vec4f(uv * frame.size.xy, 0.0, 1.0), uv);
  if (frame.wind.w > 0.0) { let w = fs_wet(v); if (w.a > 0.0) { c = w.rgb; } }
  if (frame.light_dir.w > 0.0) { c += max(fs_rain(v).rgb, vec3f(0.0)); }
  return c;
}

fn pen_at(uv: vec2f) -> f32 { return bright_at(uv); }
// The last look of the game: how it ends in fs_final, from where the light has become colours.
fn finish(c0: vec3f, uv: vec2f) -> vec3f {
  let glow = max(c0 - seen(uv), vec3f(0.0));
  let q = uv - 0.5; let r2 = dot(q, q); let focus = frame.mood.x;
  var c = weather(c0, uv);
  let ca = q * r2 * (0.018 * focus + 0.02 * frame.mood.y);
  if (dot(ca, ca) > 1e-9) { c = vec3f(seen(uv - ca).r, c.g, seen(uv + ca).b); }
  c *= 1.0 - smoothstep(0.12, 0.70, r2) * (0.10 + 0.6 * focus);
  c = 1.0 - (1.0 - sat3(c)) * (1.0 - 0.32 * sat3(glow));
  let y = lum(c);
  let lit = sat((c.r - c.b) / max(c.r, 1e-3) * 1.8 - 0.55);
  let dim = frame.sun_dir.w * (1.0 - frame.ambient.w) * (1.0 - smoothstep(0.08, 0.50, y)) * (1.0 - lit);
  c = mix(c, y * vec3f(0.52, 0.98, 1.70), dim * 0.30);
  if (focus > 0.0) {
    let g = vec3f(y) * vec3f(0.90, 0.96, 1.10) * 0.92;
    let keep = smoothstep(0.07, 0.26, c.r - max(c.g, c.b)) * smoothstep(0.02, 0.10, c.g - c.b * 0.7);
    c = mix(c, g, focus * 0.86 * (1.0 - keep));
    c += vec3f(0.85, 0.40, 0.25) * smoothstep(0.12, 0.55, r2) * focus * 0.16;
  }
  let hurt = max(frame.mood.y, frame.mood.z * (0.55 + 0.25 * sin(frame.cam.w * 5.0)));
  c = mix(c, vec3f(0.42, 0.015, 0.02) * (0.4 + y), smoothstep(0.08, 0.60, r2) * hurt * 0.85);
  if (frame.impact.w > 0.0) { c = mix(c, page(c, uv), frame.impact.w); }
  if (frame.impact.z > 0.5) { c = blow(lum(c), max(lum(glow), 0.12), uv); }
  return pow(sat3(c), vec3f(1.0 / max(frame.impact_col.w, 0.2)));
}

// ---- What throws a shadow
var<private> cast_c: u32;
var<storage, read> owCastInsts: array<Inst>;
var<storage, read> owCastProps: array<vec4u>;
var<storage, read> owCastFolk: array<vec4u>;
var<storage, read> owCastNodes: array<vec4f>;
var<storage, read> owCastFar: array<u32>;
struct Cast { at: vec3f, q: vec2f, uv: vec2f, layer: f32 }
fn thrown(p: vec4f, uv: vec2f, layer: f32) -> Cast { return Cast(cast_seat(p, cast_c), p.xy, uv, layer); }
fn cast_prop(k: u32, j: u32, c: u32) -> Cast {
  cast_c = c;
  let p = owCastProps[c * 12288u + j];
  let on = k < (p.w & 0xffffu);
  let o = (owModelIdx[p.x + select(0u, k, on)] + p.y) * 9u;
  let v = VIn(p.z, vec3f(bitcast<f32>(owModels[o]), bitcast<f32>(owModels[o + 1u]), bitcast<f32>(owModels[o + 2u])), vec2f(bitcast<f32>(owModels[o + 3u]), bitcast<f32>(owModels[o + 4u])),
    half4(owModels[o + 5u], owModels[o + 6u]), unpack4x8unorm(owModels[o + 7u]), bytes(owModels[o + 8u]));
  let r = vs_static_shadow(v);
  return thrown(select(vec4f(2.0), r.pos, on), r.uv, f32(select(31, r.layer, (p.w >> 16u) == 1u)));
}
fn cast_person(k: u32, j: u32, c: u32) -> Cast {
  cast_c = c;
  let p = owCastFolk[c * 8192u + j];
  let on = k < (p.w & 0xffffu);
  let o = (owBodyIdx[p.x + select(0u, k, on)] + p.y) * 12u;
  let v = SIn(p.z, vec3f(bitcast<f32>(owBodies[o]), bitcast<f32>(owBodies[o + 1u]), bitcast<f32>(owBodies[o + 2u])), vec2f(0.0),
    half4(owBodies[o + 5u], owBodies[o + 6u]), unpack4x8unorm(owBodies[o + 7u]), bytes(owBodies[o + 8u]), bytes(owBodies[o + 9u]), unpack4x8unorm(owBodies[o + 10u]), unpack4x8snorm(owBodies[o + 11u]));
  return thrown(select(vec4f(2.0), vs_skin_shadow(v).pos, on), vec2f(0.0), 31.0);
}
fn cast_land(k: u32, j: u32, c: u32) -> Cast {
  cast_c = c;
  return thrown(owSlices.mat[c] * vec4f(land_of(k, owCastNodes[(c * 512u + j) * 2u], owCastNodes[(c * 512u + j) * 2u + 1u]), 1.0), vec2f(0.0), 31.0);
}
fn cast_far(k: u32, j: u32, c: u32) -> Cast {
  cast_c = c;
  let r = vs_imp_shadow(strip4(k), owCastFar[c * 8192u + j]);
  return thrown(r.pos, r.uv, f32(r.layer));
}
fn cast_leaf(q: vec2f, uv: vec2f, layer: f32) -> bool {
  if (any(abs(q) > vec2f(1.0))) { return false; }
  let l = i32(layer + 0.5);
  return l >= 28 || l < 16 || textureSampleLevel(owLeaf, samp_clamp, sheet(uv, l - 16, 8.0), 0.0).a >= 0.42;
}
fn cast_card(q: vec2f, uv: vec2f, layer: f32) -> bool { return all(abs(q) <= vec2f(1.0)) && textureSampleLevel(owFarFar, samp_clamp, sheet(uv, i32(layer + 0.5), 12.0), 0.0).a >= 0.35; }

// ---- The meadow
var<private> ring: Ring;
var<private> the_blade: Blade;
var<storage, read> owPatches: array<vec2f>;
fn blade(k: u32, j: u32, r: u32) -> BladeOut {
  var rings = array<Ring, 4>(Ring(vec4f(0.105, 0.0, 0.0, 15.0), vec4f(0.0085, 5.0, 0.0, 1.0)), Ring(vec4f(0.19, 0.0, 15.0, 42.0), vec4f(0.017, 3.0, 0.0, 1.04)),
    Ring(vec4f(0.46, 0.0, 42.0, 118.0), vec4f(0.046, 1.0, 0.0, 1.10)), Ring(vec4f(0.30, 0.0, 0.0, 62.0), vec4f(0.0, 0.0, 0.0, 1.0)));
  var pieces = array<u32, 4>(5u, 3u, 1u, 4u);
  ring = rings[r];
  let nr = k / 6u; let i = k % 6u + 6u * (j % pieces[r]);
  let c = owPatches[r * 2048u + j / pieces[r]] + vec2f(f32(nr & 15u), f32(nr >> 4u));
  let t = i / 3u; let m = i % 3u;
  let vi = t + select(m, select(0u, 3u - m, m > 0u), t % 2u == 1u);
  if (r == 3u) { the_blade = cs_flower(c); } else { the_blade = cs_grass(c); }
  var o: BladeOut;
  if (the_blade.a.w <= 0.0) { o.pos = vec4f(frame.cam.xyz - frame.cam_fwd.xyz, 1.0); return o; }
  if (r == 3u) { return vs_flower(vi, 0u); }
  return vs_blade(vi, 0u);
}
