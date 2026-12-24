// Shared by every pass that draws or lights the scene.

const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;
const WORLD: f32 = 4096.0;
const GRID: f32 = 2048.0;

struct Frame {
  view_proj: mat4x4f,        // jittered; depth is reversed, far plane at infinity
  view_proj_clean: mat4x4f,  // no jitter
  prev_view_proj: mat4x4f,   // last frame, no jitter
  view: mat4x4f,
  cam: vec4f,                // xyz, w = time in seconds
  cam_right: vec4f,          // xyz, w = tan(half horizontal fov)
  cam_up: vec4f,             // xyz, w = tan(half vertical fov)
  cam_fwd: vec4f,            // xyz, w = near plane
  size: vec4f,               // render width, height and their inverses
  jitter: vec4f,             // xy = jitter in clip units, z = frame index, w = delta time
  light_dir: vec4f,          // towards the sun, or the moon at night; w = how hard it rains
  light_col: vec4f,          // its colour at the ground, w = shadow softness
  sun_dir: vec4f,            // the sun itself, even below the horizon; w = night 0..1
  moon_dir: vec4f,           // w = cloud cover
  ambient: vec4f,            // flat ambient for interiors, w = 1 indoors
  fog: vec4f,                // density, height falloff, base height, shaft strength
  fog_col: vec4f,            // interior fog colour, w = exposure compensation
  wind: vec4f,               // direction xz, strength, wetness
  mood: vec4f,               // focus, hurt, low health, saturation
  scan: vec4f,               // origin of Aldovic's scan pulse, w = radius
  scan_col: vec4f,           // colour, w = strength
  shadow_mat: array<mat4x4f, 4>,
  shadow_far: vec4f,
  shadow_texel: vec4f,
  push: array<vec4f, 8>,     // things that part the grass: xyz, w = radius
  tiles: vec4f,              // light tiles across and down, light count, cloud shadow strength
  window: vec4f,             // indoors: centre and radius of the opening the light falls through
  dial: vec4f,               // turns of the short and long hand, 1 if it is the clock
  impact: vec4f,             // where on the screen a heavy blow lands, which of its two drawings is up, how much the world is a page of manga
  impact_col: vec4f,         // its colour, w = how bright the player wants the picture
  lens: vec4f,               // for scenes: sharp this far away, how much the rest blurs, depth of the sharp part, 1 if nothing fades before it
  hero: vec4f,               // the hero's chest, and how much of whatever stands before it thins out
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var samp: sampler;         // trilinear, repeating
@group(0) @binding(2) var samp_clamp: sampler;   // trilinear, clamped
@group(0) @binding(3) var lut_trans: texture_2d<f32>;
@group(0) @binding(4) var lut_sky: texture_2d<f32>;
@group(0) @binding(5) var<storage, read> env: Env;
@group(0) @binding(6) var noise_tex: texture_2d<f32>;
@group(0) @binding(7) var cloud_pics: texture_2d_array<f32>;   // way it faces, height on its ball, outline

struct Env {
  sh: array<vec4f, 9>,       // sky irradiance, already convolved
  exposure: vec4f,           // x = current exposure, y = average luminance
};

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn sat3(x: vec3f) -> vec3f { return clamp(x, vec3f(0.0), vec3f(1.0)); }
fn sq(x: f32) -> f32 { return x * x; }

// What a colour on the screen is worth in the scene right now.
fn on_screen() -> f32 { return 1.0 / max(env.exposure.x * frame.fog_col.w, 1e-3); }
// Lamps and lanterns keep their colour however dark it gets: past a point, more power only
// makes them shine further, not paler.
fn shining(alb: vec3f, emis: f32) -> vec3f {
  let e = alb * emis;
  let peak = max(max(e.r, max(e.g, e.b)) / on_screen(), 1e-4);
  return e * min(1.0, (1.35 + 0.30 * log2(max(peak / 1.35, 1.0))) / peak);
}
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }

fn vnoise3(p: vec3f) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  let h = vec4f(0.0, 57.0, 113.0, 170.0) + dot(i, vec3f(1.0, 57.0, 113.0));
  let a = fract(sin(h) * 43758.5453);
  let b = fract(sin(h + 1.0) * 43758.5453);
  let m = mix(a, b, u.x);
  return mix(mix(m.x, m.y, u.y), mix(m.z, m.w, u.y), u.z);
}

fn hash12(p: vec2f) -> f32 {
  var q = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
fn hash22(p: vec2f) -> vec2f {
  var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.xx + q.yz) * q.zy);
}
// Interleaved gradient noise, shifted every frame so TAA averages it out.
fn ign(px: vec2f) -> f32 {
  let p = px + 5.588238 * (frame.jitter.z % 64.0);
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}

