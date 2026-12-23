// Instanced props and foliage, and skinned characters. Both end in one surface shader.

struct Inst {
  ps: vec4f,    // position, uniform scale
  rot: vec4f,   // quaternion
  par: vec4f,   // tint variation, LOD fade (-1..1), wind phase, emissive scale
};
@group(2) @binding(0) var<storage, read> insts: array<Inst>;
@group(2) @binding(1) var<storage, read> joints: array<vec4f>;
@group(2) @binding(2) var<storage, read> actors: array<Actor>;
@group(3) @binding(0) var<uniform> cascade: vec4u;

struct VOut {
  @builtin(position) pos: vec4f,
  @location(0) wpos: vec3f,
  @location(1) normal: vec3f,
  @location(2) uv: vec2f,
  @location(3) color: vec4f,
  @location(4) @interpolate(flat) mat: vec4u,
  @location(5) cur: vec4f,
  @location(6) prev: vec4f,
  @location(7) @interpolate(flat) par: vec4f,   // fade, dissolve, flash, spectral
  @location(8) @interpolate(flat) glow: vec4f,
  @location(9) local: vec3f,
  @location(10) @interpolate(flat) ext: vec2f,  // emissive scale, rim light
  @location(11) @interpolate(flat) who: u32,
};

struct VIn {
  @builtin(instance_index) inst: u32,
  @location(0) pos: vec3f,
  @location(1) uv: vec2f,
  @location(2) normal: vec4f,
  @location(3) color: vec4f,
  @location(4) mat: vec4u,
};
struct SIn {
  @builtin(instance_index) inst: u32,
  @location(0) pos: vec3f,
  @location(1) uv: vec2f,
  @location(2) normal: vec4f,
  @location(3) color: vec4f,
  @location(4) mat: vec4u,
  @location(5) joints: vec4u,
  @location(6) weights: vec4f,
  @location(7) hull: vec4f,   // way out of the ink line, pen width
};

fn qrot(q: vec4f, v: vec3f) -> vec3f { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }

fn sway(p: vec3f, root: vec3f, w: f32, phase: f32, leaf: bool, t: f32) -> vec3f {
  if (w <= 0.0) { return p; }
  let g = gust(root.xz + p.xz * 0.15, t);
  let d = vec3f(frame.wind.x, 0.0, frame.wind.y);
  // Whole-tree lean, slow bob, then a quick shiver in the leaves.
  var o = d * (g * 0.9 + 0.12 * sin(t * 0.9 + phase * 6.28)) * w * w * 0.55;
  if (leaf) {
    let s = sin(t * (5.0 + 2.0 * phase) + dot(p, vec3f(3.1, 2.3, 2.7)));
    o += vec3f(s, 0.6 * sin(t * 6.3 + p.x * 4.0), cos(t * 5.1 + p.z * 3.7)) * 0.022 * (0.3 + g * 1.6);
  }
  return p + o - vec3f(0.0, dot(o, o) * 0.25, 0.0);
}

// Leaves grow in sprays, and a spray always shows its face to whoever looks at it: `eye` is the
// way to them. It hangs the way it grew, and its free edge stands forward, so that every spray
// lies over the one below. All four corners come in at the place where it sits.
struct Spray { off: vec3f, n: vec3f, size: f32 };
fn is_spray(m: vec4u) -> bool { let l = m.x & 31u; return l >= 16u && l < 28u && m.w > 0u; }
fn spray(v: VIn, rot: vec4f, scale: f32, eye: vec3f, n: vec3f, roll: f32) -> Spray {
  let size = f32(v.mat.w) * (4.0 / 255.0) * scale;
  let hang = qrot(rot, oct_dec(vec2f(v.mat.yz) / 255.0));
  // Seen from its tip it could hang any way: let it be the same one every time.
  let d = normalize(hang - eye * dot(hang, eye) + cross(eye, vec3f(0.31, 0.20, 0.93)) * 0.06);
  let s = cross(d, eye);
  let down = d * cos(roll) + s * sin(roll);
  let side = cross(down, eye);
  // Half of them are mirrored.
  let c = vec2f((v.uv.x - 0.5) * select(-1.0, 1.0, (v.mat.y & 1u) == 0u), 0.45 - v.uv.y);
  return Spray((side * c.x + (down * 0.92 + eye * 0.46) * c.y) * size, normalize(n + (side * c.x + down * c.y) * 0.5), size);
}

