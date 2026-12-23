// Paints every surface texture in the game. Nothing is loaded from disk.
// They are backgrounds for drawn figures, so they are painted, not photographed: flat tones
// with clean borders, light on the upper edges, brush marks instead of grain.
// Colours are stored gamma-2 (square to decode). Layers for the terrain hold real
// albedo; layers for made things are greyscale detail that a vertex colour tints.

struct Params { layer: u32, size: u32, pad0: u32, pad1: u32 };
@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var out_albedo: texture_storage_2d_array<rgba8unorm, write>;
// Height, roughness, occlusion, bump strength; `relief.wgsl` turns it into normals.
@group(0) @binding(2) var out_relief: texture_storage_2d<rgba16float, write>;

const PI: f32 = 3.14159265;

fn h2v(p: vec2i, per: vec2i, seed: f32) -> vec2f {
  // Wrapping the lattice makes everything below tile.
  let q = vec2f(((p % per) + per) % per) + seed * 17.13;
  var a = fract(vec3f(q.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  a += dot(a, a.yzx + 33.33);
  return fract((a.xx + a.yz) * a.zy);
}
fn h2(p: vec2i, per: i32, seed: f32) -> vec2f { return h2v(p, vec2i(per), seed); }
fn vnoise(p: vec2f, per: i32, seed: f32) -> f32 { return vn(p, vec2i(per), seed); }
fn vn(p: vec2f, per: vec2i, seed: f32) -> f32 {
  // Gradient noise, 0..1.
  let i = vec2i(floor(p));
  let f = fract(p);
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let g00 = h2v(i, per, seed) * 2.0 - 1.0;
  let g10 = h2v(i + vec2i(1, 0), per, seed) * 2.0 - 1.0;
  let g01 = h2v(i + vec2i(0, 1), per, seed) * 2.0 - 1.0;
  let g11 = h2v(i + vec2i(1, 1), per, seed) * 2.0 - 1.0;
  let a = dot(g00, f);
  let b = dot(g10, f - vec2f(1.0, 0.0));
  let c = dot(g01, f - vec2f(0.0, 1.0));
  let d = dot(g11, f - vec2f(1.0, 1.0));
  return clamp(mix(mix(a, b, u.x), mix(c, d, u.x), u.y) * 0.85 + 0.5, 0.0, 1.0);
}
fn fbm(p: vec2f, per: i32, oct: i32, seed: f32) -> f32 { return fbmv(p, vec2i(per), oct, seed); }
fn fbmv(p: vec2f, per: vec2i, oct: i32, seed: f32) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var n = 0.0;
  var q = p;
  var pr = per;
  for (var i = 0; i < oct; i++) {
    s += vn(q, pr, seed + f32(i) * 3.7) * a;
    n += a;
    a *= 0.5;
    q *= 2.0;
    pr *= 2;
  }
  return s / n;
}
struct Cell { d1: f32, d2: f32, id: vec2f, off: vec2f };
fn worley(p: vec2f, per: i32, seed: f32, jitter: f32) -> Cell { return worleyv(p, vec2i(per), seed, jitter); }
fn worleyv(p: vec2f, per: vec2i, seed: f32, jitter: f32) -> Cell {
  let i = vec2i(floor(p));
  let f = fract(p);
  var c = Cell(9.0, 9.0, vec2f(0.0), vec2f(0.0));
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2i(x, y);
      let h = h2v(i + o, per, seed);
      let r = vec2f(o) + 0.5 + (h - 0.5) * jitter - f;
      let d = length(r);
      if (d < c.d1) { c.d2 = c.d1; c.d1 = d; c.id = h; c.off = r; }
      else if (d < c.d2) { c.d2 = d; }
    }
  }
  return c;
}
fn sm(a: f32, b: f32, x: f32) -> f32 { return smoothstep(a, b, x); }
// The two nearest points: whose they are, where they lie, and how far away the border
// between the two is.
struct Duo { e: f32, a: vec2f, b: vec2f, oa: vec2f, ob: vec2f };
fn duo(p: vec2f, per: vec2i, seed: f32) -> Duo {
  let i = vec2i(floor(p));
  let f = fract(p);
  var d1 = 9.0;
  var d2 = 9.0;
  var w = Duo(0.0, vec2f(0.0), vec2f(0.0), vec2f(0.0), vec2f(0.0));
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2i(x, y);
      let h = h2v(i + o, per, seed);
      let r = vec2f(o) + 0.5 + (h - 0.5) * 0.88 - f;
      let d = length(r);
      if (d < d1) { d2 = d1; w.b = w.a; w.ob = w.oa; d1 = d; w.a = h; w.oa = r; }
      else if (d < d2) { d2 = d; w.b = h; w.ob = r; }
    }
  }
  w.e = dot((w.oa + w.ob) * 0.5, normalize(w.ob - w.oa + vec2f(1e-5, 0.0)));
  return w;
}