// Octahedral normals.
fn oct_wrap(v: vec2f) -> vec2f {
  return (1.0 - abs(v.yx)) * select(vec2f(-1.0), vec2f(1.0), v.xy >= vec2f(0.0));
}
fn oct_enc(n: vec3f) -> vec2f {
  let m = n / (abs(n.x) + abs(n.y) + abs(n.z));
  let p = select(oct_wrap(m.xy), m.xy, m.z >= 0.0);
  return p * 0.5 + 0.5;
}
fn oct_dec(e: vec2f) -> vec3f {
  let f = e * 2.0 - 1.0;
  var n = vec3f(f, 1.0 - abs(f.x) - abs(f.y));
  let t = sat(-n.z);
  n = vec3f(n.xy + select(vec2f(t), vec2f(-t), n.xy >= vec2f(0.0)), n.z);
  return normalize(n);
}

// Depth and position.
fn view_z(d: f32) -> f32 { return frame.cam_fwd.w / max(d, 1e-7); }
fn ray_dir(uv: vec2f) -> vec3f {
  let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - frame.jitter.xy;
  // Not normalised: its length along the view axis is one.
  return frame.cam_fwd.xyz + frame.cam_right.xyz * (ndc.x * frame.cam_right.w) + frame.cam_up.xyz * (ndc.y * frame.cam_up.w);
}
fn world_pos(uv: vec2f, d: f32) -> vec3f { return frame.cam.xyz + ray_dir(uv) * view_z(d); }
fn clip_uv(c: vec4f) -> vec2f { return vec2f(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5); }
fn velocity(cur: vec4f, prev: vec4f) -> vec2f { return clip_uv(cur) - clip_uv(prev); }

// ---- Sky ------------------------------------------------------------------

const R_GROUND: f32 = 6360.0;
const R_TOP: f32 = 6460.0;

fn trans_uv(r: f32, mu: f32) -> vec2f {
  let h = sqrt(R_TOP * R_TOP - R_GROUND * R_GROUND);
  let rho = sqrt(max(r * r - R_GROUND * R_GROUND, 0.0));
  let disc = r * r * (mu * mu - 1.0) + R_TOP * R_TOP;
  let d = max(-r * mu + sqrt(max(disc, 0.0)), 0.0);
  let d_min = R_TOP - r;
  let d_max = rho + h;
  return vec2f((d - d_min) / (d_max - d_min), rho / h);
}
fn transmittance(h_km: f32, mu: f32) -> vec3f {
  return textureSampleLevel(lut_trans, samp_clamp, trans_uv(R_GROUND + h_km, mu), 0.0).rgb;
}

// The sky LUT packs more rows near the horizon, where the sky changes fastest.
fn sky_uv(dir: vec3f) -> vec2f {
  let lat = asin(clamp(dir.y, -1.0, 1.0));
  let v = 0.5 + 0.5 * sign(lat) * sqrt(abs(lat) / (PI * 0.5));
  // Longitude relative to the sun, so the LUT is symmetric.
  let s = normalize(frame.sun_dir.xz + vec2f(1e-5, 0.0));
  let d = dir.xz / max(length(dir.xz), 1e-5);
  let u = acos(clamp(dot(s, d), -1.0, 1.0)) / PI;
  return vec2f(u, v);
}
/// Sky without clouds, stars or sun disc.
fn sky(dir: vec3f) -> vec3f { return textureSampleLevel(lut_sky, samp_clamp, sky_uv(dir), 0.0).rgb; }

fn irradiance(n: vec3f) -> vec3f {
  let s = env.sh[0].rgb
    + env.sh[1].rgb * n.y + env.sh[2].rgb * n.z + env.sh[3].rgb * n.x
    + env.sh[4].rgb * (n.x * n.y) + env.sh[5].rgb * (n.y * n.z)
    + env.sh[6].rgb * (3.0 * n.z * n.z - 1.0) + env.sh[7].rgb * (n.x * n.z)
    + env.sh[8].rgb * (n.x * n.x - n.y * n.y);
  return max(s, vec3f(0.0));
}

// Blurry reflection of the sky for rough surfaces.
fn sky_spec(dir: vec3f, rough: f32) -> vec3f {
  var d = dir;
  d.y = max(d.y, 0.0) + 0.02;
  let sharp = sky(normalize(d));
  let blur = irradiance(dir) / PI;
  let below = smoothstep(-0.25 - rough * 0.5, 0.05, dir.y);
  return mix(sharp, blur, sat(rough * 1.4)) * mix(0.35, 1.0, below);
}

// ---- Fog ------------------------------------------------------------------

