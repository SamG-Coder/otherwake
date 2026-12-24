// Everything that glows, smokes or marks the ground, drawn the way it is drawn by hand:
// flat tones with hard edges. Comes after temporal anti-aliasing, with premultiplied alpha.

@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var g_mat: texture_2d<f32>;

fn scene_z(px: vec2f) -> f32 { return view_z(max(textureLoad(g_depth, vec2i(px), 0), 1e-6)); }
// The eye opens at night and narrows in the sun. Soft lights lean against that, so
// that they neither glare in the dark nor fade by day.
fn gain() -> f32 { return pow(clamp(env.exposure.x / 0.55, 0.45, 8.0), -0.68); }
fn fx_fog(c: vec4f, p: vec3f) -> vec4f {
  let v = p - frame.cam.xyz;
  let d = length(v);
  return c * (1.0 - fog_amount(frame.cam.xyz, v / max(d, 1e-3), d));
}

// One colour, three pots of paint. They look the same by day and by night.
struct Tones { core: vec3f, pale: vec3f, mid: vec3f, dark: vec3f, power: f32 };
fn tones(c: vec3f) -> Tones {
  let peak = max(max(c.r, max(c.g, c.b)), 1e-3);
  let p = c / peak;
  let e = on_screen();
  return Tones(
    mix(p, vec3f(1.0), 0.85) * 1.9 * e,
    mix(p, vec3f(1.0), 0.34) * 0.95 * e,
    pow(p, vec3f(1.6)) * 0.72 * e,
    (pow(p, vec3f(2.4)) * 0.13 + vec3f(0.006, 0.006, 0.026)) * e,
    sat(peak * 2.5));
}
// A step as wide as a pixel.
fn cut(x: f32, w: f32) -> f32 { return sat(x / max(w, 1e-5) + 0.5); }
// What is not light itself stands in the light of the day.
fn daylight() -> vec3f {
  let sun = frame.light_col.rgb * select(0.52, 0.10, frame.ambient.w > 0.5);
  return (irradiance(vec3f(0.0, 1.0, 0.0)) + sun) / PI;
}

// ---- Particles ---------------------------------------------------------------

struct Particle {
  pos: vec4f,    // xyz, size
  vel: vec4f,    // xyz, stretch
  col: vec4f,    // rgb, opacity (0 = additive)
  misc: vec4f,   // kind, rotation, age 0..1, seed
};
@group(2) @binding(0) var<storage, read> parts: array<Particle>;

