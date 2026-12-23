// Paints a handful of clouds once at start-up: heaps of balls, with smaller balls sitting on
// them, and smaller ones on those. Kept are the way each point faces, how deep it lies in the
// creases and the outline, so that any light can be put on them later.

@group(0) @binding(0) var out: texture_storage_2d_array<rgba8unorm, write>;

fn rnd(i: u32) -> f32 {
  let s = i * 747796405u + 2891336453u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return f32(((w >> 22u) ^ w) & 0xffffffu) / 16777216.0;
}
fn bump(x: f32, at: f32, w: f32) -> f32 { return exp(-(x - at) * (x - at) / (w * w)); }

// How high each cloud stands above its foot, from one end to the other.
fn profile(kind: u32, x: f32) -> f32 {
  switch (kind) {
    case 0u: { return 0.16 + 0.60 * bump(x, -0.05, 0.30) + 0.16 * bump(x, 0.45, 0.20); }
    case 1u: { return 0.14 + 0.46 * bump(x, -0.36, 0.22) + 0.62 * bump(x, 0.22, 0.24); }
    case 2u: { return 0.12 + 0.26 * bump(x, -0.35, 0.30) + 0.18 * bump(x, 0.35, 0.28); }
    case 3u: { return 0.14 + 0.66 * bump(x, 0.28, 0.26) + 0.30 * bump(x, -0.18, 0.26); }
    case 4u: { return 0.10 + 0.36 * bump(x, 0.05, 0.34); }
    default: { return 0.18 + 0.42 * bump(x, -0.42, 0.20) + 0.50 * bump(x, 0.02, 0.22) + 0.34 * bump(x, 0.44, 0.18); }
  }
}

struct Hit { z: f32, n: vec3f, edge: f32, top: f32 };
fn ball(h: Hit, p: vec2f, c: vec3f, r: f32, a: vec3f, ar: f32, b: vec3f, br: f32) -> Hit {
  var o = h;
  let d = p - c.xy;
  let l2 = dot(d, d);
  o.edge = max(o.edge, r - sqrt(l2));
  if (l2 >= r * r) { return o; }
  let z = c.z + sqrt(r * r - l2);
  if (z > o.z) {
    o.z = z;
    let q = vec3f(p, z);
    // Its own roundness, that of the ball it sits on, and that of the whole heap.
    o.n = normalize((q - c) / r * 0.50 + (q - a) / ar * 0.42 + (q - b) / br * 0.44);
    // Light pools on the upper side of every ball, shade between them.
    o.top = (q.y - c.y) / r;
  }
  return o;
}

@compute @workgroup_size(8, 8) fn cs(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec2f(textureDimensions(out));
  if (any(vec2f(id.xy) >= dim)) { return; }
  let uv = (vec2f(id.xy) + 0.5) / dim;
  let p = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y);
  let kind = id.z % 6u;
  let seed = kind * 4096u + 17u;
  var h = Hit(-9.0, vec3f(0.0, 0.0, 1.0), -1.0, 0.0);
  let count = 20u;
  for (var i = 0u; i < count; i++) {
    let k = seed + i * 97u;
    let x = ((f32(i) + rnd(k)) / f32(count) * 2.0 - 1.0) * 0.74;
    let hi = profile(kind, x) * smoothstep(0.92, 0.55, abs(x));
    let r = (0.085 + 0.10 * rnd(k + 1u)) * mix(0.75, 1.25, hi / 0.8);
    let c = vec3f(x, 0.05 + max(hi - r, 0.02) * sqrt(rnd(k + 2u)), (rnd(k + 3u) - 0.5) * 0.24);
    if (distance(p, c.xy) > r * 1.75) { continue; }
    h = ball(h, p, c, r, c, r, vec3f(x * 0.5, 0.10, -0.25), 0.8);
    for (var j = 0u; j < 11u; j++) {
      let m = k + 11u + j * 7u;
      let y = 1.0 - 1.35 * (f32(j) + 0.5) / 11.0;
      let a = f32(j) * 2.39996 + rnd(m) * 1.2;
      let s = sqrt(max(1.0 - y * y, 0.0));
      let r1 = r * (0.34 + 0.24 * rnd(m + 1u));
      let c1 = c + vec3f(cos(a) * s, y, sin(a) * s) * r * 0.86;
      if (distance(p, c1.xy) > r1 * 1.55) { continue; }
      h = ball(h, p, c1, r1, c, r, vec3f(x * 0.5, 0.10, -0.25), 0.8);
      for (var g = 0u; g < 9u; g++) {
        let q = m + 401u + g * 5u;
        let y2 = 1.0 - 1.5 * (f32(g) + 0.5) / 9.0;
        let a2 = f32(g) * 2.39996 + rnd(q) * 1.4;
        let s2 = sqrt(max(1.0 - y2 * y2, 0.0));
        let r2 = r1 * (0.26 + 0.20 * rnd(q + 1u));
        h = ball(h, p, c1 + vec3f(cos(a2) * s2, y2, sin(a2) * s2) * r1 * 0.90, r2, c1, r1, c, r);
      }
    }
  }
  // Clouds stand on a level: cut off below, a little unevenly.
  let foot = 0.055 + 0.018 * sin(p.x * 9.0 + f32(kind)) + 0.010 * sin(p.x * 23.0);
  let edge = min(h.edge, p.y - foot);
  textureStore(out, id.xy, i32(id.z), vec4f(h.n.xy * 0.5 + 0.5, clamp(h.top * 0.5 + 0.5, 0.0, 1.0), clamp(0.5 + edge / 0.016, 0.0, 1.0)));
}
