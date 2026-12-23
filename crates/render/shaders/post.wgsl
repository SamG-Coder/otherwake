// Temporal anti-aliasing, bloom, exposure and the final grade.

@group(1) @binding(0) var t0: texture_2d<f32>;
@group(1) @binding(1) var t1: texture_2d<f32>;
@group(1) @binding(2) var t2: texture_2d<f32>;
@group(1) @binding(3) var td: texture_depth_2d;

fn ycocg(c: vec3f) -> vec3f { return vec3f(0.25 * c.r + 0.5 * c.g + 0.25 * c.b, 0.5 * c.r - 0.5 * c.b, -0.25 * c.r + 0.5 * c.g - 0.25 * c.b); }
fn rgb_of(c: vec3f) -> vec3f { let t = c.x - c.z; return vec3f(t + c.y, c.x + c.z, t - c.y); }
// Compress highlights while filtering, so one bright texel cannot dominate.
fn squash(c: vec3f) -> vec3f { return c / (1.0 + max(max(c.r, c.g), c.b) * 0.12); }
fn expand(c: vec3f) -> vec3f { return c / max(1.0 - max(max(c.r, c.g), c.b) * 0.12, 0.02); }

fn history(uv: vec2f) -> vec3f {
  // Catmull-Rom in five bilinear taps: keeps history sharp.
  let size = frame.size.xy;
  let p = uv * size;
  let c = floor(p - 0.5) + 0.5;
  let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let p0 = (c - 1.0) / size;
  let p3 = (c + 2.0) / size;
  let p12 = (c + w2 / w12) / size;
  var s = vec4f(0.0);
  s += vec4f(textureSampleLevel(t1, samp_clamp, vec2f(p12.x, p0.y), 0.0).rgb, 1.0) * w12.x * w0.y;
  s += vec4f(textureSampleLevel(t1, samp_clamp, vec2f(p0.x, p12.y), 0.0).rgb, 1.0) * w0.x * w12.y;
  s += vec4f(textureSampleLevel(t1, samp_clamp, p12, 0.0).rgb, 1.0) * w12.x * w12.y;
  s += vec4f(textureSampleLevel(t1, samp_clamp, vec2f(p3.x, p12.y), 0.0).rgb, 1.0) * w3.x * w12.y;
  s += vec4f(textureSampleLevel(t1, samp_clamp, vec2f(p12.x, p3.y), 0.0).rgb, 1.0) * w12.x * w3.y;
  return max(s.rgb / s.a, vec3f(0.0));
}

// t0 = this frame, t1 = history, t2 = velocity
@fragment fn fs_taa(v: Full) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let hi = vec2i(frame.size.xy) - 1;
  var near = 0.0;
  var np = px;
  var m1 = vec3f(0.0);
  var m2 = vec3f(0.0);
  var cur = vec3f(0.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let q = clamp(px + vec2i(i, j), vec2i(0), hi);
      let c = ycocg(squash(textureLoad(t0, q, 0).rgb));
      m1 += c;
      m2 += c * c;
      if (i == 0 && j == 0) { cur = c; }
      let d = textureLoad(td, q, 0);
      // Follow the nearest surface, so silhouettes move with their owner.
      if (d > near) { near = d; np = q; }
    }
  }
  var vel = textureLoad(t2, np, 0).xy;
  if (near <= 0.0) {
    // Sky: only the camera's rotation matters.
    let p = frame.prev_view_proj * vec4f(frame.cam.xyz + ray_dir(v.uv) * 20000.0, 1.0);
    vel = v.uv - clip_uv(p);
  }
  let puv = v.uv - vel;
  if (any(puv < vec2f(0.0)) || any(puv > vec2f(1.0)) || frame.jitter.z < 1.5) {
    return vec4f(expand(rgb_of(cur)), 1.0);
  }
  let mu = m1 / 9.0;
  let sd = sqrt(max(m2 / 9.0 - mu * mu, vec3f(0.0)));
  let speed = length(vel * frame.size.xy);
  let g = mix(1.35, 0.85, sat(speed * 0.08));
  let old = ycocg(squash(history(puv)));
  // Clip towards the neighbourhood mean rather than clamping per channel.
  let e = old - mu;
  let u = abs(e / max(sd * g, vec3f(1e-4)));
  let k = max(max(u.x, u.y), u.z);
  let clipped = select(old, mu + e / k, k > 1.0);
  let blend = mix(0.065, 0.16, sat(speed * 0.05));
  return vec4f(expand(rgb_of(mix(clipped, cur, blend))), 1.0);
}

