// Faces, drawn as line art: every eye, brow and mouth is a handful of curves, so they
// stay sharp from any distance and can blink, look about, talk and frown.
//
// `p` is the point on the head as seen from the front, in metres on a head of size one.

struct Actor {
  root: vec4f,     // joint offset, previous joint offset, dissolve (or see-through, if negative), flash
  tint: vec4f,     // rgb multiplier, spectral amount
  glow: vec4f,     // rim colour, strength
  // What the face is doing.
  live: vec4f,     // lids, mouth, gaze right, gaze up
  mood: vec4f,     // brows, smile, blush, light in the eyes
  more: vec4f,     // shrunken irises, teeth, sweat, gloom
  // What it looks like.
  iris: vec4f,     // colour above, pupil: 0 round, 1 slit, 2 none
  iris_low: vec4f, // colour below, thickness of the lashes in eye heights
  line: vec4f,     // colour of lashes and brows, thickness of the brows
  eye: vec4f,      // centre, half width, half height
  cut: vec4f,      // tilt, roundness, size of the iris, glow
  brow: vec4f,     // height above the eye, slope, arch, half length
  mouth: vec4f,    // height, half width, curve, strength of the lips
  extra: vec4f,    // blush, grace: 0 a man's lines, 1 a lady's, age, tip of the nose
  lips: vec4f,     // colour, length of the lash flick
  seat: vec4f,     // middle of the head in the body, size of the head
  // What pours off it.
  aura: vec4f,     // colour, reach
};

struct Drawn {
  col: vec3f,
  emis: f32,
  eye: f32,      // 1 on the eyeball, which is not shaded like skin
  shade: f32,    // 1 where a shadow is drawn, whatever the light does
};