struct POut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) @interpolate(flat) col: vec4f,
  @location(2) @interpolate(flat) misc: vec4f,
  @location(3) w: vec3f,
  @location(4) @interpolate(flat) size: f32,
};
@vertex fn vs_part(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> POut {
  let p = parts[ii];
  let c = vec2f(f32(vi & 1u), f32(vi >> 1u)) * 2.0 - 1.0;
  let kind = i32(p.misc.x + 0.5);
  var right = frame.cam_right.xyz;
  var up = frame.cam_up.xyz;
  var s = vec2f(p.pos.w);
  let sp = length(p.vel.xyz);
  if (p.vel.w > 0.0 && sp > 1e-3) {
    // Streaks lie along their motion, facing the camera.
    let v = normalize(frame.cam.xyz - p.pos.xyz);
    up = p.vel.xyz / sp;
    right = normalize(cross(up, v) + vec3f(1e-5, 0.0, 0.0));
    s.y = p.pos.w + sp * p.vel.w;
  } else if (kind == 9) {
    // A bank lies on the ground. Every other one is the other way round.
    s = p.pos.w * vec2f(select(-1.25, 1.25, fract(p.misc.w * 7.3) < 0.5), 0.80);
  } else if (kind != 10) {
    // Clouds turn inside, so that their shade stays below.
    let a = p.misc.y;
    let r = right * cos(a) + up * sin(a);
    up = up * cos(a) - right * sin(a);
    right = r;
    // Leaves and shards tumble.
    if (kind == 3 || kind == 7 || kind == 15) { s.x *= 0.25 + 0.75 * abs(cos(a * 1.7 + p.misc.w * 6.0)); }
  }
  let w = p.pos.xyz + right * c.x * s.x + up * c.y * s.y;
  return POut(frame.view_proj_clean * vec4f(w, 1.0), c, p.col, p.misc, w, p.pos.w);
}

// A cloud as it is drawn: a ball with five smaller ones grown into its rim.
// Gives the way it faces and how far it bulges (below zero: missed).
fn cloudlet(uv: vec2f, seed: f32, turn: f32) -> vec4f {
  var best = -9.0;
  var n = vec3f(0.0, 0.0, 1.0);
  for (var k = 0; k < 6; k++) {
    var c = vec3f(0.0, 0.0, 0.74);
    if (k > 0) {
      let h = hash22(vec2f(f32(k) * 7.0 + 3.0, seed * 57.0));
      let a = turn + (f32(k) + h.x * 0.6) / 5.0 * TAU;
      c = vec3f(cos(a) * 0.46, sin(a) * 0.46, 0.42 + 0.12 * h.y);
    }
    let d = uv - c.xy;
    let z2 = c.z * c.z - dot(d, d);
    if (z2 > best) { best = z2; n = vec3f(d, sqrt(max(z2, 0.0))) / c.z; }
  }
  return vec4f(n, best);
}

// Dust as it is drawn: a low bank, flat below, higher in the middle.
fn bank(uv: vec2f, seed: f32) -> vec4f {
  var best = -9.0;
  var n = vec3f(0.0, 0.0, 1.0);
  for (var k = 0; k < 6; k++) {
    let h = hash22(vec2f(f32(k) * 5.0 + 1.0, seed * 61.0));
    let x = (f32(k) - 2.5) / 2.5 * 0.60;
    let high = 1.0 - sq(x / 0.60) * 0.62;
    let c = vec3f(x + (h.x - 0.5) * 0.18, -0.52 + 0.52 * high * (0.45 + 0.65 * h.y), 0.24 + 0.22 * high * (0.65 + 0.45 * h.x));
    let d = uv - c.xy;
    let z2 = c.z * c.z - dot(d, d);
    if (z2 > best) { best = z2; n = vec3f(d, sqrt(max(z2, 0.0))) / c.z; }
  }
  return vec4f(n, best);
}

@fragment fn fs_part(v: POut) -> @location(0) vec4f {
  let kind = i32(v.misc.x + 0.5);
  let r = length(v.uv);
  let age = v.misc.z;
  let seed = v.misc.w;
  // How much of the picture a pixel covers.
  let ux = length(vec2f(dpdx(v.uv.x), dpdy(v.uv.x)));
  let uy = length(vec2f(dpdx(v.uv.y), dpdy(v.uv.y)));
  let t = tones(v.col.rgb);
  let zs = view_z(v.pos.z);
  let zd = scene_z(v.pos.xy);
  var a = 0.0;
  var cover = 0.94;
  var col = t.mid;
  var bulge = 0.0;
  var soft = sat((zd - zs) / max(v.size * 0.6, 0.04));
  switch (kind) {
    case 0: { // glow: the only soft one
      a = pow(sat(1.0 - r), 2.0) + 0.6 * pow(sat(1.0 - r * 2.2), 2.0);
      col = v.col.rgb * gain();
      cover = v.col.a;
    }
    case 1: { // spark: a needle, white inside
      let w = 1.0 - abs(v.uv.y);
      let d = abs(v.uv.x);
      a = cut(w - d, ux + uy);
      col = mix(t.mid, t.core, cut(w * 0.55 - d, ux + uy));
      // Thinner than a pixel it fades instead of flickering.
      a *= sat(1.6 / max(ux, 0.4));
    }
    case 2: { // smoke and haze, lit by the sky
      let n = textureSample(noise_tex, samp, v.uv * 0.16 + vec2f(seed, age * 0.12 + seed * 0.7));
      a = smoothstep(1.0, 0.15, r + (n.r - 0.5) * 1.1) * smoothstep(0.12, 0.55, n.g + 0.28);
      col = v.col.rgb * daylight();
      cover = v.col.a;
    }
    case 3: { // leaf or petal
      let q = vec2f(v.uv.x * (1.6 + v.uv.y * 0.5), v.uv.y);
      a = cut(0.95 - length(q), ux + uy);
      col = v.col.rgb * daylight() * select(0.72, 1.12, v.uv.x > 0.0);
      a *= v.col.a;
    }
    case 4: { // four-point glint
      let q = abs(v.uv);
      let g = 1.0 - pow(q.x + 1e-4, 0.42) - pow(q.y + 1e-4, 0.42);
      let w = clamp(fwidth(g), ux, 0.3);
      let star = cut(g, w);
      let halo = 0.30 * sq(sat(1.0 - r * 1.25)) * (1.0 - star);
      a = (star + halo) * smoothstep(1.0, 0.7, age);
      col = mix(t.mid, t.core, cut(g - 0.11, w));
      cover = star;
    }
    case 5: { // ring: thins out as it opens
      let w = 0.24 * (1.0 - age) + 0.02;
      a = cut(0.97 - r, ux) * cut(r - 0.97 + w, ux);
      col = mix(t.mid, t.core, cut(r - 0.97 + w * 0.55, ux));
    }
    case 6: { // rune: strokes on a small grid, different for every seed
      let g = v.uv * 2.6;
      let id = floor(seed * 97.0);
      var m = 9.0;
      for (var k = 0.0; k < 4.0; k += 1.0) {
        let p0 = floor(hash22(vec2f(id, k)) * 3.0) - 1.0;
        let p1 = floor(hash22(vec2f(id + 31.0, k)) * 3.0) - 1.0;
        let ab = p1 - p0;
        let s = sat(dot(g - p0, ab) / max(dot(ab, ab), 1e-3));
        m = min(m, length(g - p0 - ab * s));
      }
      a = cut(0.21 - m, ux * 2.6);
      col = mix(t.mid, t.core, cut(0.10 - m, ux * 2.6));
      a *= smoothstep(1.0, 0.75, age);
    }
    case 7: { // shard: a kite with a light and a dark side
      let y0 = mix(-0.35, 0.35, fract(seed * 5.3));
      let hw = mix(0.42, 0.80, fract(seed * 11.7)) * select((1.0 - v.uv.y) / (1.0 - y0), (1.0 + v.uv.y) / (1.0 + y0), v.uv.y < y0);
      let d = hw - abs(v.uv.x);
      a = cut(d, ux + uy);
      let side = cut(v.uv.x + (v.uv.y - y0) * 0.18, ux);
      if (v.col.a > 0.5) {
        col = v.col.rgb * daylight() * mix(0.62, 1.15, side);
      } else {
        col = mix(t.mid, t.pale, side);
        col = mix(col, t.core, cut(0.13 - d, ux + uy));
      }
    }
    case 8: { // star: where a blow lands, all at once, then it opens from the middle
      let num = 9.0 + floor(seed * 2.99);
      let s = atan2(v.uv.y, v.uv.x) / TAU * num + seed * num;
      let i = floor(s) - num * floor(floor(s) / num);
      let f = abs(fract(s) - 0.5) * 2.0;
      let len = mix(0.50, 1.0, hash12(vec2f(i * 3.1, seed * 91.0)));
      let edge = 0.20 + (len - 0.20) * pow(1.0 - f, 2.4);
      let q = edge - r;
      let w = max(fwidth(q), ux);
      let hole = smoothstep(0.30, 1.0, age) * 1.02;
      a = cut(q, w) * cut(r - hole * edge, ux * step(0.001, hole) + 1e-5);
      if (hole <= 0.0) { a = cut(q, w); }
      col = mix(t.mid, t.core, cut(edge * 0.66 - r, w));
    }
    case 9: { // dust, steam and spray: a thin bank in the light of day, eaten away as it drifts
      let b = bank(v.uv, seed);
      let q = vec3f(v.uv * 2.7, seed * 40.0 + age * 0.9);
      let n = vnoise3(q) * 0.62 + vnoise3(q * 2.3 + 7.0) * 0.38;
      let gone = smoothstep(0.12, 1.0, age) * 1.22;
      let body = sat(b.w * 5.0) * 0.55 + n * 0.72 - 0.06 - gone;
      a = cut(min(b.w * 0.7, body * 0.35), ux * 2.0);
      // Wherever the sun is, the light falls a little from the side.
      let sun = select(frame.light_dir.xyz, vec3f(0.0, 1.0, 0.0), frame.ambient.w > 0.5);
      let d = dot(b.xyz, normalize(vec3f(dot(sun, frame.cam_right.xyz) * 0.8 - 0.25, max(dot(sun, frame.cam_up.xyz), 0.1) + 0.55, 0.34)));
      let c = v.col.rgb * daylight();
      col = mix(c * vec3f(0.74, 0.74, 0.86), c * 1.10, cut(d - 0.18 + (n - 0.5) * 0.35, ux * 3.0));
      cover = 1.0;
      a *= v.col.a * (1.0 - 0.45 * age);
    }
    case 10: { // fire: burns down from white over its colour to smoke
      let b = cloudlet(v.uv, seed, v.misc.y);
      // The smoke that is left opens up and is gone.
      let q = vec3f(v.uv * 2.4, seed * 30.0 + age * 0.7);
      let n = vnoise3(q) * 0.62 + vnoise3(q * 2.3 + 5.0) * 0.38;
      let gone = smoothstep(0.34, 0.96, age) * 1.24;
      let body = sat(b.w * 3.0) * 0.50 + n * 0.74 - gone;
      a = cut(min(b.w * 0.7, body * 0.35 + step(gone, 0.0)), ux * 1.5) * (1.0 - 0.40 * smoothstep(0.36, 0.60, age));
      let e = on_screen();
      let p = v.col.rgb / max(max(v.col.r, max(v.col.g, v.col.b)), 1e-3);
      let warm = smoothstep(0.70, 0.90, p.r - p.b);
      let hue = pow(p, vec3f(1.6));
      let c0 = mix(p, vec3f(1.0), 0.86) * 1.7;
      let c1 = mix(mix(p, vec3f(1.0), 0.38) * 0.95, vec3f(1.05, 0.62, 0.075), warm);
      let c2 = mix(hue * 0.80, vec3f(1.0, 0.235, 0.012), warm);
      let c3 = mix(hue * 0.24 + vec3f(0.0, 0.0, 0.02), vec3f(0.42, 0.030, 0.005), warm);
      let c4 = mix(hue * 0.055 + vec3f(0.008, 0.007, 0.020), vec3f(0.050, 0.010, 0.008), warm);
      let s1 = mix(hue * 0.10 + vec3f(0.030, 0.028, 0.050), vec3f(0.150, 0.104, 0.100), warm);
      let s2 = mix(hue * 0.04 + vec3f(0.014, 0.013, 0.028), vec3f(0.050, 0.034, 0.042), warm);
      let d = dot(b.xyz, vec3f(-0.42, 0.74, 0.50));
      var hi = c0; var md = c1; var lo = c2;
      if (age > 0.14) { hi = c1; md = c2; lo = c3; }
      if (age > 0.36) { hi = c2; md = c3; lo = c4; }
      if (age > 0.54) { hi = s1; md = s2; lo = s2 * 0.5; }
      col = mix(mix(lo, md, cut(d + 0.25, ux * 1.5)), hi, cut(d - 0.22, ux * 1.5)) * e;
      cover = 1.0;
      bulge = sqrt(max(b.w, 0.0));
    }
    case 11: { // drop of something wet
      a = cut(0.94 - r, ux + uy);
      let c = v.col.rgb * max(daylight(), vec3f(0.30 * on_screen()));
      col = mix(c * 0.42, c, cut(v.uv.y * 0.9 - v.uv.x * 0.4 + 0.25, ux + uy));
      col = mix(col, vec3f(1.05) * on_screen(), cut(0.22 - length(v.uv - vec2f(-0.30, 0.34)), ux + uy));
      cover = 1.0;
    }
    case 12: { // mote: a small light with a small halo
      let disc = cut(0.36 - r, ux);
      a = disc + 0.34 * sq(sat(1.0 - r)) * (1.0 - disc);
      col = mix(t.mid * 1.2, t.core, cut(0.26 - r, ux) * 0.9);
      cover = disc;
    }
    case 14: { // power pouring off a body: dark outside, with barbs that climb
      let y = v.uv.y * 0.5 + 0.5;
      let now = floor(frame.cam.w * 12.0) / 12.0;
      let x = v.uv.x - (sin(y * 3.6 + seed * 40.0 - now * 7.0) * 0.24 + sin(y * 8.0 + seed * 23.0 - now * 12.0) * 0.07) * y;
      let barb = fract(y * 2.6 - now * 1.5 + seed * 5.0 + select(0.0, 0.45, x > 0.0));
      let w = 0.60 * sqrt(sat(y * 3.0)) * pow(sat(1.0 - y), 0.72) * (0.72 + 0.62 * barb * barb);
      let d = abs(x);
      a = cut(w - d, ux + uy);
      col = mix(t.dark, t.mid, cut(w * 0.74 - y * 0.10 - d, ux + uy));
      col = mix(col, t.pale, cut(w * 0.36 - y * 0.16 - d, ux + uy));
    }
    case 15: { // chip: a little square of light, brighter inside, with a thin glow round it
      let q = max(abs(v.uv.x), abs(v.uv.y));
      let disc = cut(0.62 - q, ux + uy);
      a = disc + 0.30 * sq(sat((1.0 - q) / 0.38)) * (1.0 - disc);
      col = mix(t.mid * 1.25, t.pale, cut(0.40 - q, ux + uy));
      // One in five is only an outline.
      if (fract(seed * 13.7) < 0.2) { a *= 1.0 - 0.85 * cut(0.38 - q, ux + uy); }
      cover = disc;
    }
    case 16: { // Aldovic: a flame of gold with a heart of teal, and a spark that got away
      let now = frame.cam.w;
      let y = v.uv.y + 0.34;
      let lick = sq(sat(y / 1.3));
      let x = v.uv.x - (sin(y * 3.0 - now * 5.0) * 0.16 + sin(y * 6.0 - now * 8.0) * 0.05) * lick;
      // Round below, drawn out to a tip above, and a second, shorter tip on the left.
      let tall = 1.22 + 0.06 * sin(now * 6.3);
      let up = sat(y / tall);
      let body = select((1.0 - up) * (1.0 + 0.9 * up * (1.0 - up)), sqrt(sat(1.0 - sq(y / 0.58))), y < 0.0) * 0.64 - 0.06;
      let x2 = x + 0.30 + 0.30 * y;
      let up2 = sat(y / (0.66 + 0.05 * sin(now * 7.9 + 1.0)));
      let q = max(body - abs(x - 0.05 * up), (1.0 - up2) * 0.32 - 0.06 - step(y, 0.0) - abs(x2));
      let e = ux + uy;
      let far = 0.10 - length(v.uv - vec2f(0.60, 0.50 + 0.07 * sin(now * 2.3)));
      a = cut(max(q, far) + 0.055, e);
      let s = on_screen();
      col = mix(vec3f(0.10, 0.025, 0.004), vec3f(1.55, 0.80, 0.09), cut(max(q, far), e)) * s;
      let h = y + 0.10;
      let k = sat(h / 0.60);
      let heart = select((1.0 - k) * (1.0 + 0.6 * k * (1.0 - k)), sqrt(sat(1.0 - sq(h / 0.30))), h < 0.0) * 0.30 - abs(x);
      col = mix(col, vec3f(0.01, 0.62, 0.52) * s, cut(heart, e));
      cover = 1.0;
    }
    default: { // tongue of flame
      let y = v.uv.y * 0.5 + 0.5;
      let sway = sin(y * 3.0 + seed * 40.0 - frame.cam.w * 9.0) * 0.20 * y;
      let w = 0.72 * sqrt(sat(y * 3.4)) * pow(sat(1.0 - y), 0.85);
      let d = abs(v.uv.x - sway);
      a = cut(w - d, ux + uy);
      col = mix(t.mid, t.pale, cut(w * 0.64 - y * 0.16 - d, ux + uy));
      col = mix(col, t.core, cut(w * 0.36 - y * 0.22 - d, ux + uy));
    }
  }
  // Clouds are as thick as they look. Nothing is ever a wall in front of the lens.
  if (kind == 9) { soft = sat((zd - zs + 0.12 * v.size) / (0.55 * v.size)); }
  if (kind == 10) { soft = cut(zd - zs + (bulge * 0.8 + 0.2) * v.size, 0.05); }
  if (kind == 8 || kind == 16) { soft = 1.0; }
  if (kind == 14) { soft = cut(zd - zs, 0.05); }
  var near = smoothstep(0.35, 1.3, zs);
  // A cloud that would fill the picture thins out, so that one still sees the fight behind it.
  if (kind >= 8 && kind <= 10) { near *= 1.0 - 0.88 * smoothstep(0.20, 0.42, v.size / max(zs, 0.05)); }
  if (kind == 0 || kind == 2 || kind == 9) { a = sat(a); } else { a = sat(a) * t.power; }
  a *= soft * near;
  if (a < 0.002) { discard; }
  return fx_fog(vec4f(col * a, a * cover), v.w);
}

// ---- Ribbons: cuts, tails, lightning -------------------------------------------

struct RIn {
  @location(0) pos: vec3f,
  @location(1) uv: vec2f,       // along 0 (new) .. 1 (old), across 0..1
  @location(2) col: vec4f,
  @location(3) misc: vec4f,     // kind, seed
};
struct ROut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) col: vec4f,
  @location(2) @interpolate(flat) misc: vec4f,
  @location(3) w: vec3f,
};
@vertex fn vs_ribbon(v: RIn) -> ROut {
  return ROut(frame.view_proj_clean * vec4f(v.pos, 1.0), v.uv, v.col, v.misc, v.pos);
}
@fragment fn fs_ribbon(v: ROut) -> @location(0) vec4f {
  let kind = i32(v.misc.x + 0.5);
  let x = v.uv.x;
  let y = v.uv.y;
  let uy = length(vec2f(dpdx(y), dpdy(y)));
  let d = abs(y - 0.5) * 2.0;
  let t = tones(v.col.rgb);
  var a = 0.0;
  var col = t.mid;
  switch (kind) {
    case 0: { // the path of a blade: a crescent, white along the edge, torn along the back
      // Thin where the swing began, and thin again as it is forgotten.
      let inner = mix(0.26, 1.0, max(smoothstep(0.0, 0.88, x), 1.0 - v.col.a));
      let q = (y - inner) / max(1.0 - inner, 1e-3);
      let n = textureSample(noise_tex, samp, vec2f(x * 0.30 + v.misc.y, y * 1.7)).r;
      let q2 = q + (n - 0.54) * 0.9 * (1.0 - q);
      let left = n * 0.6 + y * 0.4 - smoothstep(0.45, 1.0, x) * 0.95;
      let w = clamp(fwidth(q2), uy, 0.25);
      a = cut(q2, w) * cut(left, 0.03) * cut(1.0 - y, uy);
      col = mix(t.dark, t.mid, cut(q2 - 0.24, w));
      col = mix(col, t.pale, cut(q2 - 0.52, w));
      col = mix(col, t.core, cut(q2 - 0.80, w));
    }
    case 1: { // beam of force
      let n = textureSample(noise_tex, samp, vec2f(x * 2.0 - frame.cam.w * 1.8, y * 0.3 + v.misc.y)).r;
      let q = d + (n - 0.5) * 0.5;
      a = cut(1.0 - d, uy * 2.0) * cut(0.92 - q, uy * 2.0);
      col = mix(t.mid, t.core, cut(0.50 - q, uy * 2.0));
    }
    case 2: { // tail of something that flies: licks like a flame
      let n = textureSample(noise_tex, samp, vec2f(x * 0.55 - frame.cam.w * 1.3, y * 0.42 + v.misc.y)).r;
      let q = 1.0 - d - x * 0.72 + (n - 0.56) * 1.25 * (0.25 + x);
      let w = clamp(fwidth(q), 0.004, 0.25);
      a = cut(q, w) * cut(1.0 - d, uy * 2.0);
      col = mix(t.mid, t.pale, cut(q - 0.26, w));
      col = mix(col, t.core, cut(q - 0.55, w));
    }
    case 3: { // lightning: three hard bands
      a = cut(0.98 - d, uy * 2.0) * sat(1.1 / max(uy, 0.5));
      col = mix(t.dark * 2.4, t.mid * 1.15, cut(0.72 - d, uy * 2.0));
      col = mix(col, t.core, cut(0.38 - d, uy * 2.0));
    }
    case 5: { // smoke: one long ribbon in two tones, torn where it thins out
      let now = frame.cam.w;
      let n = textureSample(noise_tex, samp, vec2f(x * 0.62 - now * 0.040, y * 0.16 + v.misc.y)).r;
      let m = textureSample(noise_tex, samp, vec2f(x * 1.7 - now * 0.085, y * 0.42 + v.misc.y * 1.7)).g;
      let q = 1.0 - d - 0.10 - x * 0.62 + ((n * 0.62 + m * 0.38) - 0.5) * (0.5 + 1.9 * x);
      let w = clamp(fwidth(q), uy * 2.0, 0.25);
      a = cut(q, w) * cut(0.98 - d, uy * 2.0) * smoothstep(1.0, 0.62, x) * smoothstep(0.0, 0.03, x) * v.col.a;
      // The side towards the light.
      let sun = vec2f(dot(frame.light_dir.xyz, frame.cam_right.xyz), -dot(frame.light_dir.xyz, frame.cam_up.xyz));
      let side = select(1.0 - y, y, dot(vec2f(dpdx(y), dpdy(y)), sun) > 0.0);
      let c = v.col.rgb * daylight();
      col = mix(c * vec3f(0.62, 0.66, 0.84), c, cut(side - 0.46 + (n - 0.5) * 1.5, w + 0.01));
    }
    case 6: { // the path of a blade that cuts the light: black, and it burns along the edge
      let inner = mix(0.12, 1.0, max(smoothstep(0.0, 0.94, x), 1.0 - v.col.a));
      let q = (y - inner) / max(1.0 - inner, 1e-3);
      let n = textureSample(noise_tex, samp, vec2f(x * 0.34 + v.misc.y, y * 1.5)).r;
      // Torn along the back into long strands, sharp in front.
      let q2 = q + (n - 0.52) * 1.15 * (1.0 - q);
      let left = n * 0.55 + y * 0.45 - smoothstep(0.55, 1.0, x) * 0.95;
      let w = clamp(fwidth(q2), uy, 0.25);
      a = cut(q2, w) * cut(left, 0.03) * cut(1.0 - y, uy);
      let ink = vec3f(0.006, 0.004, 0.012) * on_screen();
      // The light it cut shows at the back in shreds and in front as one line.
      col = mix(t.mid * 1.3, ink, cut(q2 - 0.10, w));
      col = mix(col, t.mid * 1.3, cut(q2 - 0.86, w));
      col = mix(col, t.core, cut(q2 - 0.94, w));
    }
    case 7: { // a straight black cut: there from end to end at once, light on both its lips
      let e = pow(sat(1.0 - abs(x * 2.0 - 1.0)), 0.55);
      let n = textureSample(noise_tex, samp, vec2f(x * 1.6 + v.misc.y, 0.37)).r;
      let w = e * (0.80 + 0.36 * (n - 0.5));
      a = cut(w - d, uy * 2.0);
      let ink = vec3f(0.006, 0.004, 0.012) * on_screen();
      col = mix(t.mid * 1.3, t.core, cut(w * 0.86 - d, uy * 2.0));
      col = mix(col, ink, cut(w * 0.62 - d, uy * 2.0));
    }
    default: { // the flash of a cut: a needle through the wound
      let w = pow(sat(1.0 - abs(x * 2.0 - 1.0)), 0.7);
      a = cut(w - d, uy * 2.0);
      col = mix(t.mid, t.core, cut(w * 0.62 - d, uy * 2.0));
    }
  }
  let zs = view_z(v.pos.z);
  a = sat(a) * sat((scene_z(v.pos.xy) - zs) / 0.04 + select(0.0, 9.0, kind == 4 || kind == 7)) * smoothstep(0.2, 0.7, zs) * select(t.power, 1.0, kind == 5);
  if (a < 0.002) { discard; }
  return fx_fog(vec4f(col * a, a * select(v.col.a, select(0.94, 1.0, kind == 5 || kind == 6 || kind == 7), kind == 0 || kind == 5)), v.w);
}

