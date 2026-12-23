// Physically based atmosphere after Hillaire (2020): transmittance and multiple
// scattering tables once at start-up, then a sky table and its irradiance per frame.

const PI: f32 = 3.14159265;
const R_GROUND: f32 = 6360.0;
const R_TOP: f32 = 6460.0;
const RAYLEIGH: vec3f = vec3f(5.802e-3, 13.558e-3, 33.1e-3);
const MIE_S: f32 = 3.996e-3;
const MIE_A: f32 = 4.40e-3;
const OZONE: vec3f = vec3f(0.650e-3, 1.881e-3, 0.085e-3);

struct Atmo {
  sun: vec4f,     // direction to the sun, w = irradiance above the atmosphere
  night: vec4f,   // night-sky tint, w = observer height in km
  light: vec4f,   // direction to whichever light is casting shadows
  light_col: vec4f,
  indoor: vec4f,  // flat ambient, w = 1 indoors
};
struct Env { sh: array<vec4f, 9>, exposure: vec4f };

@group(0) @binding(0) var<uniform> atmo: Atmo;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var t_trans: texture_2d<f32>;
@group(0) @binding(3) var t_multi: texture_2d<f32>;
@group(0) @binding(4) var t_sky: texture_2d<f32>;
@group(1) @binding(0) var out_tex: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var<storage, read_write> env: Env;

struct Medium { rayleigh: vec3f, mie: f32, ext: vec3f };
fn medium(h: f32) -> Medium {
  let r = exp(-h / 8.0);
  let m = exp(-h / 1.2);
  let o = max(0.0, 1.0 - abs(h - 25.0) / 15.0);
  return Medium(RAYLEIGH * r, MIE_S * m, RAYLEIGH * r + (MIE_S + MIE_A) * m + OZONE * o);
}
fn hit_sphere(r: f32, mu: f32, radius: f32) -> f32 {
  // Distance from height r along cos-zenith mu to a sphere around the planet.
  let disc = r * r * (mu * mu - 1.0) + radius * radius;
  if (disc < 0.0) { return -1.0; }
  let s = sqrt(disc);
  let near = -r * mu - s;
  let far = -r * mu + s;
  if (far < 0.0) { return -1.0; }
  return select(far, near, near > 0.0);
}
fn trans_uv(r: f32, mu: f32) -> vec2f {
  let h = sqrt(R_TOP * R_TOP - R_GROUND * R_GROUND);
  let rho = sqrt(max(r * r - R_GROUND * R_GROUND, 0.0));
  let d = max(-r * mu + sqrt(max(r * r * (mu * mu - 1.0) + R_TOP * R_TOP, 0.0)), 0.0);
  let d_min = R_TOP - r;
  return vec2f((d - d_min) / (rho + h - d_min), rho / h);
}
fn trans(r: f32, mu: f32) -> vec3f {
  return textureSampleLevel(t_trans, samp, trans_uv(r, mu), 0.0).rgb;
}
fn sun_vis(r: f32, mu: f32) -> vec3f {
  // Soft planet shadow, about the width of the sun.
  let horizon = -sqrt(max(1.0 - (R_GROUND / r) * (R_GROUND / r), 0.0));
  return trans(r, mu) * smoothstep(horizon - 0.006, horizon + 0.006, mu);
}

@compute @workgroup_size(8, 8) fn cs_trans(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec2f(textureDimensions(out_tex));
  if (any(vec2f(id.xy) >= dim)) { return; }
  let uv = vec2f(id.xy) / (dim - 1.0);
  let h = sqrt(R_TOP * R_TOP - R_GROUND * R_GROUND);
  let rho = h * uv.y;
  let r = sqrt(rho * rho + R_GROUND * R_GROUND);
  let d_min = R_TOP - r;
  let d = d_min + uv.x * (rho + h - d_min);
  let mu = clamp(select((h * h - rho * rho - d * d) / (2.0 * r * d), 1.0, d < 1e-4), -1.0, 1.0);
  var od = vec3f(0.0);
  let n = 48.0;
  for (var i = 0.0; i < n; i += 1.0) {
    let t = (i + 0.5) / n * d;
    let ri = sqrt(r * r + t * t + 2.0 * r * mu * t);
    od += medium(max(ri - R_GROUND, 0.0)).ext * d / n;
  }
  textureStore(out_tex, id.xy, vec4f(exp(-od), 1.0));
}

