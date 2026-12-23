// What is behind everything: sun, stars, and the ringed neighbour that tells you at
// a glance that this is not Earth.

const PLANET_DIR: vec3f = vec3f(0.2885, 0.3300, -0.8988);
const PLANET_R: f32 = 0.150;   // angular radius, radians
const RING_N: vec3f = vec3f(0.36, 0.86, 0.36);

fn stars(dir: vec3f) -> vec3f {
  let a = abs(dir);
  var uv: vec2f;
  var f: f32;
  if (a.x > a.y && a.x > a.z) { uv = dir.yz / a.x; f = select(1.0, 2.0, dir.x > 0.0); }
  else if (a.y > a.z) { uv = dir.xz / a.y; f = select(3.0, 4.0, dir.y > 0.0); }
  else { uv = dir.xy / a.z; f = select(5.0, 6.0, dir.z > 0.0); }
  var c = vec3f(0.0);
  for (var k = 0.0; k < 2.0; k += 1.0) {
    let g = uv * (70.0 + 90.0 * k);
    let i = floor(g);
    let h = hash22(i + f * 37.0 + k * 91.0);
    let h2 = hash12(i * 1.7 + f * 11.0 + k * 3.0);
    let d = length(fract(g) - 0.2 - h * 0.6);
    let m = pow(h2, 14.0 - 4.0 * k);
    let tw = 0.75 + 0.25 * sin(frame.cam.w * (2.0 + h.x * 4.0) + h.y * 40.0);
    c += mix(vec3f(1.0, 0.78, 0.60), vec3f(0.65, 0.78, 1.0), h.x) * m * tw * smoothstep(0.11, 0.0, d);
  }
  // A band of unresolved stars.
  let band = exp(-sq(dot(dir, normalize(vec3f(0.55, 0.35, 0.75))) * 3.4));
  let n = textureSampleLevel(noise_tex, samp, dir.xz * 0.45 + dir.y * 0.21, 0.0);
  c += vec3f(0.55, 0.60, 0.95) * band * smoothstep(0.38, 0.85, n.r * 0.6 + n.b * 0.4) * 0.05;
  return c;
}

struct Body { col: vec3f, a: f32 };
fn planet(dir: vec3f) -> Body {
  let c = normalize(PLANET_DIR);
  let sun = frame.sun_dir.xyz;
  let ca = dot(dir, c);
  if (ca < 0.86) { return Body(vec3f(0.0), 0.0); }
  // Unit sphere seen from far away.
  let s = 1.0 / PLANET_R;
  let t = dir / ca - c;
  let r2 = dot(t, t) * s * s;
  var col = vec3f(0.0);
  var a = 0.0;
  let rn = normalize(RING_N);
  let q = t * s;                      // point on the plane facing us, planet radii
  if (r2 < 1.0) {
    let n = normalize(q - c * sqrt(1.0 - r2));
    let lat = dot(n, rn);
    let w = textureSampleLevel(noise_tex, samp, vec2f(lat * 1.3, atan2(n.x, n.z) * 0.12 + 0.2), 0.0);
    // Bands of four paints with wavering edges.
    let band = 0.5 + 0.5 * sin(lat * 19.0 + (w.r - 0.5) * 5.0);
    var base = mix(vec3f(0.520, 0.270, 0.350), vec3f(0.800, 0.500, 0.430), smoothstep(0.20, 0.27, band));
    base = mix(base, vec3f(0.930, 0.710, 0.530), smoothstep(0.48, 0.55, band + (w.g - 0.5) * 0.3));
    base = mix(base, vec3f(0.990, 0.900, 0.740), smoothstep(0.78, 0.84, band));
    // Ring shadow across the globe.
    let k = dot(n, rn) / min(dot(sun, rn), -0.05);
    let rs = length(n - sun * k);
    let sh = 1.0 - 0.6 * smoothstep(1.35, 1.45, rs) * smoothstep(2.35, 2.2, rs) * step(0.0, -k);
    let day = dot(n, sun);
    let lit = smoothstep(-0.03, 0.05, day) * (0.72 + 0.28 * smoothstep(0.30, 0.36, day)) * sh;
    col = mix(base * vec3f(0.060, 0.075, 0.190), base, lit);
    a = smoothstep(1.0, 0.985, r2);
  }
  // Rings: intersect the view ray with the ring plane.
  let k = -dot(q, rn) / dot(c, rn);
  let hit = q + c * k;
  let rr = length(hit);
  if (rr > 1.35 && rr < 2.35) {
    let front = k < 0.0 || r2 >= 1.0;
    let g = textureSampleLevel(noise_tex, samp, vec2f(rr * 1.9, 0.37), 0.0).r;
    var d = smoothstep(1.35, 1.42, rr) * smoothstep(2.35, 2.28, rr) * (0.35 + 0.9 * g);
    d *= 1.0 - 0.85 * smoothstep(0.03, 0.0, abs(rr - 1.95));
    // The globe's shadow on the rings.
    let along = dot(hit, sun);
    let off = length(hit - sun * along);
    let lit = select(1.0, smoothstep(0.92, 1.06, off), along < 0.0);
    if (front) {
      let ra = sat(d * 0.75);
      col = mix(col, mix(vec3f(0.92, 0.78, 0.66), vec3f(0.62, 0.50, 0.62), smoothstep(0.45, 0.55, g)) * mix(0.10, 0.95, lit), ra);
      a = max(a, ra);
    }
  }
  return Body(col, a);
}

fn sky_full(dir: vec3f) -> vec3f {
  let base = sky(dir);
  let night = frame.sun_dir.w;
  let tr = transmittance(0.1, max(dir.y, 0.0));
  let above = smoothstep(-0.02, 0.05, dir.y);
  let pl = planet(dir);
  var space = vec3f(0.0);
  if (night > 0.01) { space += stars(dir) * night * 0.55; }
  // Moon: small, bright, cratered.
  let md = dot(dir, frame.moon_dir.xyz);
  let mr = 0.022;
  if (md > cos(mr)) {
    let t = (dir - frame.moon_dir.xyz * md) / mr;
    let k = textureSampleLevel(noise_tex, samp, t.xy * 0.35 + 0.5, 0.0);
    space = vec3f(0.85, 0.90, 1.0) * (0.55 + 0.7 * k.g) * 2.2 * (0.15 + night);
  }
  space += vec3f(0.45, 0.55, 0.85) * pow(sat(md), 220.0) * 0.10 * night;
  var c = base + space * tr * above * (1.0 - pl.a);
  // By day it is a pale disc in the blue, after dark it is the biggest lamp there is.
  let veil = mix(base, pl.col * on_screen() * vec3f(0.98, 0.98, 1.0), mix(0.62, 0.96, night));
  c = mix(c, veil, pl.a * above);
  // Sun disc and corona.
  let sd = dot(dir, frame.sun_dir.xyz);
  let disc = smoothstep(0.99994, 0.99997, sd) * 900.0 + pow(sat(sd), 1800.0) * 14.0 + pow(sat(sd), 90.0) * 0.55;
  c += tr * disc * above * (1.0 - pl.a) * (1.0 - night);
  return c;
}