@vertex fn vs_static(v: VIn) -> VOut {
  let i = insts[v.inst];
  let base = i.ps.xyz + qrot(i.rot, v.pos * i.ps.w);
  let leaf = (v.mat.x & 31u) >= 16u && (v.mat.x & 31u) < 28u;
  var w = sway(base, i.ps.xyz, v.normal.w * i.ps.w, i.par.z, leaf, frame.cam.w);
  var wp = sway(base, i.ps.xyz, v.normal.w * i.ps.w, i.par.z, leaf, frame.cam.w - frame.jitter.w);
  var o: VOut;
  o.normal = qrot(i.rot, v.normal.xyz);
  if (is_spray(v.mat)) {
    // They tremble where they sit.
    let phase = dot(base, vec3f(3.1, 2.3, 2.7));
    let roll = 0.09 * v.normal.w * (sin(frame.cam.w * 2.6 + phase) + sin(frame.cam.w * 4.3 + phase * 1.7)) * (0.35 + gust(base.xz, frame.cam.w));
    let s = spray(v, i.rot, i.ps.w, normalize(frame.cam.xyz - w), o.normal, roll);
    w += s.off;
    wp += s.off;
    o.normal = s.n;
  }
  o.pos = frame.view_proj * vec4f(w, 1.0);
  // Far brooks lie on the land, however roughly that is drawn from here.
  if ((v.mat.x & 31u) == 28u) { o.pos.z *= 1.0 + 0.030 * smoothstep(150.0, 420.0, o.pos.w); }
  o.wpos = w;
  o.uv = v.uv;
  o.color = vec4f(v.color.rgb * v.color.rgb * i.par.x, v.color.a);
  o.mat = v.mat;
  o.cur = frame.view_proj_clean * vec4f(w, 1.0);
  o.prev = frame.prev_view_proj * vec4f(wp, 1.0);
  o.par = vec4f(i.par.y, 0.0, 0.0, 0.0);
  o.glow = vec4f(0.0);
  o.local = v.pos;
  o.ext = vec2f(i.par.w, 0.0);
  o.who = 0u;
  return o;
}

struct Skinned { p: vec3f, n: vec3f };
fn skin(base: u32, v: SIn, normal: vec3f) -> Skinned {
  var p = vec3f(0.0);
  var n = vec3f(0.0);
  for (var k = 0u; k < 4u; k++) {
    let w = v.weights[k];
    if (w > 0.0) {
      let j = base + v.joints[k] * 3u;
      let a = joints[j];
      let b = joints[j + 1u];
      let c = joints[j + 2u];
      let q = vec4f(v.pos, 1.0);
      p += w * vec3f(dot(a, q), dot(b, q), dot(c, q));
      n += w * vec3f(dot(a.xyz, normal), dot(b.xyz, normal), dot(c.xyz, normal));
    }
  }
  return Skinned(p, n);
}

@vertex fn vs_skin(v: SIn) -> VOut { return figure(v.inst, v, skin(u32(actors[v.inst].root.x), v, v.normal.xyz), vec3f(0.0)); }

// The ink line round a figure: its own back faces, pushed outwards by the width of a pen
// and a little away from the eye, so that only the outline shows.
@vertex fn vs_ink(v: SIn) -> VOut {
  let s = skin(u32(actors[v.inst].root.x), v, v.hull.xyz);
  let q = s.p - frame.cam.xyz;
  let z = max(dot(q, frame.cam_fwd.xyz), 0.05);
  let size = length(joints[u32(actors[v.inst].root.x)].xyz);
  // Always the same on the screen, but never fat on somebody far away.
  let w = min(z * frame.cam_up.w * 0.0034, 0.0046 * sqrt(size)) * v.hull.w;
  let n = normalize(s.n);
  return figure(v.inst, v, Skinned(s.p, n), n * w + normalize(q) * w * 0.8);
}

// Too much power for one body: a line of it round the ink, as wide as a pen is, trembling on
// twelves like everything that burns here. The tongues that climb from it are in fx.wgsl.
@vertex fn vs_aura(v: SIn) -> VOut {
  let a = actors[v.inst];
  let s = skin(u32(a.root.x), v, v.hull.xyz);
  let size = length(joints[u32(a.root.x)].xyz);
  let t = floor(frame.cam.w * 12.0) / 12.0 + f32(v.inst) * 3.7;
  let n = normalize(s.n);
  let q = v.pos;
  let k = vnoise3(vec3f(q.x * 5.2, q.y * 2.7 - t * 3.6, q.z * 5.2 + 9.0)) * 0.70 + vnoise3(vec3f(q.x * 12.0, q.y * 6.0 - t * 8.0, q.z * 12.0)) * 0.30;
  let reach = smoothstep(0.40, 0.75, k);
  let z = max(dot(s.p - frame.cam.xyz, frame.cam_fwd.xyz), 0.1);
  let w = min(z * frame.cam_up.w * mix(0.0078, 0.0128, reach), mix(0.012, 0.020, reach) * size);
  var o = figure(v.inst, v, Skinned(s.p, n), n * w * sat(a.aura.w * 3.0) * step(0.01, v.hull.w));
  o.pos.z *= o.pos.w / (o.pos.w + 0.2 * size);
  o.uv = vec2f(reach, 0.0);
  return o;
}

