struct Blade { a: vec4f, b: vec4f };
struct Ring { a: vec4f, b: vec4f };
@group(2) @binding(0) var<uniform> ring: Ring;
@group(2) @binding(1) var<storage, read> blades: array<Blade>;

struct VOut {
  @builtin(position) pos: vec4f,
  @location(0) normal: vec3f,
  @location(1) uv: vec3f,          // across -1..1, along 0..1, hash
  @location(2) cur: vec4f,
  @location(3) prev: vec4f,
  @location(4) @interpolate(flat) root: vec4f,
  @location(5) misc: vec4f,
};

struct Curve { p: vec3f, t: vec3f };
fn bend(root: vec3f, dir: vec3f, h: f32, lean: f32, along: f32) -> Curve {
  // Quadratic curve that keeps roughly constant length as it leans.
  let l = clamp(lean, 0.0, 1.35);
  let tip = root + dir * h * sin(l) + vec3f(0.0, h * cos(l), 0.0);
  let mid = root + vec3f(0.0, h * 0.58, 0.0) + dir * h * sin(l) * 0.16;
  let a = mix(root, mid, along);
  let b = mix(mid, tip, along);
  return Curve(mix(a, b, along), normalize(b - a + vec3f(0.0, 1e-4, 0.0)));
}

// How far the line of sight goes on behind a blade until it meets the ground: what is drawn
// on the ground is drawn over the grass, not cut up by it (`fs_mark` reads this).
fn reach(wp: vec3f, root: vec3f, n: vec3f) -> f32 {
  let r = max(dot(wp - root, n), 0.0) / max(dot(normalize(frame.cam.xyz - wp), n), 0.10);
  return sqrt(sat(r / 5.0));
}
const GRASS: f32 = 1.0 / 255.0;

struct Push { dir: vec3f, lean: f32 };
fn pushed(root: vec3f, dir: vec3f, lean: f32) -> Push {
  var d = dir * lean;
  for (var i = 0; i < 8; i++) {
    let q = frame.push[i];
    if (q.w <= 0.0) { continue; }
    let v = root - q.xyz;
    let r = length(v.xz);
    if (r < q.w && abs(v.y) < 1.6) {
      let k = sq(1.0 - r / q.w);
      d += vec3f(v.x, 0.0, v.z) / max(r, 0.05) * k * 1.9;
    }
  }
  let l = length(d);
  return Push(d / max(l, 1e-4), l);
}

@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
  let b = blades[ii];
  let segs = ring.b.y;
  let row = f32(vi / 2u);
  let along = row / segs;
  var across = f32(vi & 1u) * 2.0 - 1.0;
  if (row >= segs) { across = 0.0; }
  let root = b.a.xyz;
  let h = b.a.w;
  let face = vec3f(cos(b.b.x), 0.0, sin(b.b.x));
  let wd = vec3f(frame.wind.x, 0.0, frame.wind.y);
  let t = frame.cam.w;
  let g = gust(root.xz, t);
  let g0 = gust(root.xz, t - frame.jitter.w);
  let flut = sin(t * (3.0 + 2.0 * b.b.z) + b.b.z * 40.0) * 0.06;
  let flut0 = sin((t - frame.jitter.w) * (3.0 + 2.0 * b.b.z) + b.b.z * 40.0) * 0.06;
  let d1 = face * (b.b.w + flut) + wd * g * 1.15;
  let d0 = face * (b.b.w + flut0) + wd * g0 * 1.15;
  let p1 = pushed(root, normalize(d1), length(d1));
  let p0 = pushed(root, normalize(d0), length(d0));
  let c1 = bend(root, p1.dir, h, p1.lean, along);
  let c0 = bend(root, p0.dir, h, p0.lean, along);

  let side = normalize(vec3f(-p1.dir.z, 0.0, p1.dir.x) + vec3f(1e-4, 0.0, 0.0));
  let dist = distance(root, frame.cam.xyz);
  // Keep far blades at least about a pixel wide, so the meadow does not sparkle.
  let px = dist * frame.cam_up.w * 2.0 * frame.size.w;
  let taper = 1.0 - pow(along, 2.4);
  var w = max(b.b.y, px * 0.75) * (taper * 0.92 + 0.08);
  // Edge-on blades turn slightly towards the viewer.
  let vdir = normalize(frame.cam.xyz - c1.p);
  let vside = normalize(cross(c1.t, vdir) + vec3f(1e-4, 0.0, 0.0));
  let s = normalize(mix(side, vside * sign(dot(vside, side) + 1e-4), 0.45));
  let off = s * across * w;

  // A meadow is lit as one surface: every blade faces the way the ground does.
  let n = ground_normal(root.xz);

  let wp = c1.p + off;
  var o: VOut;
  o.pos = frame.view_proj * vec4f(wp, 1.0);
  o.normal = n;
  o.uv = vec3f(across, along, b.b.z);
  o.cur = frame.view_proj_clean * vec4f(wp, 1.0);
  o.prev = frame.prev_view_proj * vec4f(c0.p + off, 1.0);
  o.root = vec4f(root, dist);
  o.misc = vec4f(g, reach(wp, root, n), 0.0, 0.0);
  return o;
}