/// How much of a pixel lies inside, from a signed distance and the size of a pixel.
fn inside(d: f32, px: f32) -> f32 { return sat(0.5 - d / px); }
/// A bow between two ends at the heights `a` and `b`, `h` high in the middle.
fn bow(x: f32, a: f32, b: f32, h: f32, at: f32, p: f32, q: f32) -> f32 {
  let left = x < at;
  let t = sat(select((x - at) / (1.0 - at), (at - x) / (1.0 + at), left));
  return mix(select(b, a, left), h, pow(max(1.0 - pow(t, p), 0.0), q));
}
fn segment(p: vec2f, a: vec2f, b: vec2f) -> f32 {
  let d = b - a;
  return length(p - a - d * sat(dot(p - a, d) / dot(d, d)));
}
/// A stroke that swells to `w` on either side in the middle and runs out at both ends.
fn needle(p: vec2f, a: vec2f, b: vec2f, w: f32) -> f32 {
  let d = b - a;
  let t = sat(dot(p - a, d) / dot(d, d));
  return length(p - a - d * t) - w * sqrt(max(4.0 * t * (1.0 - t), 0.0));
}
/// A stroke that begins `w` thick on either side and ends in a point.
fn thorn(p: vec2f, a: vec2f, b: vec2f, w: f32) -> f32 {
  let d = b - a;
  let t = sat(dot(p - a, d) / dot(d, d));
  return length(p - a - d * t) - w * (1.0 - t);
}
/// Inside of a triangle.
fn wedge(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 {
  let e0 = b - a; let e1 = c - b; let e2 = a - c;
  let v0 = p - a; let v1 = p - b; let v2 = p - c;
  let q0 = v0 - e0 * sat(dot(v0, e0) / dot(e0, e0));
  let q1 = v1 - e1 * sat(dot(v1, e1) / dot(e1, e1));
  let q2 = v2 - e2 * sat(dot(v2, e2) / dot(e2, e2));
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(min(vec2f(dot(q0, q0), s * (v0.x * e0.y - v0.y * e0.x)), vec2f(dot(q1, q1), s * (v1.x * e1.y - v1.y * e1.x))), vec2f(dot(q2, q2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}

// ---------------------------------------------------------------- Eyes and brows

struct Eye {
  x: f32,        // -1 at the corner by the nose, 1 at the other
  y: f32,        // over the middle of the eye, as if it did not slant
  top: f32,
  low: f32,
  slope: f32,    // how steep the lid is here: lines keep their weight on it
};

fn upper(x: f32, hh: f32, soft: f32) -> f32 {
  return bow(x, -0.36 * hh, mix(0.12, -0.04, soft) * hh, hh, mix(0.18, 0.02, soft), mix(2.35, 2.55, soft), mix(0.82, 0.62, soft));
}

fn eye_of(p: vec2f, k: Actor) -> Eye {
  let hw = k.eye.z;
  let hh = k.eye.w;
  let soft = k.cut.y;
  let lids = max(k.live.x, 0.0);
  let wide = 1.0 + max(-k.live.x, 0.0) * 0.55;
  var e: Eye;
  e.x = (abs(p.x) - k.eye.x) / hw;
  e.y = p.y - k.eye.y - k.cut.x * hh * e.x;
  let xc = clamp(e.x, -1.0, 1.0);
  let inner = -0.36 * hh;
  let outer = mix(0.12, -0.04, soft) * hh;
  var top = upper(xc, hh * wide, soft);
  // Anger presses the lid down by the nose, grief at the other end.
  top -= hh * (max(-k.mood.x, 0.0) * 0.34 * smoothstep(0.75, -0.75, xc) + max(k.mood.x, 0.0) * 0.20 * smoothstep(-0.5, 1.0, xc)) * (1.0 - xc * xc);
  let low = bow(xc, inner, outer, -hh * mix(0.70, 0.90, soft) * wide, 0.20, 2.2, 0.74);
  // Shut, both lids meet in one line; smiling eyes bend the other way.
  let glad = smoothstep(0.45, 0.9, k.mood.y);
  let shut = mix(inner, outer, xc * 0.5 + 0.5) + hh * mix(-0.50, 0.55, glad) * (1.0 - xc * xc) - hh * 0.10;
  e.top = mix(top, shut, lids);
  e.low = mix(low, shut, lids);
  let xa = max(xc - 0.06, -1.0);
  let xb = min(xc + 0.06, 1.0);
  let s = (upper(xb, hh, soft) - upper(xa, hh, soft)) / ((xb - xa) * hw);
  e.slope = sqrt(1.0 + s * s * (1.0 - lids));
  return e;
}

/// Upper lashes: one wedge of ink that lies on the lid, thin by the nose, broad outside, with a
/// sharp point past the corner; a lady has three more.
fn lashes(p: vec2f, px: f32, k: Actor, e: Eye) -> f32 {
  let hw = k.eye.z;
  let hh = k.eye.w;
  if (e.x < -1.5 || e.x > 1.9 || abs(e.y) > hh * 2.8 + 0.003) { return 0.0; }
  let lids = max(k.live.x, 0.0);
  let flick = max(k.lips.w, 0.02);
  let past = max(e.x - 1.0, 0.0);
  let tail = sat(1.0 - past / flick);
  // From afar the lashes are what is left of an eye: never thinner than a pixel.
  // Shut, they are all there is of it: the darkest line in the face.
  let full = max(k.iris_low.w * hh * mix(1.0, 0.92, lids), px * mix(1.5, 2.6, lids));
  let thick = full * mix(0.30, 1.0, smoothstep(-0.95, 0.60, e.x)) * tail;
  let low = e.top + past * hw * mix(0.10, 0.26, k.extra.y) - hh * 0.03;
  let d = max(low - e.y, e.y - low - thick) / e.slope;
  var ink = inside(d, px) * step(-1.02, e.x) * step(e.x, 1.0 + flick);
  // The point by the nose.
  let q = vec2f(e.x * hw, e.y);
  let inner = mix(-0.36, -0.46, lids) * hh;
  ink = max(ink, inside(needle(q, vec2f(-0.90 * hw, inner + hh * mix(0.17, 0.05, lids)), vec2f(-1.13 * hw, inner - hh * 0.25), full * 0.13), px));
  // The corner, where the stroke turns down round the outside.
  let dc = (abs(e.y - e.low) - full * 0.34 * smoothstep(0.42, 1.0, e.x)) * 0.8;
  ink = max(ink, inside(dc, px) * step(e.x, 1.0) * smoothstep(0.42, 0.58, e.x));
  if (k.extra.y > 0.7) {
    let r = hh * 0.62;
    let edge = mix(-0.04, -0.10, lids) * hh;
    // They grow out of the stroke and never into the white of the eye.
    let over = max((e.top - e.y) * step(e.x, 0.99), -step(0.99, e.x));
    let l0 = thorn(q, vec2f(0.60 * hw, hh * mix(0.62, 0.20, lids) + full * 0.5), vec2f(0.88 * hw, hh * mix(0.62, 0.20, lids) + full * 0.6 + r * 0.72), full * 0.30);
    let l1 = thorn(q, vec2f(0.80 * hw, hh * mix(0.36, 0.08, lids) + full * 0.4), vec2f(1.22 * hw, hh * mix(0.36, 0.08, lids) + full * 0.5 + r * 0.50), full * 0.34);
    let l2 = thorn(q, vec2f(0.95 * hw, edge + full * 0.3), vec2f(1.42 * hw, edge + r * 0.36), full * 0.34);
    ink = max(ink, inside(max(min(l0, min(l1, l2)), over), px));
    // And two below.
    ink = max(ink, inside(thorn(q, vec2f(0.70 * hw, -hh * mix(0.60, 0.16, lids)), vec2f(0.86 * hw, -hh * mix(0.60, 0.16, lids) - r * 0.36), full * 0.13), px) * 0.9);
    ink = max(ink, inside(thorn(q, vec2f(0.87 * hw, -hh * mix(0.38, 0.14, lids)), vec2f(1.10 * hw, -hh * mix(0.38, 0.14, lids) - r * 0.30), full * 0.13), px) * 0.9);
  }
  return ink;
}

/// Brows: long and thin, broadest a little way from the nose.
fn brows(p: vec2f, px: f32, k: Actor) -> f32 {
  let x = (abs(p.x) - k.eye.x) / k.brow.w;
  if (abs(x) > 1.04) { return 0.0; }
  let mood = k.mood.x;
  let lids = k.live.x;
  let y = k.eye.y + k.brow.x + k.brow.w * (k.brow.y * x + k.brow.z * (1.0 - x * x) - mood * 0.32 * x) + mood * mix(0.0040, 0.0044, step(0.0, mood)) - lids * 0.0020;
  // A man's are strokes of a broad brush, a lady's a fine one.
  let t = max(k.line.w, px * 1.15) * 0.5 * smoothstep(1.04, mix(0.36, 0.10, k.extra.y), x) * smoothstep(-1.04, -0.82, x);
  let d = (abs(p.y - y) - t) / sqrt(1.0 + sq(k.brow.y - 2.0 * k.brow.z * x - mood * 0.32));
  return inside(d, px) * step(1e-5, t);
}

/// A drawn face comes round to whoever looks at it: seen from three quarters the far eye keeps
/// more of its width, and in profile the near one sits further back and is narrower.
fn come_round(face: Actor, x: f32, turn: f32) -> Actor {
  var k = face;
  let t = abs(turn);
  if (x * turn < 0.0) {
    let a = smoothstep(0.20, 0.62, t);
    k.eye.x -= 0.0030 * a;
    k.eye.z *= 1.0 + 0.15 * a;
  } else {
    let a = smoothstep(0.70, 0.98, t);
    k.eye.x += 0.0065 * a;
    k.eye.z *= 1.0 - 0.18 * a;
  }
  return k;
}

/// `turn` says from which side it is seen: 1 straight from its right, 0 from the front.
/// `sun` says on which side the light falls, in the same way.
fn draw_face(p: vec2f, px: f32, skin: vec3f, face: Actor, turn: f32, sun: f32) -> Drawn {
  var o = Drawn(skin, 0.0, 0.0, 0.0);
  let k = come_round(face, p.x, turn);
  let line = k.line.rgb;
  let side = select(-1.0, 1.0, p.x > 0.0);
  let lids = max(k.live.x, 0.0);
  let smile = k.mood.y;
  let grace = k.extra.y;
  let warm = skin * vec3f(0.62, 0.36, 0.32);
  let dark = skin * vec3f(0.26, 0.10, 0.10);
  // Two in one body: each eye has its own colour, blue on his right and ember on his left.
  let two = k.mood.w > 1.5;
  let own = select(vec3f(1.0, 0.24, 0.045), vec3f(0.10, 0.46, 1.0), p.x > 0.0);
  // Below nothing, a mood takes back even what a face glows with by nature.
  let glow = min(max(k.mood.w, k.cut.w * sat(1.0 + k.mood.w)), 1.0);
  let tip = k.extra.w;
  // The side of the nose that lies in the shade: away from the light, or from us if that is
  // where the light comes from.
  let off = select(-1.0, 1.0, sun - turn * 0.6 < 0.0);

  // ---- What an airbrush leaves on the paint: the brow a little deeper under the hair, the sides
  // of the jaw too, and a breath of red below the eyes and on the tip of the nose.
  {
    let q = vec2f(abs(p.x), p.y);
    let under_hair = smoothstep(k.eye.y + k.eye.w + 0.0060, k.eye.y + k.eye.w + 0.0420, q.y);
    let jaw = smoothstep(0.0360, 0.0600, q.x) * smoothstep(k.eye.y - 0.004, k.eye.y - 0.040, q.y);
    o.col = mix(o.col, skin * vec3f(0.95, 0.79, 0.75), 0.42 * under_hair + 0.40 * jaw);
    let c = (q - vec2f(k.eye.x + 0.0050, k.eye.y - k.eye.w - 0.0085)) / vec2f(0.0200, 0.0105);
    let n = (q - vec2f(0.0, tip + 0.0015)) / vec2f(0.0085, 0.0065);
    o.col = mix(o.col, skin * vec3f(1.03, 0.76, 0.72), 0.34 * exp(-dot(c, c) * 1.6) + 0.26 * exp(-dot(n, n) * 1.4));
  }

  // ---- Cheeks
  let blush = sat(k.extra.x + k.mood.z);
  if (blush > 0.0) {
    let c = vec2f(abs(p.x) - k.eye.x - 0.006, p.y - k.eye.y + k.eye.w * 0.9 + 0.0150);
    let r = length(c / vec2f(0.0175, 0.0085));
    o.col = mix(o.col, skin * vec3f(1.04, 0.62, 0.60), sat(1.0 - r) * blush * 0.80);
    if (blush > 0.55) {
      for (var i = -1.0; i < 1.5; i += 1.0) {
        let a = vec2f(i * 0.0056, 0.0);
        o.col = mix(o.col, skin * vec3f(0.86, 0.34, 0.34), inside(needle(c, a + vec2f(-0.0016, -0.0034), a + vec2f(0.0016, 0.0034), 0.00055), px) * (blush - 0.55) * 2.0);
      }
    }
  }

  // ---- Nose
  if (grace < 0.4) {
    // From the front a nose is little more than the shade beside its tip. The more it turns, the
    // further the line runs up the bridge.
    let far = smoothstep(0.14, 0.62, abs(turn));
    let start = mix(tip + 0.0170, k.eye.y - 0.0100, far);
    let s = smoothstep(start, tip, p.y);
    let x = off * mix(0.0004, 0.0021, s * s);
    let t = 0.00006 + 0.00072 * s;
    let d = max(abs(p.x - x) - t, max(p.y - start, tip - p.y));
    let hook = needle(p, vec2f(x + off * 0.0004, tip + 0.0004), vec2f(x - off * 0.0062, tip - 0.0012), 0.00058);
    o.col = mix(o.col, mix(warm, dark, 0.50), max(inside(d, px), inside(hook, px) * 0.85));
    let high = mix(tip + 0.0140, k.eye.y - 0.0130, far);
    o.shade = max(o.shade, inside(wedge(p, vec2f(x, high), vec2f(x, tip + 0.0002), vec2f(off * mix(0.0086, 0.0104, far), tip + 0.0042)), px));
  } else {
    // A small leaf of shade beside the tip, no more: a long one reads as a cut.
    let a = vec2f(off * 0.0016, tip + 0.0064);
    let b = vec2f(off * 0.0034, tip - 0.0004);
    let d = needle(p, a, b, 0.00115 * mix(1.0, 0.92, smoothstep(0.4, 1.0, grace)));
    o.col = mix(o.col, mix(skin, warm, 0.62), inside(d, px));
    let e = needle(p, vec2f(-off * 0.0030, tip - 0.0014), vec2f(off * 0.0020, tip - 0.0022), 0.00045);
    o.col = mix(o.col, mix(skin, warm, 0.8), inside(e, px) * 0.8);
  }
  // ---- Lines of age
  if (k.extra.z > 0.0) {
    let q = vec2f(abs(p.x), p.y);
    let a = needle(q, vec2f(0.0165, tip + 0.0010), vec2f(0.0262, k.mouth.x + 0.0030), 0.00062);
    let b = needle(q, vec2f(k.eye.x - 0.016, k.eye.y - k.eye.w - 0.0045), vec2f(k.eye.x + 0.006, k.eye.y - k.eye.w - 0.0095), 0.00052);
    let c = needle(q, vec2f(0.0500, k.eye.y - 0.020), vec2f(0.0420, k.mouth.x - 0.004), 0.00050);
    // Up to a half it is only a want of sleep: nothing but the rings under the eyes.
    let old = smoothstep(0.5, 0.6, k.extra.z);
    let bag = length((q - vec2f(k.eye.x - 0.003, k.eye.y - k.eye.w - 0.0030)) / vec2f(0.0150, 0.0062)) - 1.0;
    o.col = mix(o.col, skin * vec3f(0.80, 0.68, 0.80), inside(max(bag, (q.y - k.eye.y + k.eye.w * 0.7) / 0.006) * 0.006, px) * (1.0 - old) * 0.75);
    o.col = mix(o.col, mix(warm, dark, 0.3), max(max(inside(a, px) * old, inside(b, px)), inside(c, px) * 0.7 * old) * min(k.extra.z + 0.2, 1.0));
  }

  // ---- Mouth
  {
    // From the side it moves round to whoever is looking, as in every drawing.
    let round = turn * smoothstep(0.50, 0.97, abs(turn));
    let p = vec2f(p.x - round * 0.0125, p.y);
    let open = k.live.y;
    let teeth = k.more.y;
    let w = k.mouth.y * (1.0 - 0.18 * sat(open)) * (1.0 + 0.12 * abs(round)) * (1.0 + 0.10 * teeth * (0.6 + abs(smile)));
    let x = p.x / w;
    let bend = (k.mouth.z + smile * 0.50) * w;
    let mid = k.mouth.x - open * 0.0010 + teeth * 0.0022;
    // Clenched in anger the corners go down and the lips square up.
    let m = mid + bend * (x * x - 0.45);
    let arch = sqrt(max(1.0 - x * x, 0.0));
    let block = pow(max(1.0 - pow(abs(x), mix(2.0, 5.0, teeth)), 0.0), 0.5);
    let up = m + (open * 0.0026 + teeth * 0.0022) * block;
    let low = m - (open * 0.0165 + teeth * 0.0062) * block;
    let gape = max(open, teeth * 0.8);
    if (gape > 0.02) {
      let hole = inside(max(max(p.y - up, low - p.y), abs(p.x) - w), px);
      var c = vec3f(0.20, 0.030, 0.035);
      let tongue = length((p - vec2f(0.0, mid - open * 0.0180)) / vec2f(w * 0.70, 0.0100 * open + 0.001));
      c = mix(c, vec3f(0.66, 0.17, 0.18), smoothstep(1.06, 0.94, tongue) * step(0.05, open));
      let white = vec3f(0.92, 0.90, 0.88);
      let row = mix(0.0034, 0.0046, sat(open));
      c = mix(c, white, inside(up - row - p.y, px) * smoothstep(0.25, 0.45, max(open, teeth)));
      if (teeth > 0.05) {
        c = mix(c, white, inside(p.y - low - mix(0.0040, 0.0034, sat(open)), px) * teeth);
        // The line where they meet, and a few between them: not one more than it takes.
        let meet = abs(p.y - (up + low) * 0.5) - 0.00026;
        let cell = 0.0062;
        let gap = abs(fract(p.x / cell) - 0.5) * cell - 0.00016;
        c = mix(c, vec3f(0.40, 0.28, 0.30), max(inside(meet, px) * step(open, 0.12), inside(gap, px) * 0.55) * teeth);
      }
      o.col = mix(o.col, c, hole);
      o.shade *= 1.0 - hole;
    }
    let lips = k.lips.rgb;
    let fade = smoothstep(1.04, 0.90, abs(x));
    if (k.mouth.w > 0.05) {
      // Lips: a breath of colour above and below, with a touch of light.
      let rose = max(inside(abs(p.y - low + 0.0026) - 0.0022 * arch, px) * smoothstep(0.72, 0.30, abs(x)), inside(abs(p.y - up - 0.0010) - 0.0011 * arch, px) * smoothstep(0.80, 0.40, abs(x)) * 0.7);
      o.col = mix(o.col, mix(skin, lips, 0.80), rose * k.mouth.w * (1.0 - 0.7 * teeth));
      o.col = mix(o.col, vec3f(1.0, 0.94, 0.92), inside(needle(p, vec2f(-0.0022, low - 0.0022), vec2f(0.0016, low - 0.0024), 0.00050), px) * k.mouth.w * 0.8);
    }
    // The shade beneath the lower lip: one short stroke.
    let under = needle(p, vec2f(-w * 0.34, low - 0.0060), vec2f(w * 0.34, low - 0.0060), mix(0.00072, 0.00056, grace));
    o.col = mix(o.col, mix(skin, warm, 0.72), inside(under, px) * 0.85);
    // The line itself is thin in the middle and presses down at the corners.
    let t = 0.00022 + 0.00062 * smoothstep(0.20, 0.88, abs(x)) * smoothstep(1.04, 0.92, abs(x));
    let l = min(abs(p.y - up) - t, select(1.0, abs(p.y - low) - 0.00046, gape > 0.05));
    o.col = mix(o.col, dark, inside(l, px) * fade * step(abs(x), 1.04));
    if (abs(smile) > 0.25 && gape < 0.4) {
      // A corner that is pulled up or down leaves a mark.
      let c = needle(vec2f(abs(p.x), p.y), vec2f(w * 1.02, m + sign(smile) * 0.0016 - 0.0008), vec2f(w * 1.12, m + sign(smile) * 0.0030 + 0.0010), 0.0005);
      o.col = mix(o.col, mix(warm, dark, 0.5), inside(c, px) * smoothstep(0.25, 0.6, abs(smile)));
    }
  }

  // ---- Brows, and the folds between them
  if (k.mood.x < -0.55) {
    let q = vec2f(abs(p.x), p.y - k.eye.y);
    let a = needle(q, vec2f(0.0052, 0.0050), vec2f(0.0034, 0.0150), 0.00060);
    let b = needle(q, vec2f(0.0098, 0.0012), vec2f(0.0068, 0.0076), 0.00050);
    o.col = mix(o.col, mix(warm, dark, 0.5), max(inside(a, px), inside(b, px) * 0.8) * smoothstep(-0.55, -0.85, k.mood.x));
  }

  // ---- What frightens or darkens a face
  let gloom = k.more.w;
  if (gloom > 0.0) {
    // Shade from the hair down to the cheeks; its lower edge is a row of strokes.
    let cell = floor(p.x / 0.0046);
    let u = abs(fract(p.x / 0.0046) - 0.5) * 2.0;
    let r = hash22(vec2f(cell, 5.0)).x;
    let edge = k.eye.y - k.eye.w - 0.0030 - 0.0140 * r * (1.0 - u * u) - 0.10 * abs(p.x);
    let on = inside(edge - p.y, px) * gloom;
    o.col = mix(o.col, o.col * vec3f(0.42, 0.40, 0.56), on);
    o.shade = max(o.shade, on);
  }
  o.col = mix(o.col, line * 0.85, brows(p, px, k));

  // ---- Eyes
  let hw = k.eye.z;
  let hh = k.eye.w;
  let e = eye_of(p, k);
  if (e.x > -1.45 && e.x < 1.80 && abs(p.y - k.eye.y) < hh * 2.8 + 0.004) {
    let soft = k.cut.y;
    let x = e.x;
    let y = e.y;
    let edge = (abs(x) - 1.0) * hw;
    let ball = inside(max(max(y - e.top, e.low - y), edge), px);
    if (ball > 0.0) {
      // White, in the shade of the lashes.
      let shade = inside((e.top - hh * mix(0.42, 0.34, soft) - y), px * 2.0);
      var c = mix(vec3f(0.93, 0.93, 0.95), vec3f(0.55, 0.54, 0.70), shade * 0.85);
      // It is a ball: greyer towards both corners, and pink in the one by the nose.
      c *= mix(vec3f(1.0), vec3f(0.80, 0.81, 0.90), smoothstep(0.45, 1.0, abs(x)) * 0.7);
      c = mix(c, vec3f(0.80, 0.55, 0.55), smoothstep(-0.82, -0.98, x) * 0.8);
      // Iris: taller than wide, and cut off by the lid.
      let small = mix(1.0, 0.36, k.more.x);
      let ry = hh * k.cut.z * small;
      let rx = ry * mix(0.86, 0.82, soft);
      let at = vec2f(side * k.live.z * hw * 0.40 - hw * 0.03, k.live.w * hh * 0.35 + hh * mix(0.13, 0.08, soft));
      let q = vec2f(x * hw - at.x, y + k.cut.x * hh * x * 0.7 - at.y) / vec2f(rx, ry);
      let r = length(q);
      let pr = px / rx;
      let deep = select(k.iris.rgb, own * own * 0.42, two);
      let clear = select(k.iris_low.rgb, own, two);
      // Dark above, its own colour below, and at the bottom a crescent of light in a neighbouring
      // colour with a brighter one inside it.
      let near = smoothstep(0.13, 0.045, pr);
      let slit = select(k.iris.w, 0.0, k.mood.w < -0.5);
      let hole = mix(vec2f(0.34, 0.40), vec2f(0.13, 0.74), slit);
      let pupil = length((q - vec2f(0.0, 0.03)) / hole) - 1.0;
      var ir = mix(deep, clear, smoothstep(0.42, -0.55, q.y) * 0.78);
      // Threads that run from the pupil to the rim, and get lost before they reach it.
      let turnd = atan2(q.y, q.x);
      let thread = sin(turnd * 31.0 + 0.7) * 0.5 + sin(turnd * 19.0 + 2.1) * 0.3 + sin(turnd * 53.0) * 0.2;
      ir *= 1.0 + 0.55 * thread * near * smoothstep(0.90, 0.60, r) * smoothstep(0.30, -0.20, q.y);
      let beside = mix(clear, clear.brg, 0.24);
      let belly = max(r - 0.86, 0.90 - length(q - vec2f(0.0, 0.42)));
      ir = mix(ir, beside * 1.20 + vec3f(0.07), inside(belly, pr) * 0.92);
      let heart = max(r - 0.78, 1.04 - length(q - vec2f(0.0, 0.44)));
      ir = mix(ir, clear * 1.35 + vec3f(0.24), inside(heart, pr) * 0.90);
      // The lid's shade, with a breath of sky in it.
      let shut = 0.16 + 0.16 * q.x * q.x - q.y;
      ir = mix(ir, deep * 0.22, inside(shut, pr * 1.5));
      ir = mix(ir, deep * 0.55 + vec3f(0.05, 0.09, 0.17), inside(max(max(shut + 0.13, r - 0.76), 0.50 + 0.18 * q.x * q.x - q.y * 1.6 + 0.10), pr) * near * 0.65);
      // A fine bright ring inside of the dark one.
      ir = mix(ir, clear * 1.15 + vec3f(0.10), inside(abs(r - 0.80) - 0.022, pr) * near * 0.55 * smoothstep(0.25, -0.35, q.y));
      ir = mix(ir, deep * 0.10, inside(0.87 - r, pr));
      ir = mix(ir, deep * 0.50 + clear * 0.10, inside(pupil * mix(0.34, 0.13, slit) - 0.055, pr) * step(slit, 1.5) * near * 0.8);
      ir = mix(ir, deep * 0.04, inside(pupil * mix(0.34, 0.13, slit), pr) * step(slit, 1.5));
      // Power: the whole iris burns, white in the middle, and lights the white of the eye.
      let hot = smoothstep(0.35, 1.0, glow);
      ir = mix(ir, select(clear * 1.1 + vec3f(0.18), clear * 1.2 + vec3f(0.02), two), hot * inside(r - 0.90, pr) * (1.0 - 0.85 * inside(pupil * 0.30, pr) * step(slit, 1.5)));
      c = mix(c, select(clear * 0.62 + vec3f(0.10), clear * 0.30 + vec3f(0.035), two), hot * select(0.60, 0.85, two));
      let disc = inside(r - 1.0, pr);
      c = mix(c, ir, disc);
      o.emis += glow * disc * (0.35 + 0.65 * smoothstep(1.0, 0.2, r)) * ball + hot * 0.12 * ball;
      // Glints sit on the same side of both eyes, towards the light.
      let g = vec2f(q.x * side, q.y);
      let gt = vec2f(0.970 * (g.x + 0.34) + 0.243 * (g.y - 0.36), 0.970 * (g.y - 0.36) - 0.243 * (g.x + 0.34));
      let g1 = length(gt / vec2f(0.26, 0.36)) - 1.0;
      let g2 = length((g - vec2f(0.40, -0.40)) / vec2f(0.13, 0.15)) - 1.0;
      let g3 = length(g - vec2f(0.10, 0.56)) - 0.075;
      let g4 = length(g - vec2f(0.56, -0.16)) - 0.055;
      let small_ones = max(inside(g3, pr), inside(g4, pr) * 0.8) * near;
      let spark = max(max(inside(g1 * 0.30, pr), inside(g2 * 0.14, pr) * 0.9), small_ones) * inside(r - 1.05, pr) * (1.0 - smoothstep(0.55, 0.8, k.more.x));
      c = mix(c, vec3f(1.0), spark);
      o.emis += spark * 0.10 * ball;
      o.col = mix(o.col, c, ball);
      o.eye = ball;
      o.shade *= 1.0 - ball;
    }
    let lash = k.iris_low.w * hh;
    // Fold of the lid: a hair's breadth over the lashes, and longer outside.
    let fold = e.top + lash * mix(0.45, 1.05, smoothstep(-1.0, 0.6, x)) + hh * mix(0.20, 0.26, soft) * (1.0 - lids * 0.5) + hh * 0.05 * x;
    let df = (abs(y - fold) - 0.00034 * smoothstep(-0.75, 0.0, x)) / e.slope;
    o.col = mix(o.col, mix(warm, dark, 0.35), inside(df, px) * smoothstep(-0.80, -0.55, x) * smoothstep(1.16, 0.95, x));
    // Lower lid: only its outer half is drawn.
    let dw = abs(y - e.low) - 0.00034;
    o.col = mix(o.col, mix(line, dark, 0.5), inside(dw, px) * smoothstep(-0.30, 0.15, x) * step(x, 1.0) * 0.9);
    let ink = mix(line * 0.40, line * 0.75 + vec3f(0.05, 0.010, 0.010), smoothstep(-0.2, -1.0, x) * 0.7);
    let stroke = lashes(p, px, k, e);
    o.col = mix(o.col, ink, stroke);
    o.eye *= 1.0 - stroke;
    o.emis *= 1.0 - stroke;
  }

  // ---- Light that runs out at the corners of eyes like these
  if (two && lids < 0.6) {
    let now = floor(frame.cam.w * 12.0);
    let wild = hash22(vec2f(now, side + 3.0));
    let q = vec2f(abs(p.x), p.y);
    let a = vec2f(k.eye.x + hw * 0.92, k.eye.y + hh * 0.10);
    let b = a + vec2f(0.021 + 0.008 * wild.x, 0.006 + 0.007 * wild.y);
    let c = a + vec2f(0.013 + 0.006 * wild.y, 0.0145 + 0.005 * wild.x);
    let f = max(inside(thorn(q, a, b, 0.0024), px), inside(thorn(q, a + vec2f(-0.001, 0.001), c, 0.0017), px));
    let g = max(inside(thorn(q, a, b, 0.0011), px), inside(thorn(q, a + vec2f(-0.001, 0.001), c, 0.0007), px));
    let lit = f * (1.0 - o.eye);
    o.col = mix(o.col, mix(own, vec3f(1.0), 0.55 * g + 0.10), lit);
    o.emis = max(o.emis, lit * 0.9);
    o.shade *= 1.0 - lit;
  }

  // ---- A drop of sweat, running down the temple
  if (k.more.z > 0.0) {
    // On the side we look at.
    let q = (vec2f(p.x * select(-1.0, 1.0, turn > -0.04), p.y) - vec2f(k.eye.x + k.eye.z + 0.0040, mix(0.012, -0.044, sat(k.more.z)))) / 1.35;
    let d = max(length(q / vec2f(1.0, 1.15)) - 0.0040, -1.0);
    let point = wedge(q, vec2f(-0.0034, 0.0022), vec2f(0.0034, 0.0022), vec2f(0.0004, 0.0130));
    let drop = min(d, point);
    let on = smoothstep(0.0, 0.08, k.more.z) * smoothstep(1.0, 0.90, k.more.z);
    o.col = mix(o.col, vec3f(0.12, 0.24, 0.40), inside(drop - 0.00055, px) * on);
    o.col = mix(o.col, vec3f(0.66, 0.86, 0.97), inside(drop, px) * on);
    o.col = mix(o.col, vec3f(1.0), inside(length(q - vec2f(-0.0013, 0.0004)) - 0.0011, px) * on);
    o.eye = max(o.eye, inside(drop, px) * on);
  }
  return o;
}