// `who` comes by itself, because Firefox 162 forgets which instance it is drawing when the
// number travels inside of `v`: everybody then had the face of the first one.
fn figure(who: u32, v: SIn, s0: Skinned, push: vec3f) -> VOut {
  let a = actors[who];
  let s = Skinned(s0.p + push, s0.n);
  var pr = skin(u32(a.root.y), v, v.normal.xyz);
  pr.p += push;
  var o: VOut;
  o.who = who;
  o.pos = frame.view_proj * vec4f(s.p, 1.0);
  o.wpos = s.p;
  o.normal = s.n;
  o.uv = v.uv;
  // Eyes and runes that shine keep their own colour, whatever the body is dipped in.
  // Below no flash at all they go out, down to -1.
  let lit = 1.0 + min(a.root.w, 0.0);
  o.color = vec4f(v.color.rgb * v.color.rgb * select(a.tint.rgb, vec3f(mix(0.10, 1.0, lit)), v.mat.w > 45u), v.color.a);
  o.mat = v.mat;
  o.cur = frame.view_proj_clean * vec4f(s.p, 1.0);
  o.prev = frame.prev_view_proj * vec4f(pr.p, 1.0);
  // Below nothing it is not dissolving but only see-through, for whoever stands before the lens.
  o.par = vec4f(1.0 + min(a.root.z, 0.0), max(a.root.z, 0.0), max(a.root.w, 0.0), a.tint.w);
  o.glow = a.glow;
  o.local = v.pos;
  // Never quite zero: this is also how ground marks tell a body from the ground.
  o.ext = vec2f(lit, max(a.glow.w, 0.02));
  return o;
}

fn cut(px: vec2f, fade: f32) -> bool {
  // Complementary dither, so a pair of LODs always covers every pixel once.
  let t = ign(px);
  return select((t < -fade), (t >= fade), fade >= 0.0) && abs(fade) < 1.0;
}