@fragment fn fs(v: VOut) -> GBuf {
  let base = grass_color(v.root.xz);
  let k = v.uv.y;
  let h = v.uv.z;
  let far = smoothstep(22.0, 100.0, v.root.w);
  // Three strokes of paint: the shade at the root, the blade, its bright tip.
  var c = base * mix(vec3f(0.44, 0.60, 0.62), vec3f(1.0), smoothstep(0.14, 0.46, k + (h - 0.5) * 0.16));
  c = mix(c, base * (1.20 + 0.16 * h), smoothstep(0.66, 0.76, k + (h - 0.5) * 0.20));
  // Wind turning the pale undersides up reads as waves across the meadow.
  let wave = smoothstep(0.60, 0.68, v.misc.x / max(frame.wind.z, 0.01));
  c = mix(c, base * 1.25 + vec3f(0.050, 0.060, 0.022), wave * smoothstep(0.46, 0.58, k) * 0.70);
  c = mix(c, base * (1.02 + 0.16 * wave), far * 0.75);
  let ao = 1.0;
  var o: GBuf;
  o.albedo = vec4f(sat3(c), ao);
  o.normal = vec4f(oct_enc(normalize(v.normal)), 0.75 * (0.4 + 0.6 * k), 1.0 / 3.0);
  o.mat = vec4f(mix(0.55, 0.72, far), v.misc.y, 0.0, GRASS);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

// ---- Flowers: a quad with petals cut out in the fragment shader, and one for the stem --

@vertex fn vs_flower(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
  let b = blades[ii];
  // The head, two corners that hold the strip together, and the stem with its leaves.
  let stem = vi > 4u;
  let v = select(min(vi, 3u), max(vi, 6u) - 6u, stem);
  let c = vec2f(f32(v & 1u), f32(v >> 1u)) * 2.0 - 1.0;
  let root = b.a.xyz;
  let t = frame.cam.w;
  let wd = vec3f(frame.wind.x, 0.0, frame.wind.y);
  let face = vec3f(cos(b.b.x), 0.0, sin(b.b.x));
  let d1 = face * 0.12 + wd * gust(root.xz, t) * 0.9;
  let d0 = face * 0.12 + wd * gust(root.xz, t - frame.jitter.w) * 0.9;
  let p1 = pushed(root, normalize(d1), length(d1));
  let p0 = pushed(root, normalize(d0), length(d0));
  let c1 = bend(root, p1.dir, b.a.w, p1.lean, 1.0);
  let c0 = bend(root, p0.dir, b.a.w, p0.lean, 1.0);
  // Tilt towards the sky and the camera.
  let vdir = normalize(frame.cam.xyz - c1.p);
  let n = normalize(c1.t * 0.9 + vdir * 0.9 + face * 0.5);
  let x = normalize(cross(n, face + vec3f(0.01, 0.0, 0.02)));
  let y = cross(n, x);
  var off = (x * c.x + y * c.y) * b.b.y * 1.15;
  var o: VOut;
  let long = distance(c1.p, root);
  if (stem) {
    // From the ground to the head, turned to the camera; from afar nobody sees it.
    let up = (c1.p - root) / max(long, 1e-3);
    let near = step(distance(root, frame.cam.xyz), 16.0);
    off = (normalize(cross(up, vdir) + vec3f(1e-4, 0.0, 0.0)) * c.x * STEM - up * (0.5 - 0.5 * c.y) * long) * near;
  }
  let wp = c1.p + off;
  o.pos = frame.view_proj * vec4f(wp, 1.0);
  o.normal = n;
  o.uv = vec3f(select(c * 1.15, vec2f(c.x * STEM, (0.5 + 0.5 * c.y) * long), stem), b.b.z);
  o.cur = frame.view_proj_clean * vec4f(wp, 1.0);
  o.prev = frame.prev_view_proj * vec4f(c0.p + off, 1.0);
  o.root = vec4f(root, distance(root, frame.cam.xyz));
  o.misc = vec4f(b.b.w, reach(wp, root, ground_normal(root.xz)), f32(stem), long);
  return o;
}

/// Half as wide as a stem with its leaves.
const STEM: f32 = 0.046;

/// The stem, and two leaves that sit on it at different heights.
fn stalk(v: VOut) -> GBuf {
  let p = v.uv.xy;
  let px = max(fwidth(p.x), 1e-5);
  let left = p.x < 0.0;
  let q = vec2f(abs(p.x), p.y - v.misc.w * select(0.30, 0.48, left == (v.uv.z > 0.5)));
  let a = dot(q, vec2f(0.60, 0.80)) / 0.068;
  let leaf = 0.030 * a * (1.0 - a) * step(0.0, a) - abs(dot(q, vec2f(0.80, -0.60)));
  if (max(max(0.0024, px * 0.6) - abs(p.x), leaf) < 0.0) { discard; }
  var o: GBuf;
  o.albedo = vec4f(sat3(grass_color(v.root.xz) * mix(vec3f(0.50, 0.70, 0.66), vec3f(1.06), smoothstep(0.05, 0.6, p.y / v.misc.w))), 1.0);
  o.normal = vec4f(oct_enc(ground_normal(v.root.xz)), 0.6, 1.0 / 3.0);
  o.mat = vec4f(0.6, v.misc.y, 0.0, GRASS);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

@fragment fn fs_flower(v: VOut) -> GBuf {
  if (v.misc.z > 0.5) { return stalk(v); }
  let r = length(v.uv.xy);
  let a = atan2(v.uv.y, v.uv.x) + v.uv.z * 6.0;
  let kind = i32(v.misc.x + 0.5);
  var petals = 5.0;
  var col = vec3f(0.80, 0.80, 0.76);
  var mid = vec3f(0.75, 0.48, 0.05);
  var inner = 0.26;
  switch (kind) {
    case 0: { petals = 11.0; col = vec3f(0.80, 0.79, 0.74); inner = 0.30; }
    case 1: { petals = 5.0; col = vec3f(0.17, 0.20, 0.72); mid = vec3f(0.80, 0.75, 0.45); inner = 0.18; }
    case 2: { petals = 4.0; col = vec3f(0.72, 0.075, 0.045); mid = vec3f(0.02, 0.015, 0.02); inner = 0.24; }
    default: { petals = 6.0; col = vec3f(0.52, 0.16, 0.62); mid = vec3f(0.85, 0.70, 0.20); inner = 0.20; }
  }
  let pc = abs(cos(a * petals * 0.5));
  let edge = mix(0.60, 1.0, pow(pc, 0.55));
  if (r > edge) { discard; }
  var c = col * mix(0.72, 1.12, r) * (0.85 + 0.15 * pc) * (0.85 + 0.3 * v.uv.z);
  c = mix(c, mid, smoothstep(inner + 0.05, inner - 0.04, r));
  var o: GBuf;
  o.albedo = vec4f(sat3(c), 1.0);
  o.normal = vec4f(oct_enc(normalize(v.normal)), 0.8, 1.0 / 3.0);
  // The blue ones drink mana, and shine a little after dark.
  let glow = select(0.0, 0.30 * frame.sun_dir.w, kind == 1);
  o.mat = vec4f(0.7, v.misc.y, sqrt(glow / 32.0), GRASS);
  o.vel = velocity(v.cur, v.prev);
  return o;
}