// ---- A lens with little depth, for scenes: t0 = the picture so far --------------

// How many pixels wide the light of a point is spread, and how far away the point is.
fn spread(q: vec2i) -> vec2f {
  let z = frame.cam_fwd.w / max(textureLoad(td, q, 0), 1e-7);
  let r = min(max(abs(z - frame.lens.x) - frame.lens.z, 0.0) / z, 1.3) * frame.lens.y * frame.size.y;
  return vec2f(r, z);
}
@fragment fn fs_lens(v: Full) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let hi = vec2i(frame.size.xy) - 1;
  let own = spread(px);
  var c = squash(textureLoad(t0, px, 0).rgb);
  if (own.x > 0.6) {
    // Behind the sharp part: light from all around, but whoever is sharp keeps his to himself.
    var w = 1.0;
    for (var i = 0; i < 40; i++) {
      let a = f32(i) * 2.3999632;
      let r = sqrt((f32(i) + 0.5) / 40.0) * own.x;
      let q = clamp(px + vec2i(round(vec2f(cos(a), sin(a)) * r)), vec2i(0), hi);
      let s = spread(q);
      let k = select(sat(s.x - r + 1.0), 1.0, s.y > own.y - 0.25);
      c += squash(textureLoad(t0, q, 0).rgb) * k;
      w += k;
    }
    c /= w;
  }
  // Before it: a soft edge over everything.
  let wide = 1.3 * frame.lens.y * frame.size.y;
  let before = frame.lens.x - frame.lens.z;
  var near = vec4f(0.0);
  for (var i = 0; i < 28; i++) {
    let a = f32(i) * 2.3999632 + 1.0;
    let r = sqrt((f32(i) + 0.5) / 28.0) * wide;
    let q = clamp(px + vec2i(round(vec2f(cos(a), sin(a)) * r)), vec2i(0), hi);
    let s = spread(q);
    if (s.y < before) { near += vec4f(squash(textureLoad(t0, q, 0).rgb), 1.0) * sat(s.x - r + 1.0); }
  }
  if (near.a > 0.0) { c = mix(c, near.rgb / near.a, sat(near.a / 28.0)); }
  return vec4f(expand(c), 1.0);
}

// ---- Bloom -------------------------------------------------------------------

@fragment fn fs_down(v: Full) -> @location(0) vec4f {
  let o = 1.0 / vec2f(textureDimensions(t0));
  var c = textureSampleLevel(t0, samp_clamp, v.uv, 0.0).rgb * 4.0;
  c += textureSampleLevel(t0, samp_clamp, v.uv + o * vec2f(-1.0, -1.0), 0.0).rgb;
  c += textureSampleLevel(t0, samp_clamp, v.uv + o * vec2f(1.0, -1.0), 0.0).rgb;
  c += textureSampleLevel(t0, samp_clamp, v.uv + o * vec2f(-1.0, 1.0), 0.0).rgb;
  c += textureSampleLevel(t0, samp_clamp, v.uv + o * vec2f(1.0, 1.0), 0.0).rgb;
  return vec4f(min(c / 8.0, vec3f(400.0)), 1.0);
}
@fragment fn fs_up(v: Full) -> @location(0) vec4f {
  let o = 1.0 / vec2f(textureDimensions(t0));
  var c = vec3f(0.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let w = f32((2 - abs(i)) * (2 - abs(j)));
      c += textureSampleLevel(t0, samp_clamp, v.uv + o * vec2f(f32(i), f32(j)), 0.0).rgb * w;
    }
  }
  return vec4f(c / 16.0, 1.0);
}