@fragment fn fs(v: VOut, @builtin(front_facing) front: bool) -> GBuf {
  let layer = i32(v.mat.x & 31u);
  let mdl = v.mat.x >> 5u;
  var rough = f32(v.mat.y) / 255.0;
  var metal = f32(v.mat.z) / 255.0;
  var emis = sq(f32(v.mat.w) / 255.0) * 32.0 * v.ext.x;
  var n = normalize(v.normal);
  var alb = v.color.rgb;
  var ao = v.color.a;
  var trans = 0.0;

  // Sample everything up front: derivatives need uniform control flow.
  let sc = LAYER_SCALE[clamp(layer, 0, 15)];
  var t = lay(clamp(layer, 0, 15), v.uv * sc);
  let la = textureSample(leaf_albedo, samp_clamp, v.uv, clamp(layer - 16, 0, 14));
  let ln = textureSample(leaf_normal, samp_clamp, v.uv, clamp(layer - 16, 0, 14));
  var nt = perturb(n, v.wpos, v.uv, t.n, 1.0);
  let nl = perturb(n, v.wpos, v.uv, ln.xy * 2.0 - 1.0, 0.15);
  let gx = dpdx(v.wpos) * 0.115;
  let gy = dpdy(v.wpos) * 0.115;

  let body = v.ext.y > 0.0;
  let puv = max(max(length(dpdx(v.uv)), length(dpdy(v.uv))), 1e-5);
  let pup = max(fwidth(v.uv.y), 1e-5);
  let pux = max(fwidth(v.uv.x), 1e-5);
  let puw = max(length(dpdx(v.wpos)), length(dpdy(v.wpos)));

  if (cut(v.pos.xy, v.par.x)) { discard; }
  // Nothing hangs in front of the lens: leaves thin out early, the rest up close.
  let away = distance(v.wpos, frame.cam.xyz);
  let leafy = layer >= 16 && layer < 28;
  if (leafy) { rough = 0.9; metal = 0.0; emis = 0.0; }
  var near = smoothstep(0.20, 0.75, away);
  if (leafy || (mdl == 1u && layer == 31)) {
    // What hangs between the lens and the hero, not the bush beside him.
    near = mix(smoothstep(0.5, 1.6, away), smoothstep(2.0, 6.8, away), smoothstep(-0.3, 0.8, v.wpos.y - frame.cam.y));
  } else if (layer == 12) { near = smoothstep(0.6, 2.8, away); }
  // Scenes are framed on purpose.
  if (v.ext.y > 0.0 && frame.lens.w > 0.5) { near = smoothstep(0.04, 0.14, away); }
  if (frame.hero.w > 0.0 && !body) {
    // Whatever stands between the lens and the hero opens around him: a round window, the same
    // size on the screen however near it is.
    let ax = frame.hero.xyz - frame.cam.xyz;
    let far = max(length(ax), 0.01);
    let q = v.wpos - frame.cam.xyz;
    let along = dot(q, ax) / far;
    let off = length(q - ax * (along / far)) * far / max(along, 0.05);
    near = min(near, 1.0 - 0.80 * frame.hero.w * smoothstep(1.10, 0.62, off) * smoothstep(0.35, 0.80, far - along) * step(0.0, along));
  }
  if (ign(v.pos.xy) >= near) { discard; }

  if (mdl == 5u) {
    // Boulders: from three sides, so nothing stretches and all of them have the same grain.
    let q = v.wpos * 0.115;
    var w = max(abs(n) - 0.30, vec3f(0.0));
    w *= w;
    w /= w.x + w.y + w.z;
    let a = lay_grad(layer, q.zy, gx.zy, gy.zy);
    let b = lay_grad(layer, q.xz + 0.37, gx.xz, gy.xz);
    let c = lay_grad(layer, q.xy + 0.71, gx.xy, gy.xy);
    t.alb = a.alb * w.x + b.alb * w.y + c.alb * w.z;
    t.r = a.r * w.x + b.r * w.y + c.r * w.z;
    t.ao = a.ao * w.x + b.ao * w.y + c.ao * w.z;
    // Planes first, grain second.
    if (layer == 3) { t.alb = mix(t.alb, vec3f(0.400, 0.380, 0.410), 0.45); }
    nt = normalize(n + vec3f(0.0, a.n.yx) * w.x + vec3f(b.n.x, 0.0, b.n.y) * w.y + vec3f(c.n, 0.0) * w.z);
    if (metal > 0.0) {
      // Moss: on top, and in tongues down the sides. What counts is how deep below the top it is.
      let m = v.wpos;
      let big = vnoise3(vec3f(m.x * 2.1, m.y * 0.45, m.z * 2.1) + 3.0);
      let small = vnoise3(vec3f(m.x * 7.0, m.y * 1.7, m.z * 7.0));
      let left = 0.02 + 0.72 * sq(big) + 0.20 * (small - 0.35) - (1.0 - metal) * 4.0;
      let e = clamp(fwidth(left), 0.003, 0.2);
      var g = mix(vec3f(0.150, 0.262, 0.050), vec3f(0.268, 0.405, 0.075), smoothstep(-0.03, 0.03, 0.55 * big + 0.45 * small - 0.46));
      // Its lower rim lies in its own shade.
      g = mix(g, vec3f(0.075, 0.150, 0.045), smoothstep(0.045 + e, 0.045 - e, left) * step(metal, 0.97));
      t.alb = mix(t.alb, g / max(alb, vec3f(0.02)), smoothstep(-e, e, left));
      metal = 0.0;
    }
  }
  if (body) {
    // Figures are painted flat: no weave, no grain, no pores.
    if (mdl == 6u) {
      // Which side of the head is turned to the eye.
      let h = u32(actors[v.who].root.x) + 12u;
      let to = frame.cam.xyz - v.wpos;
      let x = dot(to, vec3f(joints[h].x, joints[h + 1u].x, joints[h + 2u].x));
      let z = dot(to, vec3f(joints[h].z, joints[h + 1u].z, joints[h + 2u].z));
      // And on which cheek the light falls.
      let ax = vec3f(joints[h].x, joints[h + 1u].x, joints[h + 2u].x);
      let sun = dot(frame.light_dir.xyz, normalize(ax));
      let long = max(length(vec2f(x, z)), 1e-4);
      let drawn = draw_face(v.uv, puv, alb, actors[v.who], x / long, sun);
      // From behind there is a cheek to see and nothing drawn on it.
      let seen = 1.0 - smoothstep(0.10, 0.42, z / long);
      alb = mix(alb, drawn.col, seen);
      emis += drawn.emis * seen;
      trans = drawn.eye * seen;
      // What is drawn as shade is turned away from the light.
      n = normalize(mix(n, -frame.light_dir.xyz, drawn.shade * seen));
    }
    if (mdl == 7u) {
      let lean = dot(n, frame.light_dir.xyz);
      trans = shine(v.uv, vec2f(pux, pup), v.wpos, actors[v.who].eye, lean);
      let away = turned(v.wpos, v.who, n);
      let edge = max(fwidth(away), 0.004);
      if (v.uv.x > 2.0) {
        // On fair hair that shade is violet, or it would look like smoked glass.
        let fair = smoothstep(0.25, 0.75, max(alb.r, max(alb.g, alb.b))) * (1.0 - smoothstep(0.10, 0.40, max(alb.r, max(alb.g, alb.b)) - min(alb.r, min(alb.g, alb.b))));
        alb *= mix(vec3f(1.0), mix(vec3f(0.70), vec3f(0.715, 0.710, 0.850), fair), sat(0.5 - (away + 0.085) / edge));
      }
      alb = strands(alb, v.uv, pux, rough);
      rough = 0.6;
      alb = mix(alb, actors[v.who].line.rgb * 0.55 + vec3f(0.012, 0.010, 0.014), through_hair(v.wpos, v.who, puw));
    }
  } else if (layer < 16) {
    alb *= t.alb;
    n = nt;
    rough = sat(rough * (0.55 + 0.6 * t.r));
    ao *= t.ao;
  } else if (layer < 28) {
    if (la.a < 0.42) { discard; }
    alb *= la.rgb * la.rgb;
    n = nl;
    trans = ln.z;
    ao *= ln.w;
  }

  if (layer == 30) { emis *= mix(0.10, 1.0, frame.sun_dir.w); }
  if (layer == 29) {
    // A window by day is a piece of sky with two strokes of light across it.
    let d = fract((v.uv.x + v.uv.y * 0.55) * 0.74 + v.wpos.y * 0.13);
    let stroke = max(step(abs(d - 0.30), 0.085), step(abs(d - 0.47), 0.028));
    let sky = mix(vec3f(0.075, 0.215, 0.360), vec3f(0.190, 0.430, 0.600), smoothstep(0.55, 0.60, d));
    alb = mix(mix(sky, vec3f(0.620, 0.860, 0.960), stroke), alb, frame.sun_dir.w);
    emis *= frame.sun_dir.w;
    rough = 0.6;
  }
  if (layer == 28) {
    // Falling water: long strokes sliding down, torn along the sides.
    let t = frame.cam.w;
    let a = textureSampleLevel(noise_tex, samp, vec2f(v.uv.x / 7.0, v.uv.y / 52.0 - t * 0.20), 0.0).g;
    let b = textureSampleLevel(noise_tex, samp, vec2f(v.uv.x / 2.9 + 0.37, v.uv.y / 24.0 - t * 0.44), 0.0).b;
    let k = a * 0.62 + b * 0.38;
    let calm = smoothstep(140.0, 520.0, away);
    if (ao + (k - 0.5) * mix(1.5, 0.15, calm) < 0.30) { discard; }
    alb = mix(vec3f(0.170, 0.500, 0.700), vec3f(0.420, 0.760, 0.890), smoothstep(0.40, 0.43, k));
    alb = mix(alb, vec3f(0.900, 0.970, 1.000), max(smoothstep(0.51, 0.54, k), smoothstep(0.62, 0.45, ao + (b - 0.5) * 0.8)));
    alb = mix(alb, vec3f(0.780, 0.860, 0.940), calm);
    emis *= 1.0 - 0.9 * frame.sun_dir.w;
    ao = 1.0;
  }
  if (mdl == 1u && layer >= 28) { trans = 0.55; }
  if (mdl == 2u && !body) { trans = 0.6; }
  if (mdl == 3u && layer == 31 && !body) {
    // Strands: fine streaks along each lock, which also break up the highlight.
    let s = vnoise3(vec3f(v.uv.x * 900.0, v.uv.y * 9.0, 3.0)) * 0.6 + vnoise3(vec3f(v.uv.x * 2300.0, v.uv.y * 14.0, 7.0)) * 0.4;
    alb *= 0.45 + 1.1 * s;
    rough = sat(rough + (s - 0.5) * 0.7);
  }
  if (mdl == 4u) {
    // Eyeball: uv is the position on the front of the eye, iris radius 1.
    let r = length(v.uv);
    let ang = atan2(v.uv.y, v.uv.x);
    let fib = 0.75 + 0.35 * sin(ang * 23.0) * sin(ang * 7.0 + 1.3);
    let iris = v.color.rgb * mix(1.5, 0.6, smoothstep(0.25, 0.95, r)) * fib;
    alb = mix(iris, vec3f(0.62, 0.60, 0.58), smoothstep(0.94, 1.06, r));
    alb = mix(vec3f(0.006), alb, smoothstep(0.38, 0.46, r));
    alb *= mix(0.35, 1.0, smoothstep(1.02, 0.92, r) + smoothstep(1.0, 1.10, r));
    alb *= mix(0.45, 1.0, smoothstep(1.15, 0.1, v.uv.y));
    rough = 0.12;
    trans = 0.25;
    emis += 1.2 * smoothstep(0.24, 0.16, distance(v.uv, vec2f(-0.34, 0.42)));
  }

  // A leaf is lit as part of its clump, whichever way the card is turned.
  if (!front && mdl != 1u) { n = -n; }

  // Dying things burn away along a noisy edge.
  if (v.par.y > 0.0) {
    let k = vnoise3(v.local * 9.0) * 0.6 + vnoise3(v.local * 23.0) * 0.4;
    let e = k - v.par.y * 1.08 + 0.04;
    if (e < 0.0) { discard; }
    let hot = smoothstep(0.09, 0.0, e);
    alb = mix(alb, v.glow.rgb + 0.02, hot);
    emis += hot * 14.0;
  }
  // A hit flashes the whole body.
  alb = mix(alb, vec3f(1.0), v.par.z * 0.6);
  emis += v.par.z * 0.55;

  // An afterimage: nothing but the shape, one flat colour with a bright rim.
  if (v.par.w > 1.5) {
    let f = 1.0 - sat(dot(n, normalize(frame.cam.xyz - v.wpos)));
    let c = mix(v.glow.rgb * 0.62, mix(v.glow.rgb, vec3f(1.0), 0.45) * 1.3, step(0.62, f)) * on_screen();
    let e = max(max(c.r, max(c.g, c.b)), 1.0);
    alb = c / e;
    emis = e;
    metal = 0.0;
  } else if (v.par.w > 0.0) {
    // Echoes: a body cut out of the night. Lines of light follow its form, others climb it like
    // cracks in black glass, and it burns along the edge.
    let f = 1.0 - sat(dot(n, normalize(frame.cam.xyz - v.wpos)));
    let flow = vnoise3(v.local * 6.5 - vec3f(0.0, floor(frame.cam.w * 12.0) * 0.09, 0.0));
    let hue = v.glow.rgb / max(max(v.glow.r, max(v.glow.g, v.glow.b)), 1e-3);
    // As wide as a pen, near and far.
    let fw = clamp(fwidth(f), 0.002, 0.20);
    let lw = clamp(fwidth(flow), 0.002, 0.10);
    let pen = max(0.9 * lw, 0.0045);
    let near = smoothstep(26.0, 9.0, distance(v.wpos, frame.cam.xyz));
    let vein = sat((pen - abs(flow - 0.55)) / lw + 0.5) * smoothstep(0.10, 0.34, f) * near;
    let form = sat((max(1.1 * fw, 0.012) - abs(f - 0.60)) / fw + 0.5);
    var c = vec3f(0.0016, 0.0012, 0.0034);
    // A little light on what is turned up, or it would be a hole in the picture.
    c = mix(c, hue * hue * 0.0075 + vec3f(0.0034, 0.0024, 0.0060), step(0.45, n.y));
    c = mix(c, hue * 0.85, max(vein * 0.80, form * 0.90));
    c = mix(c, hue * 1.15, step(0.80, f));
    c = mix(c, mix(hue, vec3f(1.0), 0.62) * 1.3, step(0.90, f));
    // Their eyes are awake.
    if (emis > 1.0 || (mdl == 6u && trans > 0.5)) { c = vec3f(1.55, 1.32, 1.05); }
    c *= on_screen() * max(max(v.glow.r, max(v.glow.g, v.glow.b)) / 0.80, 0.25);
    let e = max(max(c.r, max(c.g, c.b)), 1.0);
    alb = mix(alb, c / e, v.par.w);
    emis = mix(emis, e, v.par.w);
    metal *= 1.0 - v.par.w;
  }

  var o: GBuf;
  o.albedo = vec4f(sat3(alb), ao);
  var m = select(select(select(0.0, 1.0, mdl == 1u), 2.0, mdl == 2u || mdl == 4u), 3.0, mdl == 3u);
  if (body) {
    // Cloth and metal, skin, hair.
    m = select(select(0.0, 2.0, mdl == 2u || mdl == 4u || mdl == 6u), 3.0, mdl == 7u);
    if (mdl == 6u) { metal = 1.0; } else if (mdl == 2u || mdl == 7u) { metal = 0.0; }
  }
  o.normal = vec4f(oct_enc(n), trans, m / 3.0);
  // Marks on the ground must not climb walls and pillars, so those count as bodies too.
  let wall = (layer < 16 || layer >= 28) && normalize(v.normal).y < 0.45;
  o.mat = vec4f(max(rough, 0.05), metal, sqrt(sat(emis / 32.0)), max(v.ext.y, select(0.0, 0.016, wall)));
  o.vel = velocity(v.cur, v.prev);
  return o;
}