@compute @workgroup_size(8, 8) fn cs_multi(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec2f(textureDimensions(out_tex));
  if (any(vec2f(id.xy) >= dim)) { return; }
  let uv = vec2f(id.xy) / (dim - 1.0);
  let mu_s = uv.x * 2.0 - 1.0;
  let r0 = R_GROUND + 0.01 + uv.y * (R_TOP - R_GROUND - 0.02);
  let sun = vec3f(sqrt(1.0 - mu_s * mu_s), mu_s, 0.0);
  var l2 = vec3f(0.0);
  var fms = vec3f(0.0);
  for (var a = 0; a < 8; a++) {
    for (var b = 0; b < 8; b++) {
      let ct = 1.0 - 2.0 * (f32(a) + 0.5) / 8.0;
      let ph = 2.0 * PI * (f32(b) + 0.5) / 8.0;
      let st = sqrt(1.0 - ct * ct);
      let dir = vec3f(st * cos(ph), ct, st * sin(ph));
      let g = hit_sphere(r0, ct, R_GROUND);
      let d = select(hit_sphere(r0, ct, R_TOP), g, g > 0.0);
      var tr = vec3f(1.0);
      for (var i = 0.0; i < 20.0; i += 1.0) {
        let dt = d / 20.0;
        let p = vec3f(0.0, r0, 0.0) + dir * (i + 0.5) * dt;
        let r = length(p);
        let m = medium(max(r - R_GROUND, 0.0));
        let st2 = exp(-m.ext * dt);
        let scat = m.rayleigh + m.mie;
        let vis = sun_vis(r, dot(p, sun) / r);
        let s = vis * scat / (4.0 * PI);
        l2 += tr * (s - s * st2) / m.ext;
        fms += tr * (scat - scat * st2) / m.ext;
        tr *= st2;
      }
      if (g > 0.0) {
        let p = vec3f(0.0, r0, 0.0) + dir * d;
        let mu = dot(normalize(p), sun);
        l2 += tr * trans(R_GROUND, mu) * max(mu, 0.0) * 0.3 / PI;
      }
    }
  }
  l2 /= 64.0;
  fms /= 64.0;
  textureStore(out_tex, id.xy, vec4f(l2 / (1.0 - fms), 1.0));
}

@compute @workgroup_size(8, 8) fn cs_sky(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec2f(textureDimensions(out_tex));
  if (any(vec2f(id.xy) >= dim)) { return; }
  let uv = vec2f(id.xy) / (dim - 1.0);
  let v = uv.y * 2.0 - 1.0;
  let lat = sign(v) * v * v * PI * 0.5;
  let lon = uv.x * PI;
  let sun_mu = atmo.sun.y;
  let sun = vec3f(sqrt(max(1.0 - sun_mu * sun_mu, 0.0)), sun_mu, 0.0);
  let dir = vec3f(cos(lat) * cos(lon), sin(lat), cos(lat) * sin(lon));

  let r0 = R_GROUND + max(atmo.night.w, 0.05);
  let g = hit_sphere(r0, dir.y, R_GROUND);
  let d = select(hit_sphere(r0, dir.y, R_TOP), g, g > 0.0);
  let c = dot(dir, sun);
  let ph_r = 3.0 / (16.0 * PI) * (1.0 + c * c);
  let gg = 0.80;
  let ph_m = 3.0 / (8.0 * PI) * (1.0 - gg * gg) * (1.0 + c * c) / ((2.0 + gg * gg) * pow(1.0 + gg * gg - 2.0 * gg * c, 1.5));
  var tr = vec3f(1.0);
  var l = vec3f(0.0);
  var t_prev = 0.0;
  let n = 32.0;
  for (var i = 0.0; i < n; i += 1.0) {
    let f = (i + 1.0) / n;
    let t1 = f * f * d;
    let t = mix(t_prev, t1, 0.4);
    let dt = t1 - t_prev;
    t_prev = t1;
    let p = vec3f(0.0, r0, 0.0) + dir * t;
    let r = length(p);
    let h = max(r - R_GROUND, 0.0);
    let m = medium(h);
    let mu = dot(p, sun) / r;
    let vis = sun_vis(r, mu);
    let ms = textureSampleLevel(t_multi, samp, vec2f(mu * 0.5 + 0.5, h / (R_TOP - R_GROUND)), 0.0).rgb;
    let s = m.rayleigh * (ph_r * vis + ms) + m.mie * (ph_m * vis + ms);
    let st = exp(-m.ext * dt);
    l += tr * (s - s * st) / m.ext;
    tr *= st;
  }
  l *= atmo.sun.w;
  // The sky of a film rather than of a planet: lighter and purer.
  l = max(mix(vec3f(dot(l, vec3f(0.2126, 0.7152, 0.0722))), l, 1.26), vec3f(0.0)) * vec3f(1.10, 1.38, 1.55);
  // By day it is painted: milk at the foot, turquoise, and azure overhead.
  let e = sqrt(max(dir.y, 0.0));
  let paint = mix(mix(vec3f(0.500, 0.780, 0.860), vec3f(0.075, 0.385, 0.660), smoothstep(0.02, 0.44, e)), vec3f(0.010, 0.165, 0.470), smoothstep(0.34, 0.95, e));
  l = mix(l, paint * 0.26 * dot(atmo.light_col.rgb, vec3f(0.2126, 0.7152, 0.0722)) * (1.0 + 0.30 * smoothstep(0.55, 1.0, c)), 0.90 * smoothstep(0.08, 0.34, sun_mu));
  let up = max(dir.y, 0.0);
  // Night is blue, not black: teal along the hills, indigo overhead.
  l += atmo.night.r * mix(vec3f(0.0058, 0.0480, 0.1080), vec3f(0.0046, 0.0066, 0.0290), smoothstep(0.05, 0.80, sqrt(up)));
  textureStore(out_tex, id.xy, vec4f(l, 1.0));
}