// ---- Final image: t0 = scene, t1 = bloom ---------------------------------------

fn tonemap(c: vec3f) -> vec3f {
  // Paint keeps its hue however bright the light: only the peak is bent, not the channels.
  let x = min(c.r, min(c.g, c.b));
  let v = c - select(0.025, x - 10.0 * x * x, x < 0.05);
  let peak = max(v.r, max(v.g, v.b));
  let start = 0.72;
  if (peak < start) { return max(v, vec3f(0.0)); }
  let d = 1.0 - start;
  let top = 1.0 - d * d / (peak + d - start);
  return sat3(mix(vec3f(top), v * (top / peak), 1.0 / (0.12 * (peak - top) + 1.0)));
}
fn srgb(c: vec3f) -> vec3f {
  return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

// The instant a heavy blow lands, as two drawings: white on black with strokes rushing at the
// spot, then ink on paper with the colour of the blow. `around` is how bright it is nearby.
// The other kind is one black frame that fills with cuts: white in the middle, its colour on both
// lips, and what was bright a moment ago as a ghost behind them.
fn cuts(y: f32, around: f32, uv: vec2f) -> vec3f {
  let go = frame.impact.z - 3.0;
  let wide = frame.size.x / frame.size.y;
  let p = (uv - vec2f(mix(0.5, frame.impact.x, 0.35), 0.5)) * vec2f(wide, 1.0);
  let hue = frame.impact_col.rgb;
  var c = vec3f(0.0025, 0.0025, 0.0070) + hue * 0.010 * smoothstep(0.75, 0.95, y / max(around, 1e-3)) * smoothstep(0.02, 0.10, y);
  for (var i = 0; i < 7; i++) {
    let h = hash22(vec2f(f32(i) * 3.7 + 1.0, 8.0));
    let k = hash22(vec2f(f32(i) * 5.3 + 2.0, 21.0));
    // One after the other, the first straight through the middle.
    let born = f32(i) * 0.075;
    if (go < born) { continue; }
    let a = select(-0.10, (h.x - 0.5) * 2.3, i > 0) + select(0.0, PI * 0.5, i == 4);
    let d = vec2f(cos(a), sin(a));
    let o = select(vec2f(0.0), (k - 0.5) * vec2f(0.9 * wide, 0.55), i > 0);
    let q = p - o;
    let along = dot(q, d);
    let off = abs(dot(q, vec2f(-d.y, d.x)));
    let len = select(mix(0.35, 0.95, h.y), 1.6, i == 0);
    let t = sat((go - born) / 0.10);
    let w = pow(sat(1.0 - abs(along) / len), 0.7) * select(mix(0.004, 0.010, k.x), 0.016, i == 0) * (1.0 - 0.75 * sat((go - born) * 1.6)) * step(along, mix(-len, len, t));
    let e = 1.0 / frame.size.y;
    c = mix(c, hue * 0.85, sat((w * 1.9 - off) / e));
    c = mix(c, vec3f(0.94), sat((w - off) / e));
  }
  return c;
}
fn blow(y: f32, around: f32, uv: vec2f) -> vec3f {
  if (frame.impact.z > 2.5) { return cuts(y, around, uv); }
  let d = (uv - frame.impact.xy) * vec2f(frame.size.x / frame.size.y, 1.0);
  let r = length(d);
  let turn = atan2(d.y, d.x) / 6.2831853 + 0.5;
  var stroke = 0.0;
  for (var i = 0; i < 2; i++) {
    let s = turn * select(38.0, 67.0, i == 1);
    let id = vec2f(floor(s), f32(i) * 5.0 + frame.impact.z);
    let w = (r - mix(0.20, 0.80, hash12(id + 3.1))) * mix(0.25, 0.85, hash12(id + 17.7));
    stroke = max(stroke, step(abs(fract(s) - 0.5), w));
  }
  let ink = 1.0 - smoothstep(0.62, 0.70, y / max(around, 1e-3));
  if (frame.impact.z < 1.5) { return vec3f(0.90 * max(ink, stroke)); }
  let half = 1.0 - smoothstep(0.88, 0.94, y / max(around, 1e-3));
  var c = mix(vec3f(0.92), frame.impact_col.rgb, max(half, stroke));
  return mix(c, vec3f(0.004, 0.003, 0.010), ink);
}

/// How bright a place looks, for the pen.
fn seen(uv: vec2f) -> f32 {
  return sqrt(lum(tonemap(textureSampleLevel(t0, samp_clamp, uv, 0.0).rgb * env.exposure.x * frame.fog_col.w)));
}
/// The world as a page of a manga: ink, two screens of dots, paper. What is coral keeps its colour.
fn page(c: vec3f, uv: vec2f) -> vec3f {
  // Ink has no colours, but blue and green are felt to be darker than they are.
  let cool = sat((max(c.g, c.b) - c.r) / max(max(c.g, c.b), 1e-3));
  let y = pow(max(lum(c), 0.0), 0.4545) * (1.0 - 0.22 * cool);
  let at = uv * vec2f(frame.size.x / frame.size.y, 1.0);
  // The pen goes where light and dark meet.
  let o = 1.1 / frame.size.xy;
  let gx = seen(uv + vec2f(o.x, 0.0)) - seen(uv - vec2f(o.x, 0.0));
  let gy = seen(uv + vec2f(0.0, o.y)) - seen(uv - vec2f(0.0, o.y));
  let pen = smoothstep(0.10, 0.24, length(vec2f(gx, gy)) / (0.35 + y));
  // Dots on a slanted grid, as large as the tone is dark, and never none at all.
  let g = vec2f(at.x + at.y, at.y - at.x) * 118.0;
  let d = length(fract(g) - 0.5);
  let soft = 118.0 * 1.5 / frame.size.y;
  let tone = sat((0.66 - y) / 0.38);
  let dots = (1.0 - smoothstep(-soft, soft, d - mix(0.12, 0.56, tone))) * smoothstep(0.02, 0.12, tone);
  // Shadows are filled in, and at their edge hatched.
  let lines = abs(fract((at.x * 0.55 + at.y) * 150.0) - 0.5) * 2.0;
  let fill = max(1.0 - smoothstep(0.235, 0.255, y), (1.0 - smoothstep(0.30, 0.32, y)) * (1.0 - smoothstep(0.45, 0.75, lines)));
  let ink = max(max(pen, dots * 0.92), fill);
  let paper = vec3f(0.895, 0.872, 0.815);
  let black = vec3f(0.0075, 0.0065, 0.011);
  // Neither skin nor lamplight: only a red that leans to orange.
  let r = max(c.r, 1e-4);
  let keep = (1.0 - smoothstep(0.36, 0.48, c.g / r)) * (1.0 - smoothstep(0.27, 0.39, c.b / r)) * smoothstep(0.010, 0.030, c.r);
  let coral = vec3f(0.80, 0.175, 0.085) * mix(0.40, 1.0, smoothstep(0.24, 0.28, y));
  return mix(mix(paper, black, ink), mix(coral, black, pen), keep);
}

@fragment fn fs_final(v: Full) -> @location(0) vec4f {
  let q = v.uv - 0.5;
  let r2 = dot(q, q);
  let focus = frame.mood.x;
  // Lens fringe, only while time is slowed or a blow has landed.
  let ca = q * r2 * (0.018 * focus + 0.02 * frame.mood.y);
  var c: vec3f;
  c.r = textureSampleLevel(t0, samp_clamp, v.uv - ca, 0.0).r;
  c.g = textureSampleLevel(t0, samp_clamp, v.uv, 0.0).g;
  c.b = textureSampleLevel(t0, samp_clamp, v.uv + ca, 0.0).b;
  // Light sharpening undoes the softness of temporal filtering.
  let o = 1.0 / vec2f(textureDimensions(t0));
  let nb = textureSampleLevel(t0, samp_clamp, v.uv + vec2f(o.x, 0.0), 0.0).rgb + textureSampleLevel(t0, samp_clamp, v.uv - vec2f(o.x, 0.0), 0.0).rgb
    + textureSampleLevel(t0, samp_clamp, v.uv + vec2f(0.0, o.y), 0.0).rgb + textureSampleLevel(t0, samp_clamp, v.uv - vec2f(0.0, o.y), 0.0).rgb;
  let lc = lum(c);
  let ln = lum(nb) * 0.25;
  c *= clamp(1.0 + 0.12 * (lc - ln) / max(lc + ln, 1e-4) * 2.0, 0.75, 1.3);

  // Six levels were summed on the way up.
  let bloom = textureSampleLevel(t1, samp_clamp, v.uv, 0.0).rgb / 6.0;
  c = mix(c, bloom, 0.05) + bloom * 0.02;
  let ev = env.exposure.x * frame.fog_col.w;
  c *= ev;
  c *= 1.0 - smoothstep(0.12, 0.70, r2) * (0.10 + 0.6 * focus);
  c = tonemap(c);
  // Diffusion filter: light spills softly over whatever stands before it.
  let halo = tonemap(bloom * ev);
  c = 1.0 - (1.0 - c) * (1.0 - 0.32 * halo * smoothstep(0.45, 0.90, lum(halo)));

  // Grade: a touch of warmth in the lights and blue in the shadows.
  let y = lum(c);
  c = mix(vec3f(y), c, frame.mood.w);
  // In the dark, eyes lose colour before they lose shape. Lamplight keeps its own.
  let lit = sat((c.r - c.b) / max(c.r, 1e-3) * 1.8 - 0.55);
  let dim = frame.sun_dir.w * (1.0 - frame.ambient.w) * (1.0 - smoothstep(0.08, 0.50, y)) * (1.0 - lit);
  c = mix(c, y * vec3f(0.52, 0.98, 1.70), dim * 0.30);
  c = mix(c, c * vec3f(0.94, 0.99, 1.07), sat(1.0 - y * 3.0) * 0.5);
  c = mix(c, c * vec3f(1.03, 1.00, 0.95), smoothstep(0.35, 0.95, y) * 0.6);
  c = mix(c, smoothstep(vec3f(0.0), vec3f(1.0), c), 0.08);
  // Extended thinking: the world pales, only what is coral keeps its colour.
  if (focus > 0.0) {
    let g = vec3f(y) * vec3f(0.90, 0.96, 1.10) * 0.92;
    let keep = smoothstep(0.07, 0.26, c.r - max(c.g, c.b)) * smoothstep(0.02, 0.10, c.g - c.b * 0.7);
    c = mix(c, g, focus * 0.86 * (1.0 - keep));
    c += vec3f(0.85, 0.40, 0.25) * smoothstep(0.12, 0.55, r2) * focus * 0.16;
  }
  // Hurt: red closes in.
  let hurt = max(frame.mood.y, frame.mood.z * (0.55 + 0.25 * sin(frame.cam.w * 5.0)));
  c = mix(c, vec3f(0.42, 0.015, 0.02) * (0.4 + y), smoothstep(0.08, 0.60, r2) * hurt * 0.85);
  if (frame.impact.w > 0.0) { c = mix(c, page(c, v.uv), frame.impact.w); }
  if (frame.impact.z > 0.5) { c = blow(lum(c), lum(halo), v.uv); }
  c = pow(sat3(c), vec3f(1.0 / max(frame.impact_col.w, 0.2)));
  c = srgb(c);
  // A whisper of noise against banding.
  c += (hash12(v.pos.xy + fract(frame.cam.w) * 311.0) - 0.5) * (1.5 / 255.0);
  return vec4f(c, 1.0);
}