// The light on hair: a band round the head at the height of the brow. Every lock carries its own
// piece of it: a long leaf that lies the way the hair runs, crisp below and fading above, and a thin
// one beside it. None is as high as its neighbour, and here and there one is left out. The edge of a
// lock that faces the light has a bright line just inside it.
fn shine(uv: vec2f, px: vec2f, w: vec3f, face: vec4f, lean: f32) -> f32 {
  let id = floor((uv.x + 2.0) * 0.25);
  if (uv.y < 0.02 || px.x > 0.9) { return 0.0; }
  var a = uv.x - id * 4.0;
  var cell = id;
  var pa = px.x;
  if (id < 1.0) {
    // The mass over the crown, cut into fields as it goes round.
    let q = a * 5.0;
    cell = -1.0 - (floor(q) + 20.0);
    a = (q - floor(q)) * 2.0 - 1.0;
    pa = px.x * 10.0;
  }
  let own = hash22(floor(vec2f(face.x * 1.0e4 + face.w * 3.0e4, face.y * 2.0e4 + face.z * 1.0e4)));
  let h = hash22(vec2f(cell, 7.0 + floor(own.x * 90.0)));
  let g = hash22(vec2f(cell + 0.5, 19.0));
  var k = 0.0;
  if (h.x < 0.82) {
    let up = normalize(frame.cam.xyz - w).y;
    let c = 0.850 + 0.024 * own.y + 0.056 * (h.y - 0.5) + 0.10 * up;
    let big = clamp(px.y / max(pa, 1e-4) * 2.1, 0.030, 0.094) * mix(0.80, 1.20, g.y);
    for (var i = 0.0; i < 1.5; i += 1.0) {
      let r = hash22(vec2f(cell * 1.3 + i * 7.1, 31.0 + i * 3.0));
      let side = select(-1.0, 1.0, g.x > 0.5);
      let s = side * select(0.14 * r.x - 0.24, 0.40 + 0.16 * r.x, i > 0.5);
      let long = big * select(1.0, mix(0.50, 0.85, r.y), i > 0.5);
      let t = (uv.y - c + select(0.0, 0.022 * (r.y - 0.4), i > 0.5)) / long;
      let wide = select(mix(0.27, 0.38, r.y), mix(0.07, 0.12, r.x), i > 0.5) * max(1.0 - t * t, 0.0) * (1.0 - 0.25 * t);
      let on = sat(0.5 - (abs(a - s) - wide) / pa) * step(abs(t), 1.0) * smoothstep(0.0, pa * 0.6, wide);
      k = max(k, on * mix(1.0, 0.30, smoothstep(-0.35, 1.0, t)));
    }
  }
  if (id >= 1.0) {
    let e = abs(a);
    let rim = sat(0.5 - (abs(e - 0.80) - 0.045) / pa) * smoothstep(0.30, 0.42, lean) * smoothstep(0.30, 0.10, pa) * smoothstep(0.84, 0.70, uv.y);
    k = max(k, rim * 0.45);
  }
  return k;
}