struct Surf { h: f32, col: vec3f, rough: f32, ao: f32, bump: f32 };

fn blades(uv: vec2f, n: f32, seed: f32) -> f32 {
  // Overlapping short strokes: reads as matted grass from above.
  var h = 0.0;
  for (var k = 0; k < 4; k++) {
    let a = f32(k) * 0.8 + 0.3;
    let s = f32(k) * 5.3 + seed;
    let q = uv * n;
    let w = worley(vec2f(q.x, q.y) + vec2f(0.0, f32(k) * 0.5), i32(n), s, 1.0);
    let dir = vec2f(cos(w.id.x * 6.283 + a), sin(w.id.x * 6.283 + a));
    let along = dot(w.off, dir);
    let across = abs(dot(w.off, vec2f(-dir.y, dir.x)));
    let b = sm(0.10, 0.0, across) * sm(0.75, 0.1, abs(along)) * (0.55 + 0.45 * w.id.y);
    h = max(h, b);
  }
  return h;
}

// One coat of brush marks. Every cell holds a dab, longer along V than across, leaning a
// little this way or that; the result is the tone of whichever was put down last, 0..1.
fn dabs(uv: vec2f, per: vec2i, lean: f32, seed: f32) -> f32 {
  let p = uv * vec2f(per);
  let i = vec2i(floor(p));
  let f = fract(p);
  var top = -1.0;
  var tone = 0.5;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let o = vec2i(x, y);
      let h = h2v(i + o, per, seed);
      let g = h2v(i + o, per, seed + 5.3);
      let r = f - vec2f(o) - 0.5 - (h - 0.5) * 0.7;
      let a = (g.x - 0.5) * lean;
      let q = vec2f(r.x * cos(a) - r.y * sin(a), r.x * sin(a) + r.y * cos(a));
      if (g.y > top && dot(q * vec2f(1.55, 1.05), q * vec2f(1.55, 1.05)) < 0.62) { top = g.y; tone = h.x; }
    }
  }
  return tone;
}
// Three clean steps out of a smooth value.
fn steps3(x: f32) -> f32 { return 0.5 * (sm(0.30, 0.36, x) + sm(0.62, 0.68, x)); }

struct Leaflet { on: f32, lit: f32, t: f32 };
fn leaflet(uv: vec2f, n: i32, seed: f32, fat: f32) -> Leaflet {
  let w = worley(uv * f32(n), n, seed, 0.9);
  let a = w.id.x * 6.283;
  let q = vec2f(dot(w.off, vec2f(cos(a), sin(a))), dot(w.off, vec2f(-sin(a), cos(a))));
  let half = fat * (1.0 - q.x * q.x * 7.0);
  return Leaflet(step(abs(q.y), half) * step(abs(q.x), 0.38), step(q.y, 0.0), fract(w.id.y * 7.7));
}