// ---- Ground marks: projected onto whatever is there --------------------------

struct Mark {
  pos: vec4f,    // centre, radius
  par: vec4f,    // kind, progress 0..1, yaw, arc or half width
  col: vec4f,    // rgb, strength
};
@group(2) @binding(1) var<storage, read> marks: array<Mark>;
struct MOut {
  @builtin(position) pos: vec4f,
  @location(0) @interpolate(flat) id: u32,
};
@vertex fn vs_mark(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> MOut {
  // Unit cube as a 14-vertex strip.
  let b = 1u << vi;
  let c = vec3f(f32((0x287au & b) != 0u), f32((0x02afu & b) != 0u), f32((0x31e3u & b) != 0u)) * 2.0 - 1.0;
  let m = marks[ii];
  let h = max(m.pos.w * 0.4, 2.5);
  let w = m.pos.xyz + c * vec3f(m.pos.w * 1.05, h, m.pos.w * 1.05);
  return MOut(frame.view_proj_clean * vec4f(w, 1.0), ii);
}
// A line `w` wide with an edge `e` wide.
fn line(x: f32, w: f32, e: f32) -> f32 { return cut(w * 0.5 - abs(x), e); }
fn poly_dist(p: vec2f, sides: f32, rot: f32) -> f32 {
  let a = atan2(p.y, p.x) + rot;
  let s = TAU / sides;
  return cos(floor(0.5 + a / s) * s - a) * length(p);
}
fn wrap(a: f32) -> f32 { return a - TAU * floor((a + PI) / TAU); }
// One crack in the ground: how far away, in units of half its width.
fn crack(r: f32, ang: f32, dir: f32, r0: f32, len: f32, width: f32, id: f32) -> f32 {
  let s = (r - r0) * 6.5;
  let cell = floor(s);
  var o0 = hash12(vec2f(cell, id)) - 0.5;
  if (cell <= 0.0) { o0 = 0.0; }
  let o1 = hash12(vec2f(cell + 1.0, id)) - 0.5;
  let off = mix(o0, o1, fract(s)) * 0.17;
  let da = wrap(ang - dir);
  if (r < r0 || r > len || abs(da) > 1.2) { return 9.0; }
  let w = width * pow(sat(1.0 - (r - r0) / max(len - r0, 1e-3)), 0.8);
  return abs(da * max(r, 0.02) - off) / max(w, 1e-4);
}
@fragment fn fs_mark(v: MOut) -> @location(0) vec4f {
  let m = marks[v.id];
  let uv = v.pos.xy * frame.size.zw;
  let d = textureLoad(g_depth, vec2i(v.pos.xy), 0);
  // The ground is marked, not whoever stands on it.
  let gm = textureLoad(g_mat, vec2i(v.pos.xy), 0);
  if (d <= 0.0 || gm.a > 0.01) { discard; }
  var w = world_pos(uv + frame.jitter.xy * vec2f(0.5, -0.5), d);
  // Drawn over the grass, not cut up by it.
  if (gm.a > 0.002) { w += normalize(w - frame.cam.xyz) * gm.g * gm.g * 5.0; }
  let q = w - m.pos.xyz;
  let R = m.pos.w;
  if (abs(q.y) > max(R * 0.4, 2.5)) { discard; }
  let cy = cos(m.par.z);
  let sy = sin(m.par.z);
  // x to the right, y forward, in radii.
  let p = vec2f(q.x * cy - q.z * sy, -q.x * sy - q.z * cy) / R;
  let r = length(p);
  let ang = atan2(p.x, p.y);
  let k = m.par.y;
  let time = frame.cam.w;
  // A pixel on the ground, in radii; seen from the side it is longer than wide.
  let px = view_z(d) * frame.cam_up.w * 2.0 * frame.size.w / R * 1.8;
  let lw = max(0.030, px * 2.0);
  let t = tones(m.col.rgb);
  var a = 0.0;
  var col = t.mid;
  switch (i32(m.par.x + 0.5)) {
    case 0: { // danger circle: fills from the middle, lands when full
      if (r > 1.0) { discard; }
      a = mix(0.24, 0.52, cut(k - r, px));
      let front = line(r - k, lw * 0.8, px);
      let rim = cut(r - 1.0 + lw * 1.7, px);
      a = max(a, max(front, rim) * 0.95);
      col = mix(t.mid, t.core, max(front, line(r - 1.0 + lw * 0.8, lw * 0.6, px)));
    }
    case 1: { // danger cone
      let half = m.par.w;
      if (r > 1.0 || abs(ang) > half) { discard; }
      let side = min((half - abs(ang)) * r, 1.0 - r);
      a = mix(0.24, 0.52, cut(k - r, px));
      let front = line(r - k, lw * 0.8, px);
      let rim = cut(lw * 1.7 - side, px);
      a = max(a, max(front, rim) * 0.95);
      col = mix(t.mid, t.core, max(front, line(side - lw * 0.8, lw * 0.6, px)));
    }
    case 2: { // danger lane, straight ahead
      let hw = m.par.w;
      if (p.y < 0.0 || p.y > 1.0 || abs(p.x) > hw) { discard; }
      a = mix(0.24, 0.52, cut(k - p.y, px));
      let front = line(p.y - k, lw * 0.8, px);
      let rim = cut(lw * 1.2 - (hw - abs(p.x)), px);
      a = max(a, max(front, rim) * 0.95);
      col = mix(t.mid, t.core, max(front, line(hw - abs(p.x) - lw * 0.6, lw * 0.5, px)));
    }
    case 3: { // spell circle: two rings of signs that turn against each other
      if (r > 1.0) { discard; }
      let grow = smoothstep(0.0, 0.22, k) * smoothstep(1.0, 0.82, k);
      let R0 = r / max(mix(0.55, 1.0, smoothstep(0.0, 0.22, k)), 0.1);
      let e = px;
      let rot = time * 0.5;
      let pr = vec2f(p.x * cos(rot) - p.y * sin(rot), p.x * sin(rot) + p.y * cos(rot));
      let thin = max(0.016, px * 1.2);
      a = max(line(R0 - 0.965, thin * 2.2, e), line(R0 - 0.80, thin, e));
      a = max(a, max(line(R0 - 0.44, thin, e), line(R0 - 0.40, thin * 0.7, e)));
      a = max(a, max(line(poly_dist(pr, 3.0, 0.0) - 0.40, thin, e), line(poly_dist(pr, 3.0, PI) - 0.40, thin, e)) * step(R0, 0.80));
      // Signs between the outer rings.
      let seg = (ang + PI + rot * 0.6) / TAU * 26.0;
      let id = floor(seg) - 26.0 * floor(floor(seg) / 26.0);
      let f = vec2f(fract(seg) - 0.5, (R0 - 0.882) / 0.055);
      let hh = hash22(vec2f(id, 5.0));
      let ex = e * 26.0 / TAU;
      let stem = line(f.x - (hh.x - 0.5) * 0.4, 0.14, ex);
      let bar = line(f.y - (hh.y - 0.5) * 1.2, 0.36, e / 0.055) * cut(0.32 - abs(f.x), ex);
      a = max(a, max(stem, bar) * cut(0.80 - abs(f.y), e / 0.055));
      // Beads on the inner ring.
      let bead = vec2f(cos(-rot * 1.4), sin(-rot * 1.4)) * 0.80;
      a = max(a, max(cut(0.050 - length(p - bead), e), cut(0.050 - length(p + bead), e)));
      col = mix(t.mid, t.pale, 0.55);
      a = max(a * 0.95, 0.13 * cut(0.965 - R0, e)) * grow;
    }
    case 4: { // shockwave rolling outwards: its front is where it says, so one can jump it
      if (r > 1.0) { discard; }
      let wd = max(0.11 * (1.0 - k), px);
      let n = textureSampleLevel(noise_tex, samp, vec2f(ang / TAU * 3.0, r * 0.15 + 0.2), 0.0).r;
      let keep = cut(n - smoothstep(0.45, 1.0, k) * 0.8, 0.03);
      let one = cut(k - r, px) * cut(r - k + wd, px);
      let two = line(r - k * 0.80, wd * 0.34, px);
      a = max(one, two) * keep * 0.95 * smoothstep(0.99, 0.88, k);
      col = mix(t.mid, t.core, cut(r - k + wd * 0.58, px));
    }
    case 5: { // target ring: four brackets
      let f = abs(fract((ang + time * 0.8) / TAU * 4.0) - 0.5) * 2.0;
      let out = line(r - 0.88, lw * 2.4, px) * cut(f - 0.36, px * 1.3);
      a = max(out, line(r - 0.70, max(0.018, px * 1.2), px) * 0.6);
      col = mix(t.pale, t.core, line(r - 0.88, lw * 1.0, px) * cut(f - 0.40, px * 1.3));
      a *= 0.95;
    }
    case 6: { // cracks: white-hot at first, then black
      if (r > 1.0) { discard; }
      let grow = sat(k / 0.05);
      let cool = smoothstep(0.05, 0.50, k);
      let s0 = hash12(floor(m.pos.xz * 10.0));
      var dist = 9.0;
      for (var i = 0.0; i < 9.0; i += 1.0) {
        let h = hash22(vec2f(i, s0 * 91.0));
        let dir = (i + 0.5 + (h.x - 0.5) * 0.7) / 9.0 * TAU - PI;
        let len = mix(0.55, 1.0, h.y) * grow;
        dist = min(dist, crack(r, ang, dir, 0.0, len, 0.040, i * 17.0 + s0 * 50.0));
        dist = min(dist, crack(r, ang, dir + select(-0.32, 0.32, h.x > 0.5), 0.30 * len, len * 0.78, 0.022, i * 17.0 + 8.0 + s0 * 50.0));
      }
      let e = 0.22 + px * 14.0;
      let pit = cut(0.10 * grow - r, px);
      let core = max(cut(0.55 - dist, e), pit);
      let rim = max(cut(1.0 - dist, e), cut(0.13 * grow - r, px));
      let black = vec3f(0.018, 0.014, 0.018) * on_screen();
      col = mix(mix(t.mid, black * 1.8, cool), mix(t.core, black, smoothstep(0.0, 0.7, cool)), core);
      a = rim * 0.90 * smoothstep(1.0, 0.80, k);
    }
    case 8: { // ink that wells up: black, with a rim that burns and arms that reach out and come back
      let grow = smoothstep(0.0, 0.10, k) * smoothstep(1.0, 0.62, k);
      let now = floor(time * 12.0) / 12.0;
      let c = vec2f(cos(ang), sin(ang));
      let n = vnoise3(vec3f(c * 2.2 + m.pos.xz, now * 1.1)) * 0.65 + vnoise3(vec3f(c * 6.0 + m.pos.zx, now * 1.9)) * 0.35;
      let edge = grow * (0.50 + 0.62 * smoothstep(0.30, 0.80, n));
      let q = edge - r;
      a = cut(q, px);
      let ink = vec3f(0.006, 0.004, 0.012) * on_screen();
      let ring = fract(r * 3.4 + now * 1.6 + n);
      col = mix(ink, t.mid * 0.5, cut(0.10 - abs(ring - 0.5), px * 3.4) * step(r, edge * 0.86));
      col = mix(col, t.mid * 1.2, cut(max(0.045, px * 1.6) - q, px));
      col = mix(col, t.core, cut(max(0.016, px * 0.8) - q, px));
    }
    default: { // Aldovic's path: a row of darts on the ground
      let f = vec2f(abs(p.x), p.y);
      let head = 0.62 - f.y - f.x * 0.95;
      let tail = f.y + 0.30 - f.x * 0.95;
      let e = px * 1.4;
      a = cut(head, e) * cut(0.52 - f.x, e) * cut(0.62 - head, e);
      col = mix(t.mid, t.core, cut(head - 0.10, e) * cut(0.50 - head, e) * cut(0.42 - f.x, e));
      a *= 0.30 + 0.70 * smoothstep(0.40, 0.05, abs(fract(k) - 0.5));
      a *= step(-2.0, tail);
    }
  }
  a = sat(a) * sat(m.col.w) * t.power;
  if (a < 0.002) { discard; }
  return fx_fog(vec4f(col * a, a), w);
}

// ---- Volumes and surfaces: shields, gates, crystals ------------------------------

struct Shape {
  ps: vec4f,     // position, scale
  rot: vec4f,
  par: vec4f,    // kind, progress, seed, opacity
  col: vec4f,
  size: vec4f,   // non-uniform scale
};
@group(2) @binding(2) var<storage, read> shapes: array<Shape>;
struct SVIn {
  @builtin(instance_index) inst: u32,
  @location(0) pos: vec3f,
  @location(1) uv: vec2f,
  @location(2) normal: vec4f,
};
struct SOut {
  @builtin(position) pos: vec4f,
  @location(0) w: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) @interpolate(flat) id: u32,
  @location(4) l: vec3f,
};
fn qrot(q: vec4f, v: vec3f) -> vec3f { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
@vertex fn vs_shape(v: SVIn) -> SOut {
  let s = shapes[v.inst];
  let w = s.ps.xyz + qrot(s.rot, v.pos * s.size.xyz * s.ps.w);
  return SOut(frame.view_proj_clean * vec4f(w, 1.0), w, qrot(s.rot, v.normal.xyz / max(s.size.xyz, vec3f(1e-3))), v.uv, v.inst, v.pos);
}
// Arms of paint that wind into the middle, wander, and swell and thin out on their way.
fn swirl(p: vec2f, t: f32, seed: f32) -> f32 {
  let r = length(p);
  let a = atan2(p.y, p.x);
  let c = p / max(r, 1e-3);
  let w = log(r + 0.07) * 2.0;
  let n1 = vnoise3(vec3f(c * 1.5, r * 2.4 - t * 0.30 + seed));
  let n2 = vnoise3(vec3f(c * 2.6 + 7.0, r * 4.2 - t * 0.50 + seed));
  let one = sin(a * 3.0 + w * 3.0 - t * 0.8 + n1 * 5.0);
  let two = sin(a * 7.0 + w * 6.0 - t * 1.3 + n2 * 5.0);
  return 0.5 + 0.33 * one * mix(0.6, 1.1, n2) + 0.17 * two;
}
// How far from the middle of a cell in a honeycomb, 0..0.5 at its wall.
fn honeycomb(p: vec2f) -> f32 {
  let s = vec2f(1.0, 1.7320508);
  let a = p - s * floor(p / s) - s * 0.5;
  let b0 = p + s * 0.5;
  let b = b0 - s * floor(b0 / s) - s * 0.5;
  let c = abs(select(b, a, dot(a, a) < dot(b, b)));
  return max(dot(c, s * 0.5), c.x);
}
@fragment fn fs_shape(v: SOut) -> @location(0) vec4f {
  let s = shapes[v.id];
  let n = normalize(v.n);
  let vd = normalize(frame.cam.xyz - v.w);
  let f = 1.0 - abs(dot(n, vd));
  let fw = clamp(fwidth(f), 1e-4, 0.2);
  let time = frame.cam.w;
  let zs = view_z(v.pos.z);
  let zd = scene_z(v.pos.xy);
  let t = tones(s.col.rgb);
  var col = t.mid;
  var a = 0.0;
  switch (i32(s.par.x + 0.5)) {
    case 0: { // ward: honeycomb of light, bright where it touches things
      let g = v.uv * vec2f(14.0, 14.0);
      let cell = honeycomb(g);
      let cw = clamp(fwidth(cell), 1e-4, 0.1);
      let wall = cut(cell - 0.465, cw) * smoothstep(0.02, 0.10, abs(abs(v.l.y) - 1.0));
      let lamp = hash12(floor(g) + floor(time * 3.0));
      let hit = cut(0.10 - (zd - zs), 0.03);
      let rim = cut(f - 0.72, fw);
      let edge = cut(f - 0.90, fw);
      a = 0.07 + 0.10 * step(0.88, lamp) + 0.20 * smoothstep(0.35, 0.72, f);
      a = max(a, wall * (0.28 + 0.35 * f));
      a = max(a, max(rim * 0.55, max(edge, hit) * 0.95));
      col = mix(mix(t.mid, t.pale, wall * 0.6), t.core, max(edge, hit));
    }
    case 1: { // the Gate: a whirlpool standing on edge, in flat bands
      let p = v.uv;
      let r = length(p);
      if (r > 1.0) { discard; }
      let w1 = swirl(p, time * 3.0, s.par.z);
      let e = clamp(fwidth(w1), 0.004, 0.08);
      // It grows lighter towards the middle, where the other side is.
      let q = w1 + smoothstep(0.42, 0.0, r) * 0.62;
      let ew = clamp(fwidth(r), 1e-4, 0.05);
      col = mix(t.dark * 0.7, t.dark * 2.2, cut(q - 0.30, e));
      col = mix(col, t.mid * 0.9, cut(q - 0.50, e));
      col = mix(col, t.pale, cut(q - 0.72, e));
      col = mix(col, t.core, cut(q - 0.86, e));
      let rim = r + (w1 - 0.5) * 0.10;
      col = mix(col, t.mid, cut(rim - 0.89, ew + 0.004));
      col = mix(col, t.core, cut(rim - 0.945, ew + 0.004));
      a = 0.96 * cut(0.985 - r, ew);
    }
    case 2: { // crystal: every face one flat tone, light along the edges
      let l = normalize(vec3f(-0.5, 0.8, -0.35));
      // Whichever way the face points, what we see of it is its front.
      let m = select(-n, n, dot(n, vd) > 0.0);
      let d = dot(m, normalize(l + vd * 0.35));
      col = mix(t.mid * 0.75, mix(t.mid, t.pale, 0.72), step(0.02, d));
      col = mix(col, mix(t.pale, t.core, 0.40), step(0.50, d));
      let b = min(min(v.uv.x, v.uv.y), 1.0 - v.uv.x - v.uv.y);
      let bw = clamp(fwidth(b), 1e-4, 0.2);
      col = mix(col, t.core, cut(max(0.030, bw) - b, bw));
      a = 0.95 * cut(zd - zs, 0.02);
    }
    case 3: { // light column: rays that climb; it never fills the picture
      let r1 = textureSampleLevel(noise_tex, samp, vec2f(v.uv.x * 3.0 + s.par.z, v.uv.y * 0.10 - time * 0.07), 0.0).r;
      let r2 = textureSampleLevel(noise_tex, samp, vec2f(v.uv.x * 7.0 - s.par.z, v.uv.y * 0.22 - time * 0.19), 0.0).g;
      let up = 1.0 - v.uv.y;
      let body = sat(1.0 - f * 1.02);
      let q = r1 * 0.6 + r2 * 0.4 - v.uv.y * 0.34 + body * 0.10;
      let e = clamp(fwidth(q), 0.004, 0.1);
      a = max(cut(q - 0.38, e) * 0.34, cut(q - 0.50, e) * 0.80) * cut(body - 0.03, 0.05) + 0.16 * sq(body) * up;
      a = max(a, cut(0.08 - (zd - zs), 0.03) * 0.9);
      // The light stands behind whoever is inside.
      a *= select(1.0, 0.20, dot(n, vd) > 0.0);
      col = mix(mix(t.mid, t.pale, 0.5), t.core, cut(q - 0.60, e));
      a *= smoothstep(0.6, 4.0, zs);
    }
    case 6: { // what rushes past behind a face: strokes that run together in the middle
      let q = v.uv;
      let r = length(q);
      let turn = atan2(q.y, q.x) / TAU + 0.5;
      let two = s.par.z > 0.5;
      let ember = vec3f(0.92, 0.17, 0.05);
      // Whoever it is stands between two lights, one colour each.
      let c = select(s.col.rgb, mix(s.col.rgb, ember, smoothstep(-0.03, 0.03, q.x)), two);
      let p = tones(c);
      let now = floor(time * 24.0);
      var m = 0.0;
      for (var i = 0; i < 3; i++) {
        let f = turn * select(select(34.0, 71.0, i == 1), 150.0, i == 2);
        let id = vec2f(floor(f), f32(i) * 7.0 + now);
        let long = mix(0.02, 0.42, hash12(id + 3.1));
        let w = (r - long) * mix(0.6, 2.2, hash12(id + 17.7));
        m = max(m, step(abs(fract(f) - 0.5) * 2.0, w) * mix(0.35, 1.0, hash12(id + 29.3)));
      }
      col = mix(p.dark * 0.55, p.mid * 0.85, step(0.40, m));
      col = mix(col, p.pale * 0.8, step(0.86, m));
      a = 1.0;
    }
    case 5: { // a rock in the air, in the light of day
      let d = dot(n, normalize(frame.light_dir.xyz + vec3f(0.0, 0.3, 0.0)));
      let c = s.col.rgb * daylight();
      col = c * mix(vec3f(0.50, 0.50, 0.70), vec3f(1.15), step(0.12, d));
      let b = min(min(v.uv.x, v.uv.y), 1.0 - v.uv.x - v.uv.y);
      let bw = clamp(fwidth(b), 1e-4, 0.2);
      col = mix(col, c * 1.55, cut(max(0.026, bw) - b, bw) * 0.7);
      a = 1.0;
    }
    default: { // hard light: white inside, its colour round the edge
      col = mix(t.core, t.pale, cut(f - 0.46, fw));
      col = mix(col, t.mid, cut(f - 0.68, fw));
      a = 0.96;
    }
  }
  a = sat(a) * s.par.w * t.power;
  if (i32(s.par.x + 0.5) >= 5) { a = 1.0; }
  if (a < 0.002) { discard; }
  return fx_fog(vec4f(col * a, a), v.w);
}
