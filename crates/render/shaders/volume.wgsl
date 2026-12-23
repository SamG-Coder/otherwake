// Light shafts: marches the shadow map through the air at half resolution.

struct Light { pos: vec4f, col: vec4f };
@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var shadow_map: texture_depth_2d_array;
@group(1) @binding(2) var samp_cmp: sampler_comparison;
@group(1) @binding(3) var<storage, read> lights: array<Light>;

@fragment fn fs(v: Full) -> @location(0) vec4f {
  let d = textureLoad(g_depth, vec2i(v.uv * frame.size.xy), 0);
  let ray = ray_dir(v.uv);
  let rl = length(ray);
  let dir = ray / rl;
  let indoor = frame.ambient.w > 0.5;
  let far = select(260.0, 70.0, indoor);
  let dist = min(select(view_z(max(d, 1e-6)) * rl, far, d <= 0.0), far);
  let l = frame.light_dir.xyz;
  var sum = 0.0;
  // Indoors only the piece of the ray inside the beam counts.
  var t0 = 0.0;
  var t1 = dist;
  if (indoor && lum(frame.light_col.rgb) > 1e-3) {
    let q0 = through(frame.cam.xyz);
    let q1 = through(frame.cam.xyz + dir) - q0;
    let a = max(dot(q1.xy, q1.xy), 1e-7);
    let b = dot(q0.xy, q1.xy);
    let h = b * b - a * (dot(q0.xy, q0.xy) - 0.9);
    let s = sqrt(max(h, 0.0));
    t0 = clamp((-b - s) / a, 0.0, dist);
    t1 = clamp((-b + s) / a, 0.0, dist);
    if (q1.z < -1e-5) { t1 = min(t1, max(-q0.z / q1.z, t0)); } else if (q1.z > 1e-5) { t0 = max(t0, min(-q0.z / q1.z, t1)); }
    if (h <= 0.0) { t1 = t0; }
  }
  if (lum(frame.light_col.rgb) > 1e-3 && frame.fog.w > 0.0 && t1 > t0) {
    let n = 22.0;
    let noise = ign(v.pos.xy);
    var last = t0;
    for (var i = 0.0; i < n; i += 1.0) {
      let f = (i + noise) / n;
      let t = select(f * f * dist, mix(t0, t1, f), indoor);
      let dt = max(t - last, 0.0);
      last = t;
      let p = frame.cam.xyz + dir * t;
      var c = 0;
      let z = t / rl;
      if (z > frame.shadow_far.x) { c = 1; }
      if (z > frame.shadow_far.y) { c = 2; }
      if (z > frame.shadow_far.z) { c = 3; }
      let s = frame.shadow_mat[c] * vec4f(p, 1.0);
      let uv = vec2f(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
      var vis = 1.0;
      if (all(uv > vec2f(0.0)) && all(uv < vec2f(1.0)) && z < frame.shadow_far.w) {
        vis = textureSampleCompareLevel(shadow_map, samp_cmp, uv, c, s.z);
      }
      if (indoor) { vis *= opening(through(p)); }
      let hz = exp(-max(p.y - frame.fog.z, 0.0) * frame.fog.y * 0.7);
      let mist = 0.65 + 0.7 * textureSampleLevel(noise_tex, samp, (p.xz + p.yy * 0.7) / 53.0 + frame.cam.w * 0.004, 0.0).r;
      sum += vis * hz * mist * dt;
    }
  }
  let c = dot(dir, l);
  let g = select(0.62, 0.35, indoor);
  let ph = (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5)) + 0.02;
  // Scattering per metre follows the density of the haze.
  var col = frame.light_col.rgb * sum * ph * frame.fog.w * (0.0004 + frame.fog.x) * select(1.0, select(8.0, 1.3, frame.dial.z > 0.5), indoor);

  // Night mist, thick near the ground: what moves far off stands out against it.
  let night = frame.sun_dir.w;
  if (!indoor && night > 0.01) {
    let k = clamp(dir.y / 7.0, -0.02, 1.0);
    let depth = select((1.0 - exp(-k * dist)) / k, dist, abs(k) < 1e-4);
    let veil = 1.0 - exp(-max(depth - 5.0, 0.0) * 0.013);
    col += irradiance(vec3f(0.0, 1.0, 0.0)) / PI * veil * night * 0.26;
  }

  // Halo around each lamp: closed-form scattering for a point light in even fog.
  let count = i32(frame.tiles.z);
  for (var i = 0; i < count; i++) {
    let li = lights[i];
    let q = li.pos.xyz - frame.cam.xyz;
    let b = dot(q, dir);
    let h2 = max(dot(q, q) - b * b, 0.0);
    let rad = li.pos.w;
    if (h2 > rad * rad || b < -rad || b - rad > dist) { continue; }
    let h = sqrt(h2 + 0.02 + li.col.w * li.col.w);
    let a0 = atan(-b / h);
    let a1 = atan((dist - b) / h);
    let win = sq(sat(1.0 - h2 / (rad * rad)));
    col += li.col.rgb * (a1 - a0) / h * win * select(0.0011, 0.0013, indoor);
  }
  return vec4f(col, 1.0);
}

@group(2) @binding(0) var vol_in: texture_2d<f32>;
@fragment fn fs_apply(v: Full) -> @location(0) vec4f {
  // Four taps in a rotated square hide the half-resolution grid; TAA does the rest.
  let o = 0.75 / vec2f(textureDimensions(vol_in));
  let a = ign(v.pos.xy) * TAU;
  let r = vec2f(cos(a), sin(a));
  var c = vec3f(0.0);
  for (var i = 0; i < 4; i++) {
    let q = select(select(select(vec2f(r.y, -r.x), -r, i == 2), vec2f(-r.y, r.x), i == 1), r, i == 0);
    c += textureSampleLevel(vol_in, samp_clamp, v.uv + q * o, 0.0).rgb;
  }
  return vec4f(c * 0.25, 0.0);
}