fn surface(uv: vec2f, L: u32) -> Surf {
  var s = Surf(0.5, vec3f(0.5), 0.9, 1.0, 0.6);
  switch (L) {
    case 0u: { // grass from above: only the tone, the colour comes from the land
      let a = steps3(0.55 * dabs(uv, vec2i(13, 9), 1.6, 1.0) + 0.45 * dabs(uv.yx, vec2i(21, 15), 1.6, 2.0));
      let b = blades(uv, 22.0, 3.0);
      s.h = 0.30 + 0.35 * a + 0.35 * b;
      s.col = vec3f(0.40 + 0.13 * a + 0.13 * sm(0.25, 0.45, b));
      s.ao = 1.0; s.bump = 0.35;
    }
    case 1u: { // forest floor: soft earth and fallen leaves, each folded along its middle
      let g = steps3(0.6 * dabs(uv, vec2i(9, 7), 2.0, 11.0) + 0.4 * fbm(uv * 4.0, 4, 3, 12.0));
      s.col = mix(vec3f(0.115, 0.105, 0.042), vec3f(0.200, 0.190, 0.066), g);
      s.h = 0.25 + 0.15 * g;
      for (var k = 0; k < 3; k++) {
        let l = leaflet(uv + f32(k) * 0.371, 11 + k * 4, 20.0 + f32(k) * 7.0, 0.150);
        if (l.on > 0.5 && l.t > 0.34) {
          var c = mix(vec3f(0.420, 0.215, 0.050), vec3f(0.300, 0.115, 0.045), step(0.62, l.t));
          c = mix(c, vec3f(0.215, 0.270, 0.055), step(0.82, l.t));
          s.col = c * mix(0.78, 1.18, l.lit);
          s.h = 0.55 + 0.12 * f32(k);
        }
      }
      s.ao = 0.75 + 0.25 * sm(0.2, 0.55, s.h); s.bump = 0.6;
    }
    case 2u: { // trodden earth: here only its stones, the ground itself is painted by the land
      let g = steps3(0.55 * dabs(uv, vec2i(7, 5), 1.2, 31.0) + 0.45 * fbm(uv * 3.0, 3, 3, 32.0));
      s.col = mix(vec3f(0.420, 0.288, 0.168), vec3f(0.490, 0.348, 0.208), g);
      s.h = 0.40;
      for (var k = 0; k < 2; k++) {
        let n = 9 + k * 8;
        let w = worley(uv * f32(n), n, 33.0 + f32(k) * 4.0, 0.85);
        let r = 0.14 + 0.20 * w.id.y * w.id.y;
        let q = vec2f(w.off.x, w.off.y * mix(1.0, 1.5, w.id.x));
        if (w.id.x > 0.48 && length(q) < r) {
          let up = dot(q, vec2f(0.55, 0.83)) / r;
          let hue = mix(vec3f(0.300, 0.232, 0.180), vec3f(0.400, 0.345, 0.310), fract(w.id.y * 7.3));
          s.col = hue * mix(0.74, 1.34, sm(-0.25, -0.12, up));
          s.h = 0.80;
        } else if (w.id.x > 0.48 && length(q + vec2f(0.03, 0.05)) < r + 0.03 && s.h < 0.7) { s.col = vec3f(0.270, 0.180, 0.110); s.h = 0.66; }
      }
      s.ao = 1.0; s.bump = 0.35;
    }
    case 3u: { // cliffs: broad facets, each in one tone, with ink in the cracks. Kept as smooth
      // slopes (tone, light edge, crack), so that materials.wgsl can draw clean borders.
      let wob = fbm(uv * 3.0, 3, 3, 41.0) - 0.5;
      let w = duo(uv * vec2f(5.0, 4.0) + vec2f(wob * 1.6, wob * 0.8), vec2i(5, 4), 42.0);
      let v = duo(uv * vec2f(13.0, 7.0) + wob * 2.0, vec2i(13, 7), 43.0);
      let ua = dot(w.oa, normalize(w.a - 0.5 + vec2f(0.001, -0.35)));
      let ub = dot(w.ob, normalize(w.b - 0.5 + vec2f(0.001, -0.35)));
      let near = (w.a.x - 0.5) * 0.7 + ua * 0.55;
      let next = (w.b.x - 0.5) * 0.7 + ub * 0.55;
      let tone = 0.5 + mix(next, near, 0.5 + 0.5 * sm(0.0, 0.045, w.e)) + (mix(v.b.x, v.a.x, 0.5 + 0.5 * sm(0.0, 0.070, v.e)) - 0.5) * 0.32;
      // Cracks are strokes: thick in the middle, and they run out in a point.
      let c1 = 0.5 + (0.036 * sm(0.50, 0.74, vnoise(uv * 9.0, 9, 45.0)) - 0.005 - w.e) * 14.0;
      let c2 = 0.5 + (0.034 * sm(0.62, 0.80, vnoise(uv * 7.0, 7, 46.0)) - 0.006 - v.e) * 9.0;
      let crack = clamp(max(c1, c2), 0.0, 1.0);
      let lip = clamp(0.5 + min(0.014 - abs(w.e - 0.064), (ua - 0.10) * 0.25) * 14.0, 0.0, 1.0);
      s.col = mix(vec3f(0.245, 0.230, 0.275), vec3f(0.470, 0.440, 0.450), steps3(tone));
      s.h = clamp(tone, 0.0, 1.0); s.rough = lip; s.ao = 1.0 - crack; s.bump = 0.25;
    }
    case 4u: { // sand and pebbles by the water
      let g = steps3(0.6 * dabs(uv, vec2i(8, 6), 1.4, 51.0) + 0.4 * fbm(uv * 4.0, 4, 3, 52.0));
      s.col = mix(vec3f(0.560, 0.440, 0.285), vec3f(0.720, 0.590, 0.400), g);
      s.h = 0.30 + 0.08 * g;
      for (var k = 0; k < 2; k++) {
        let n = 9 + k * 7;
        let w = worley(uv * f32(n), n, 53.0 + f32(k) * 5.0, 0.8);
        let r = 0.20 + 0.18 * w.id.y;
        if (w.id.x > 0.66 && w.d1 < r) {
          let up = dot(w.off, vec2f(0.55, 0.83)) / r;
          let t = fract(w.id.y * 5.7);
          let c = mix(vec3f(0.440, 0.410, 0.420), vec3f(0.620, 0.530, 0.430), t);
          s.col = c * mix(0.80, 1.20, sm(-0.25, -0.12, up));
          s.h = 0.60 + 0.15 * f32(k);
        }
      }
      s.rough = 0.8; s.ao = 1.0; s.bump = 0.8;
    }
    case 5u: { // snow
      let g = steps3(0.6 * dabs(uv, vec2i(5, 4), 1.0, 61.0) + 0.4 * fbm(uv * 3.0, 3, 3, 62.0));
      s.h = 0.5 + 0.2 * g;
      s.col = mix(vec3f(0.660, 0.770, 0.930), vec3f(0.900, 0.940, 0.985), g);
      s.rough = 0.8; s.bump = 0.4;
    }
    case 6u: { // cobblestones, each in its own shade, lit from the upper left
      let wob = (vec2f(fbm(uv * 7.0, 7, 2, 71.0), fbm(uv * 7.0, 7, 2, 72.0)) - 0.5) * 0.30;
      let w = worley(uv * 8.0 + wob, 8, 73.0, 0.66);
      let e = w.d2 - w.d1;
      let up = dot(normalize(w.off + vec2f(1e-4)), vec2f(0.60, 0.80));
      let stone = sm(0.085, 0.115, e);
      var c = mix(vec3f(0.400, 0.375, 0.395), vec3f(0.590, 0.530, 0.450), sm(0.25, 0.75, w.id.x));
      c *= 0.84 + 0.34 * w.id.y;
      c *= 1.0 + 0.10 * (dabs(uv, vec2i(23, 19), 2.0, 75.0) - 0.5);
      c = mix(c, c * 1.32 + 0.03, sm(0.235, 0.205, e) * sm(0.10, 0.30, up));
      c = mix(c, c * vec3f(0.70, 0.70, 0.80), sm(0.215, 0.185, e) * sm(-0.20, -0.40, up));
      let mortar = mix(vec3f(0.215, 0.180, 0.150), vec3f(0.190, 0.235, 0.085), sm(0.55, 0.60, vnoise(uv * 5.0, 5, 76.0)));
      s.col = mix(mortar, c, stone);
      s.h = 0.25 + 0.5 * sm(0.08, 0.24, e) + 0.1 * w.id.x;
      s.rough = 0.85; s.ao = 0.70 + 0.30 * stone; s.bump = 0.9;
    }
    case 7u: { // planks, running along V: flat boards with a few long strokes of grain
      let x = uv.x * 5.0;
      let id = floor(x);
      let fx = fract(x);
      let r = h2(vec2i(i32(id), 3), 5, 81.0);
      let joint = abs(fract(uv.y + r.x + r.y) - 0.5) * 2.0;
      let gap = min(sm(0.02, 0.05, fx) * sm(0.98, 0.95, fx), sm(0.994, 0.986, joint));
      let bend = vn(vec2f(id * 1.7, uv.y * 3.0), vec2i(97, 3), 82.0) - 0.5;
      let g = abs(fract(fx * 2.5 + bend * 1.5 + r.y * 5.0) - 0.5) * 2.0;
      let broken = sm(0.44, 0.50, vn(vec2f(floor(x * 2.5) * 1.3, uv.y * 5.0), vec2i(97, 5), 83.0));
      let line = sm(0.86, 0.92, g) * broken;
      let nail = sm(0.060, 0.045, length(vec2f(min(abs(fx - 0.22), abs(fx - 0.78)), (1.0 - joint) * 2.5 - 0.10)));
      var k = 0.72 + (r.y - 0.5) * 0.30 + (steps3(dabs(uv, vec2i(10, 3), 0.15, 84.0)) - 0.5) * 0.10;
      k = k * (1.0 - 0.26 * line) + 0.14 * sm(0.13, 0.11, fx) * sm(0.05, 0.07, fx);
      s.col = vec3f(k * mix(0.36, 1.0, gap) * (1.0 - 0.45 * nail));
      s.h = gap * (0.70 - 0.12 * line + 0.12 * r.y);
      s.rough = 0.85; s.ao = 0.70 + 0.30 * gap; s.bump = 0.7;
    }
    case 8u: { // squared beam: long strokes and the marks of the adze
      let bend = vn(vec2f(uv.x * 3.0, uv.y * 2.0), vec2i(3, 2), 91.0) - 0.5;
      let g = abs(fract(uv.x * 9.0 + bend * 2.2) - 0.5) * 2.0;
      let broken = sm(0.46, 0.52, vn(vec2f(floor(uv.x * 9.0) * 1.3, uv.y * 4.0), vec2i(97, 4), 92.0));
      let line = sm(0.84, 0.92, g) * broken;
      let adze = steps3(dabs(uv, vec2i(4, 5), 0.35, 93.0));
      s.col = vec3f((0.70 + 0.14 * adze) * (1.0 - 0.30 * line));
      s.h = 0.5 + 0.12 * adze - 0.16 * line;
      s.rough = 0.88; s.bump = 0.7;
    }
    case 9u: { // limewash, put on with a wide brush
      let a = steps3(0.6 * dabs(uv, vec2i(4, 3), 1.8, 101.0) + 0.4 * dabs(uv.yx, vec2i(7, 5), 1.8, 102.0));
      let worn = sm(0.66, 0.69, fbm(uv * 3.0, 3, 3, 103.0));
      s.col = vec3f(0.90 + 0.09 * a) * mix(vec3f(1.0), vec3f(0.90, 0.86, 0.80), worn);
      s.h = 0.5 + 0.10 * a - 0.10 * worn;
      s.rough = 0.95; s.bump = 0.3;
    }
    case 10u: { // dressed stone, coursed: one tone a block, light on the upper edge
      let y = uv.y * 6.0;
      let row = floor(y);
      let x = uv.x * 3.0 + fract(row * 0.5) + (h2(vec2i(i32(row), 1), 6, 111.0).x - 0.5) * 0.25;
      let id = h2(vec2i(i32(floor(x)), i32(row) * 7), 420, 112.0);
      let wob = (fbm(uv * 9.0, 9, 2, 113.0) - 0.5) * 0.10;
      let fx = fract(x);
      let fy = fract(y);
      let e = min(min(fx, 1.0 - fx) * 2.0, min(fy, 1.0 - fy)) + wob;
      let block = sm(0.050, 0.075, e);
      var k = 0.62 + (id.y - 0.5) * 0.26 + (steps3(dabs(uv, vec2i(9, 13), 1.2, 114.0)) - 0.5) * 0.09;
      k = mix(k, k * 1.24 + 0.02, sm(0.185, 0.155, fy + wob) * block);
      k = mix(k, k * 0.76, sm(0.835, 0.865, fy + wob) * block);
      // Every now and then one is cracked.
      let c = abs(fx - 0.5 - (fy - 0.5) * (id.x - 0.5) * 1.4 - (vnoise(uv * 24.0, 24, 115.0) - 0.5) * 0.22);
      k *= 1.0 - 0.42 * sm(0.020, 0.010, c) * step(0.80, id.x) * step(fy, 0.45 + 0.4 * id.y);
      let hue = mix(vec3f(0.95, 0.98, 1.08), vec3f(1.06, 1.00, 0.90), id.x);
      s.col = mix(vec3f(0.330, 0.300, 0.300), vec3f(k) * hue, block);
      s.h = 0.25 + block * (0.45 + 0.12 * id.x);
      s.rough = 0.9; s.ao = 0.75 + 0.25 * block; s.bump = 0.9;
    }
    case 11u: { // roof tiles, lapped down V, with round ends
      let y = uv.y * 6.0;
      let row = floor(y);
      let x = uv.x * 6.0 + 0.5 * (row % 2.0);
      let fx = fract(x) - 0.5;
      let fy = fract(y);
      let id = h2(vec2i(i32(floor(x)), i32(row)), 6, 121.0);
      let round = 1.0 - sqrt(max(0.0, 1.0 - fx * fx * 3.6));
      let lip = 1.0 - round * 0.42 - fy;                 // how far above the lower edge
      let gap = sm(0.030, 0.055, 0.5 - abs(fx)) * sm(0.00, 0.05, lip);
      var k = 0.66 + (id.y - 0.5) * 0.30;
      k = mix(k, k * 0.70, sm(0.30, 0.22, fy));           // in the shade of the row above
      k = mix(k, k * 1.26 + 0.02, sm(0.17, 0.13, lip) * sm(0.05, 0.08, lip));
      s.col = vec3f(k) * mix(vec3f(1.05, 0.98, 0.95), vec3f(0.96, 1.00, 1.06), id.x) * mix(0.42, 1.0, gap);
      s.h = gap * (0.30 + 0.45 * fy + 0.10 * id.x);
      s.rough = 0.9; s.ao = 0.70 + 0.30 * gap; s.bump = 1.0;
    }
    case 12u: { // bark: long upright plates between dark furrows
      let warp = fbmv(uv * vec2f(3.0, 2.0), vec2i(3, 2), 2, 131.0) - 0.5;
      let w = worleyv(vec2f(uv.x * 7.0 + warp * 2.4, uv.y * 2.0 + warp), vec2i(7, 2), 132.0, 1.0);
      let e = w.d2 - w.d1;
      let side = sm(-0.02, 0.06, w.off.x);
      var k = 0.52 + 0.26 * steps3(w.id.x) + 0.10 * (dabs(uv, vec2i(14, 6), 0.25, 133.0) - 0.5);
      k = mix(k, k * 1.28, sm(0.24, 0.20, e) * side);
      k = mix(k * 0.42, k, sm(0.07, 0.11, e));
      let moss = sm(0.60, 0.63, fbm(uv * 3.0, 3, 3, 134.0));
      s.col = mix(vec3f(k), vec3f(0.52, 0.72, 0.26) * (0.6 + 0.6 * k), moss * 0.55);
      s.h = 0.25 + 0.5 * sm(0.05, 0.25, e);
      s.rough = 0.95; s.ao = 0.72 + 0.28 * sm(0.03, 0.15, e); s.bump = 1.0;
    }
    case 13u: { // worked metal: flat, with the odd beaten facet
      let a = steps3(dabs(uv, vec2i(6, 6), 2.0, 141.0));
      s.h = 0.5 + 0.06 * a;
      s.col = vec3f(0.80 + 0.12 * a);
      s.rough = 0.62; s.bump = 0.25;
    }
    case 14u: { // cloth
      let a = steps3(dabs(uv * 0.5, vec2i(12, 5), 0.3, 151.0));
      s.col = vec3f(0.80 + 0.06 * a);
      s.rough = 0.95; s.bump = 0.05;
    }
    default: { // leather
      let a = steps3(dabs(uv, vec2i(9, 9), 2.0, 161.0));
      s.col = vec3f(0.66 + 0.10 * a);
      s.rough = 0.80; s.bump = 0.1;
    }
  }
  return s;
}

// One pipeline per layer: a constant here lets the driver drop the other cases, which
// would otherwise take seconds to compile.
override LAYER: u32 = 0u;

@compute @workgroup_size(8, 8) fn cs_surface(@builtin(global_invocation_id) id: vec3u) {
  let s = surface((vec2f(id.xy) + 0.5) / f32(P.size), LAYER);
  textureStore(out_albedo, id.xy, P.layer, vec4f(sqrt(clamp(s.col, vec3f(0.0), vec3f(1.0))), clamp(s.h, 0.0, 1.0)));
  textureStore(out_relief, id.xy, vec4f(s.h, s.rough, s.ao, s.bump));
}