fn sky(dir: vec3f) -> vec3f {
  let lat = asin(clamp(dir.y, -1.0, 1.0));
  let s = normalize(atmo.sun.xz + vec2f(1e-5, 0.0));
  let d = dir.xz / max(length(dir.xz), 1e-5);
  let uv = vec2f(acos(clamp(dot(s, d), -1.0, 1.0)) / PI, 0.5 + 0.5 * sign(lat) * sqrt(abs(lat) / (PI * 0.5)));
  return textureSampleLevel(t_sky, samp, uv, 0.0).rgb;
}

// Projects the sky and a bounce off the ground into nine SH coefficients.
@compute @workgroup_size(1) fn cs_env() {
  var c: array<vec3f, 9>;
  let n = 256.0;
  let ground = vec3f(0.115, 0.125, 0.065);
  let up_light = atmo.light_col.rgb * max(atmo.light.y, 0.0) + sky(vec3f(0.0, 1.0, 0.0)) * PI;
  for (var i = 0.0; i < n; i += 1.0) {
    let y = 1.0 - 2.0 * (i + 0.5) / n;
    let a = i * 2.39996323;
    let s = sqrt(1.0 - y * y);
    let d = vec3f(cos(a) * s, y, sin(a) * s);
    var l = ground * up_light / PI;
    if (d.y > 0.0) {
      l = min(sky(d), vec3f(40.0));
      // White paint has to stay white under a blue sky.
      l = mix(l, dot(l, vec3f(0.2126, 0.7152, 0.0722)) * vec3f(0.88, 1.00, 1.16), 0.6);
    }
    // Eyes get used to the dark. This fills shade at night and leaves the sky itself black.
    l += atmo.night.r * vec3f(0.0200, 0.0520, 0.1050) * (0.8 + 0.2 * d.y);
    l = mix(l, atmo.indoor.rgb * (0.8 + 0.4 * d.y), atmo.indoor.w);
    c[0] += l;
    c[1] += l * d.y;
    c[2] += l * d.z;
    c[3] += l * d.x;
    c[4] += l * d.x * d.y;
    c[5] += l * d.y * d.z;
    c[6] += l * (3.0 * d.z * d.z - 1.0);
    c[7] += l * d.x * d.z;
    c[8] += l * (d.x * d.x - d.y * d.y);
  }
  let k = 4.0 * PI / n;
  let a0 = PI * 0.282095 * 0.282095 * k;
  let a1 = 2.0 * PI / 3.0 * 0.488603 * 0.488603 * k;
  let a2 = PI / 4.0 * k;
  env.sh[0] = vec4f(c[0] * a0, 0.0);
  env.sh[1] = vec4f(c[1] * a1, 0.0);
  env.sh[2] = vec4f(c[2] * a1, 0.0);
  env.sh[3] = vec4f(c[3] * a1, 0.0);
  env.sh[4] = vec4f(c[4] * a2 * 1.092548 * 1.092548, 0.0);
  env.sh[5] = vec4f(c[5] * a2 * 1.092548 * 1.092548, 0.0);
  env.sh[6] = vec4f(c[6] * a2 * 0.315392 * 0.315392, 0.0);
  env.sh[7] = vec4f(c[7] * a2 * 1.092548 * 1.092548, 0.0);
  env.sh[8] = vec4f(c[8] * a2 * 0.546274 * 0.546274, 0.0);
}