// Exponential height fog, integrated analytically along the ray.
fn fog_amount(ro: vec3f, dir: vec3f, dist: f32) -> f32 {
  let b = frame.fog.y;
  let y0 = ro.y - frame.fog.z;
  let k = dir.y * b;
  let t = select((1.0 - exp(-clamp(dist * k, -40.0, 40.0))) / k, dist, abs(k) < 1e-5);
  return 1.0 - exp(-frame.fog.x * exp(-clamp(y0 * b, -8.0, 40.0)) * t);
}
// Indoors the light falls through one opening: a round hole in the vault, or the great clock.
// Where on the opening a ray towards the light passes, in radii, and how far away that is.
fn through(p: vec3f) -> vec3f {
  let l = frame.light_dir.xyz;
  let d = frame.window.xyz - p;
  if (frame.dial.z > 0.5) {
    let t = d.z / l.z;
    return vec3f((l.xy * t - d.xy) / frame.window.w, t);
  }
  let t = d.y / l.y;
  return vec3f((l.xz * t - d.xz) / frame.window.w, t);
}
fn stroke(q: vec2f, turns: f32, a: f32, b: f32) -> f32 {
  let d = vec2f(sin(turns * TAU), cos(turns * TAU));
  return length(q - d * clamp(dot(q, d), a, b));
}
fn opening(q: vec3f) -> f32 {
  if (q.z <= 0.0) { return 0.0; }
  let r = length(q.xy);
  let w = 0.006 + q.z * 0.0007;
  var k = smoothstep(0.93 + w, 0.93 - w, r);
  if (k <= 0.0 || frame.dial.z < 0.5) { return k; }
  k *= smoothstep(0.020 - w, 0.020 + w, abs(r - 0.735)) * smoothstep(0.018 - w, 0.018 + w, abs(r - 0.295)) * smoothstep(0.12 - w, 0.12 + w, r);
  // Bars at the hours inside, between them outside.
  let turn = atan2(q.x, q.y) / TAU * 12.0 + select(0.0, 0.5, r > 0.735);
  let bar = abs(fract(turn + 0.5) - 0.5) / 12.0 * TAU * r;
  k *= max(smoothstep(0.017 - w, 0.017 + w, bar), step(r, 0.295));
  k *= smoothstep(0.026 - w, 0.026 + w, stroke(q.xy, frame.dial.x, -0.06, 0.48));
  k *= smoothstep(0.018 - w, 0.018 + w, stroke(q.xy, frame.dial.y, -0.08, 0.80));
  return k;
}
fn apply_fog(col: vec3f, pos: vec3f) -> vec3f {
  let v = pos - frame.cam.xyz;
  let dist = length(v);
  let dir = v / max(dist, 1e-4);
  let f = fog_amount(frame.cam.xyz, dir, dist);
  if (frame.ambient.w > 0.5) { return mix(col, frame.fog_col.rgb, f); }
  // Distance tints towards the sky right behind the object: aerial perspective.
  var h = dir;
  h.y = max(h.y, 0.0) * 0.6 + 0.015;
  h = normalize(h);
  let glow = pow(sat(dot(dir, frame.light_dir.xyz)), 8.0);
  let haze = sky(h) * (1.0 + 0.35 * glow);
  let air = 1.0 - exp(-dist * vec3f(0.00016, 0.00024, 0.00042));
  return mix(col * (1.0 - air * 0.75), haze, f) + haze * air * 0.62 * (1.0 - f);
}