/// A lock has a side that is turned away from the light, and that one is painted darker. What
/// counts is how it turns compared to the head as a whole.
fn turned(w: vec3f, who: u32, n: vec3f) -> f32 {
  let h = u32(actors[who].root.x) + 12u;
  let k = actors[who];
  let m = mat3x3f(vec3f(joints[h].x, joints[h + 1u].x, joints[h + 2u].x), vec3f(joints[h].y, joints[h + 1u].y, joints[h + 2u].y), vec3f(joints[h].z, joints[h + 1u].z, joints[h + 2u].z));
  let at = vec3f(joints[h].w, joints[h + 1u].w, joints[h + 2u].w);
  let ball = normalize(w - at - m * (k.seat.xyz + vec3f(0.0, 0.0, 0.016) * k.seat.w));
  return dot(n - ball * dot(n, ball), normalize(frame.light_dir.xyz * vec3f(1.0, 0.35, 1.0)));
}

/// A few dark lines that run up from the ends, where strands lie side by side. `along` says how
/// far down the lock this is, from 0.5 to 1.
fn strands(alb: vec3f, uv: vec2f, px: f32, along: f32) -> vec3f {
  let id = floor((uv.x + 2.0) * 0.25);
  if (id < 1.0 || px > 0.35) { return alb; }
  let t = along * 2.0 - 1.0;
  let a = uv.x - id * 4.0;
  var k = 0.0;
  for (var i = 0.0; i < 1.5; i += 1.0) {
    let r = hash22(vec2f(id * 1.7 + i * 5.3, 11.0 + i));
    let s = (i - 0.5) * 0.72 + 0.44 * (r.x - 0.5);
    let up = mix(0.12, 0.62, r.y);
    let w = 0.034 * smoothstep(up, up + 0.30, t) * smoothstep(1.02, 0.90, t);
    k = max(k, sat(0.5 - (abs(a - s) - w) / px) * step(up, t) * step(0.25, r.x));
  }
  return alb * mix(1.0, 0.42, k * smoothstep(0.35, 0.12, px));
}