// Clouds hang at the back like painted flats, a few pictures used again and again, but every
// one is lit by the real sun, in three tones with a clean edge.
const CLOUDS: i32 = 26;
fn clouds(back: vec3f, dir: vec3f) -> vec3f {
  let cover = frame.moon_dir.w;
  if (dir.y < -0.06 || frame.ambient.w > 0.5) { return back; }
  let night = frame.sun_dir.w;
  let t = frame.cam.w;
  let l = frame.light_dir.xyz;
  let lc = frame.light_col.rgb;
  let side = normalize(vec3f(dir.x, 0.0, dir.z) + vec3f(1e-5, 0.0, 0.0));
  let air = sky(normalize(vec3f(side.x, 0.24, side.z)));
  let unit = max(0.26 * lum(lc), lum(air) * mix(1.0, 2.0, night));
  let warm = lc / max(max(lc.r, lc.g), max(lc.b, 1e-4));
  let light = mix(mix(vec3f(0.96, 0.99, 1.00), warm, 0.55) * 0.96, vec3f(0.30, 0.66, 0.92), night);
  let shade = light * vec3f(0.34, 0.45, 0.56) + air / unit * 0.40;
  let mid = mix(shade, light, 0.58);
  let toward = pow(sat(dot(dir, l)), 7.0);
  var c = back;

  let q = dir.xz / (dir.y + 0.16);
  let el = asin(clamp(dir.y, -1.0, 1.0));
  let az = atan2(dir.x, dir.z);
  let px = frame.cam_up.w * 2.0 * frame.size.w;
  let along = dot(l, vec3f(side.z, 0.0, -side.x));
  let sun = normalize(vec3f(along, l.y + 0.30, -dot(l, side)));
  for (var i = 0; i < CLOUDS; i++) {
    let f = f32(i);
    let k = f / f32(CLOUDS - 1);
    let h = hash22(vec2f(f * 1.37, 3.7));
    let g = hash22(vec2f(f * 2.11, 9.1));
    // The far ones come first: low over the horizon, wide and pale.
    let grow = smoothstep(g.x * 0.75, g.x * 0.75 + 0.22, cover);
    if (grow <= 0.0) { continue; }
    let foot = mix(0.055, 0.46, k * k) + 0.06 * h.y;
    let w = mix(0.24, 0.46, h.x) * mix(1.20, 0.70, k) * mix(0.4, 1.0, grow);
    let y = (el - foot) / w;
    if (y <= 0.0 || y >= 1.0) { continue; }
    var x = az - f * 2.39996 - t * mix(0.0004, 0.0012, k);
    x = (x - TAU * round(x / TAU)) * cos(foot + 0.12) / w;
    if (abs(x) >= 1.0) { continue; }
    let turn = select(-1.0, 1.0, g.y > 0.5);
    let s = textureSampleLevel(cloud_pics, samp_clamp, vec2f(x * turn * 0.5 + 0.5, 1.0 - y), i % 6, max(log2(px * 512.0 / w), 0.0));
    let a = smoothstep(0.42, 0.58, s.a);
    if (a <= 0.0) { continue; }
    let nxy = (s.xy * 2.0 - 1.0) * vec2f(turn, 1.0);
    let n = vec3f(nxy, sqrt(max(1.0 - dot(nxy, nxy), 0.0)));
    let d = dot(n, sun) + (s.z - 0.5) * 0.34 + y * 0.18;
    var p = mix(shade, mid, smoothstep(0.16, 0.23, d));
    p = mix(p, light, smoothstep(0.54, 0.61, d));
    // Against the light the rims burn.
    p += warm * 0.55 * toward * smoothstep(0.75, 0.52, s.a);
    // The foot melts into the haze, and so does distance.
    p = mix(p * unit, air, (1.0 - k) * 0.42 + 0.50 * smoothstep(0.30, 0.02, y));
    c = mix(c, p, a);
  }
  // Rain: one grey sheet with a few broad strokes in it.
  let sheet = smoothstep(0.70, 0.95, cover);
  if (sheet > 0.0) {
    let s2 = textureSampleLevel(noise_tex, samp, q * vec2f(0.05, 0.11) + t * 0.0015, 1.0).g;
    let grey = (lum(air) * vec3f(0.62, 0.68, 0.80) + air * 0.15) * (0.80 + 0.12 * smoothstep(0.47, 0.51, s2) + 0.12 * smoothstep(0.58, 0.62, s2));
    c = mix(c, grey, sheet * 0.94);
  }
  return c;
}

// ---- Wind -----------------------------------------------------------------

fn gust(p: vec2f, t: f32) -> f32 {
  let w = frame.wind.xy;
  let a = textureSampleLevel(noise_tex, samp, (p - w * t * 5.0) / 83.0, 0.0).r;
  let b = textureSampleLevel(noise_tex, samp, (p - w * t * 8.0) / 27.0 + 0.37, 0.0).g;
  return (a * 0.7 + b * 0.3) * frame.wind.z;
}

// Shared so that blades of grass and the ground under them agree at a distance.
fn grass_color(p: vec2f) -> vec3f {
  let a = textureSampleLevel(noise_tex, samp, p / 210.0, 0.0);
  let b = textureSampleLevel(noise_tex, samp, p / 37.0 + 0.21, 0.0);
  // Three pots of green, laid on in patches with a clean edge.
  let lush = vec3f(0.215, 0.440, 0.078);
  let sunny = vec3f(0.370, 0.500, 0.092);
  let deep = vec3f(0.110, 0.325, 0.080);
  var c = mix(lush, sunny, smoothstep(0.545, 0.595, a.r * 0.65 + b.g * 0.35) * 0.85);
  c = mix(c, deep, smoothstep(0.450, 0.400, a.g * 0.8 + b.b * 0.2) * 0.85);
  return c;
}

struct GBuf {
  @location(0) albedo: vec4f,   // rgb, ambient occlusion
  @location(1) normal: vec4f,   // octahedral normal, translucency, shading model / 3
  @location(2) mat: vec4f,      // roughness, metallic (grass: see `reach`), sqrt(emissive / 32), rim (1/255: grass)
  @location(3) vel: vec2f,
};

struct Full {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
};
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> Full {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Full(vec4f(p * 2.0 - 1.0, 0.0, 1.0), vec2f(p.x, 1.0 - p.y));
}