/// Brows show through whatever hair hangs before them, as they do in drawings.
fn through_hair(w: vec3f, who: u32, px: f32) -> f32 {
  let h = u32(actors[who].root.x) + 12u;
  let m = mat3x3f(vec3f(joints[h].x, joints[h + 1u].x, joints[h + 2u].x), vec3f(joints[h].y, joints[h + 1u].y, joints[h + 2u].y), vec3f(joints[h].z, joints[h + 1u].z, joints[h + 2u].z));
  let size = length(m[0]);
  let at = vec3f(joints[h].w, joints[h + 1u].w, joints[h + 2u].w);
  let k = actors[who];
  let big = k.seat.w;
  if (big <= 0.0) { return 0.0; }
  // Into the head: there the front of it is a round wall.
  let p = ((transpose(m) * (w - at)) / (size * size) - k.seat.xyz) / big;
  let d = normalize(transpose(m) * (w - frame.cam.xyz));
  if (p.z > -0.040 || d.z < 0.25 || abs(p.y) > 0.07) { return 0.0; }
  let r = vec2f(0.0740, 0.0885);
  let o = vec2f(p.x, p.z - 0.013) / r;
  let v = d.xz / r;
  let qa = dot(v, v);
  let qb = dot(o, v);
  let qc = dot(o, o) - 1.0;
  let disc = qb * qb - qa * qc;
  if (disc < 0.0) { return 0.0; }
  let t = (-qb - sqrt(disc)) / qa;
  if (t < -0.008 || t > 0.055) { return 0.0; }
  let q = p + d * t;
  let th = atan2(q.x, -(q.z - 0.012));
  let uv = vec2f(0.45 * q.x + 0.55 * 0.080 * th, q.y);
  let pu = px / (size * big) * 1.2;
  // Only as long as one looks at the face: from the side they would hang in the hair.
  let r3 = come_round(k, uv.x, -d.x / max(length(d.xz), 1e-4));
  return brows(uv, pu, r3) * 0.55 * smoothstep(0.62, 0.80, d.z);
}

// Ink: the colour of whatever it surrounds, nearly black.
@fragment fn fs_aura(v: VOut) -> GBuf {
  if (cut(v.pos.xy, v.par.x) || v.par.y > 0.5) { discard; }
  if (ign(v.pos.xy) >= smoothstep(0.6, 1.8, distance(v.wpos, frame.cam.xyz))) { discard; }
  let au = actors[v.who].aura;
  // Two in one body: his right burns blue, his left like embers.
  let hue = select(au.rgb, select(vec3f(0.92, 0.17, 0.05), vec3f(0.035, 0.27, 1.0), v.local.x > 0.0), au.w > 1.0);
  let c = mix(hue, vec3f(1.0), 0.16) * 1.15 * on_screen();
  let e = max(max(c.r, max(c.g, c.b)), 1.0);
  var o: GBuf;
  o.albedo = vec4f(c / e, 1.0);
  o.normal = vec4f(oct_enc(-frame.cam_fwd.xyz), 0.0, 0.0);
  o.mat = vec4f(1.0, 0.0, sqrt(min(e / 32.0, 1.0)), 0.0);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

@fragment fn fs_ink(v: VOut) -> GBuf {
  if (cut(v.pos.xy, v.par.x)) { discard; }
  let away = distance(v.wpos, frame.cam.xyz);
  if (ign(v.pos.xy) >= select(smoothstep(0.20, 0.75, away), smoothstep(0.04, 0.14, away), frame.lens.w > 0.5)) { discard; }
  let emis = sq(f32(v.mat.w) / 255.0) * 32.0;
  if (emis > 0.8) { discard; }
  if (v.par.y > 0.0) {
    let k = vnoise3(v.local * 9.0) * 0.6 + vnoise3(v.local * 23.0) * 0.4;
    if (k - v.par.y * 1.08 + 0.04 < 0.06) { discard; }
  }
  let alb = mix(v.color.rgb * v.color.rgb * vec3f(0.22, 0.17, 0.20) + v.color.rgb * vec3f(0.030, 0.022, 0.028), vec3f(1.0), v.par.z * 0.6);
  var o: GBuf;
  o.albedo = vec4f(alb, 1.0);
  o.normal = vec4f(oct_enc(-frame.cam_fwd.xyz), 0.0, 0.0);
  o.mat = vec4f(1.0, 0.0, sqrt(v.par.z * 0.55 / 32.0), 0.02);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

struct SOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) @interpolate(flat) layer: i32,
};
@vertex fn vs_static_shadow(v: VIn) -> SOut {
  let i = insts[v.inst];
  let base = i.ps.xyz + qrot(i.rot, v.pos * i.ps.w);
  let layer = i32(v.mat.x & 31u);
  var w = sway(base, i.ps.xyz, v.normal.w * i.ps.w, i.par.z, layer >= 16 && layer < 28, frame.cam.w);
  if (is_spray(v.mat)) {
    // Set back a little, or every spray would lie in the shade of its own edge.
    let s = spray(v, i.rot, i.ps.w, frame.light_dir.xyz, vec3f(0.0, 1.0, 0.0), 0.0);
    w += s.off - frame.light_dir.xyz * s.size * 0.42;
  }
  return SOut(frame.shadow_mat[cascade.x] * vec4f(w, 1.0), v.uv, layer);
}
@vertex fn vs_skin_shadow(v: SIn) -> SOut {
  let s = skin(u32(actors[v.inst].root.x), v, v.normal.xyz);
  return SOut(frame.shadow_mat[cascade.x] * vec4f(s.p, 1.0), v.uv, 31);
}
@fragment fn fs_leaf_shadow(v: SOut) {
  let a = textureSample(leaf_albedo, samp_clamp, v.uv, clamp(v.layer - 16, 0, 14)).a;
  if (v.layer < 28 && a < 0.42) { discard; }
}
