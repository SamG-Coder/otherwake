// The lake and river: refraction, absorption, screen-space reflections and foam.

@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var scene: texture_2d<f32>;
@group(1) @binding(2) var shadow_map: texture_depth_2d_array;
@group(1) @binding(3) var samp_cmp: sampler_comparison;
@group(1) @binding(4) var g_normal: texture_2d<f32>;
@group(1) @binding(5) var g_mat: texture_2d<f32>;

struct VOut { @builtin(position) pos: vec4f, @location(0) w: vec3f };
@vertex fn vs(@builtin(vertex_index) i: u32) -> VOut {
  // One quad over the lake and the river valley; land hides the rest.
  let lo = vec2f(-190.0, -720.0);
  let hi = vec2f(660.0, 320.0);
  var c = array<vec2f, 6>(vec2f(0.0, 0.0), vec2f(0.0, 1.0), vec2f(1.0, 1.0), vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(1.0, 0.0));
  let p = mix(lo, hi, c[i]);
  let w = vec3f(p.x, 0.0, p.y);
  return VOut(frame.view_proj * vec4f(w, 1.0), w);
}

fn ripple(p: vec2f, t: f32) -> vec2f {
  // Slopes from drifting noise layers at several scales.
  var s = vec2f(0.0);
  let e = 1.0 / 512.0;
  let layers = array<vec4f, 4>(
    vec4f(17.0, 0.55, 0.6, 1.1), vec4f(6.3, 0.75, -0.7, 0.9), vec4f(2.2, 0.55, 1.0, -0.6), vec4f(0.85, 0.35, -0.5, -1.2));
  for (var i = 0; i < 4; i++) {
    let l = layers[i];
    let q = p / (l.x * 4.0) + vec2f(l.z, l.w) * t * 0.011 / sqrt(l.x * 0.3);
    let c = textureSampleLevel(noise_tex, samp, q, 0.0).g;
    let dx = textureSampleLevel(noise_tex, samp, q + vec2f(e, 0.0), 0.0).g - c;
    let dy = textureSampleLevel(noise_tex, samp, q + vec2f(0.0, e), 0.0).g - c;
    s += vec2f(dx, dy) * l.y;
  }
  return s;
}

fn reflect_ssr(pos: vec3f, dir: vec3f, px: vec2f) -> vec4f {
  let noise = ign(px);
  var t = 0.4;
  var prev = 0.0;
  let n = 34;
  for (var i = 0; i < n; i++) {
    let p = pos + dir * (t * (0.85 + 0.3 * noise));
    let c = frame.view_proj * vec4f(p, 1.0);
    if (c.w <= 0.0) { return vec4f(0.0); }
    let uv = clip_uv(c);
    if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return vec4f(0.0); }
    let dep = textureLoad(g_depth, vec2i(uv * frame.size.xy), 0);
    let z = view_z(max(dep, 1e-6));
    if (dep > 0.0 && c.w > z && c.w - z < t * 0.35 + 0.8) {
      // Refine between the last two steps.
      var a = prev;
      var b = t;
      for (var k = 0; k < 5; k++) {
        let m = (a + b) * 0.5;
        let cc = frame.view_proj * vec4f(pos + dir * m, 1.0);
        let zz = view_z(max(textureLoad(g_depth, vec2i(clip_uv(cc) * frame.size.xy), 0), 1e-6));
        if (cc.w > zz) { b = m; } else { a = m; }
      }
      let fuv = clip_uv(frame.view_proj * vec4f(pos + dir * b, 1.0));
      let edge = smoothstep(0.0, 0.08, fuv.x) * smoothstep(1.0, 0.92, fuv.x) * smoothstep(0.0, 0.10, fuv.y);
      return vec4f(textureSampleLevel(scene, samp_clamp, fuv, 0.0).rgb, edge);
    }
    prev = t;
    t *= 1.21;
  }
  return vec4f(0.0);
}

@fragment fn fs(v: VOut) -> @location(0) vec4f {
  let uv = v.pos.xy * frame.size.zw;
  let vv = frame.cam.xyz - v.w;
  let dist = length(vv);
  let view = vv / dist;
  let t = frame.cam.w;
  let gust_k = gust(v.w.xz, t);
  let amp = (0.55 + gust_k * 1.1) * mix(1.0, 0.30, smoothstep(30.0, 420.0, dist));
  let sl = ripple(v.w.xz, t) * 5.2 * amp;
  var n = normalize(vec3f(-sl.x, 1.0, -sl.y));

  // Refraction: bend the lookup by the ripples, but never sample above water.
  let zs = view_z(v.pos.z);
  let d0 = view_z(max(textureLoad(g_depth, vec2i(v.pos.xy), 0), 1e-6));
  let thick0 = max(d0 - zs, 0.0);
  var ruv = uv + n.xz * vec2f(0.35, 0.5) * sat(thick0 * 0.6) / max(dist * 0.35, 1.0) * 0.55;
  ruv = clamp(ruv, vec2f(0.001), vec2f(0.999));
  var d1 = view_z(max(textureLoad(g_depth, vec2i(ruv * frame.size.xy), 0), 1e-6));
  if (d1 < zs) { ruv = uv; d1 = d0; }
  let thick = max(d1 - zs, 0.0);
  let floor_pos = frame.cam.xyz + ray_dir(ruv) * d1;
  let deep = max(-floor_pos.y, 0.0);
  var under = textureSampleLevel(scene, samp_clamp, ruv, 0.0).rgb;

  // Light is absorbed on the way down and back; what is left is blue-green.
  let path = min(thick, 60.0) + deep;
  let tr = exp(-path * vec3f(0.52, 0.17, 0.125));
  let sh = sun_shadow(v.w, vec3f(0.0, 1.0, 0.0), v.pos.xy, 8.0) * cloud_shadow(v.w);
  let e = frame.light_col.rgb * 0.52 * (0.35 + 0.65 * sh) + irradiance(vec3f(0.0, 1.0, 0.0));
  // Caustics on the shallow bed.
  let cp = floor_pos.xz + frame.light_dir.xz * deep;
  let c1 = textureSampleLevel(noise_tex, samp, cp / 7.0 + t * 0.012, 0.0).b;
  let c2 = textureSampleLevel(noise_tex, samp, cp / 6.1 - t * 0.010 + 0.4, 0.0).b;
  let caust = pow(1.0 - abs(c1 - c2) * 3.2, 5.0);
  under *= 1.0 + sat(caust) * 1.3 * sh * smoothstep(0.05, 0.6, deep) * smoothstep(5.0, 1.0, deep);
  // Three washes of blue by depth, with a clean edge between them.
  let wob = (textureSampleLevel(noise_tex, samp, v.w.xz / 41.0 + t * 0.002, 0.0).g - 0.5) * 1.6;
  let dd = deep + wob * smoothstep(0.2, 1.4, deep);
  var paint = mix(vec3f(0.250, 0.660, 0.640), vec3f(0.070, 0.385, 0.560), smoothstep(0.85, 1.05, dd));
  paint = mix(paint, vec3f(0.022, 0.205, 0.430), smoothstep(2.6, 3.1, dd));
  // Strokes of light and dark lie on it.
  let su = vec2f(v.w.x * 0.8 + v.w.z * 0.6, v.w.z * 0.8 - v.w.x * 0.6) / vec2f(30.0, 15.0);
  let st = textureSampleLevel(noise_tex, samp, su + vec2f(t * 0.004, t * 0.010), 0.0).g * 0.6
    + textureSampleLevel(noise_tex, samp, su * 2.3 - vec2f(t * 0.006, -t * 0.013), 0.0).b * 0.4;
  let far = smoothstep(260.0, 40.0, dist);
  paint = mix(paint, paint * 1.45 + 0.035, smoothstep(0.585, 0.605, st) * far * 0.75);
  paint = mix(paint, paint * 0.80, smoothstep(0.405, 0.390, st) * far * 0.6);
  var col = mix(under * mix(vec3f(1.0), tr, 0.5), paint * e / PI, smoothstep(0.02, 1.1, deep + thick * 0.10) * 0.90);

  let nv = sat(dot(n, view));
  let fr = min(0.02 + 0.98 * pow(1.0 - nv, 5.0), 0.36);
  var r = reflect(-view, n);
  r.y = abs(r.y) + 0.004;
  r = normalize(r);
  let ssr = reflect_ssr(v.w + vec3f(0.0, 0.02, 0.0), r, v.pos.xy);
  var refl = clouds(sky(r), r);
  refl = mix(refl, ssr.rgb, ssr.a);
  col = mix(col, refl, fr);
  // The sun on it: hard sparks, not a sheen.
  let spark = dot(n, normalize(frame.light_dir.xyz + view));
  col += frame.light_col.rgb * 0.75 * smoothstep(0.99955, 0.99975, spark) * sh;

  // Foam where the water thins out against the shore.
  let wave = 0.5 + 0.5 * sin(t * 0.9 + textureSampleLevel(noise_tex, samp, v.w.xz / 23.0, 0.0).r * 14.0);
  let fn1 = textureSampleLevel(noise_tex, samp, v.w.xz / 3.1 + t * 0.008, 0.0).b;
  let fn2 = textureSampleLevel(noise_tex, samp, v.w.xz / 1.3 - t * 0.006, 0.0).b;
  let lap = 0.10 + 0.13 * wave;
  // A solid lip, and a second line running in behind it.
  let q = deep + (fn1 - 0.5) * 0.14 + (fn2 - 0.5) * 0.05;
  // On a flat bank it would be a white slab: further out it is only a lace.
  let lace = smoothstep(0.03, -0.03, (q - 0.055) * 1.7 + abs(fn1 - 0.5) * 0.9 - abs(fn2 - 0.5) * 0.9 - 0.02);
  let lip = smoothstep(lap + 0.015, lap - 0.015, q) * lace;
  let line = smoothstep(0.035, 0.015, abs(q - lap - 0.17 - 0.05 * wave)) * smoothstep(0.42, 0.50, fn2);
  col = mix(col, e / PI * vec3f(0.92, 0.98, 1.0), max(lip, line * 0.8) * smoothstep(0.0, 0.03, deep) * 0.90);
  col = apply_fog(col, v.w);
  // Fade the last centimetres so the shoreline has no hard cut.
  return vec4f(mix(textureSampleLevel(scene, samp_clamp, uv, 0.0).rgb, col, smoothstep(0.0, 0.06, thick0)), 1.0);
}

// ---- A street in the rain, and a floor like a black mirror ----------------------

// What a floor shows: like `reflect_ssr`, but from right under the soles.
fn mirror(pos: vec3f, dir: vec3f, px: vec2f) -> vec4f {
  let noise = ign(px);
  var t = 0.03;
  var prev = 0.0;
  for (var i = 0; i < 46; i++) {
    let p = pos + dir * (t * (0.90 + 0.2 * noise));
    let c = frame.view_proj * vec4f(p, 1.0);
    if (c.w <= 0.0) { return vec4f(0.0); }
    let uv = clip_uv(c);
    if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return vec4f(0.0); }
    let dep = textureLoad(g_depth, vec2i(uv * frame.size.xy), 0);
    let z = view_z(max(dep, 1e-6));
    if (dep > 0.0 && c.w > z + 0.004 && c.w - z < t * 0.28 + 0.12) {
      var a = prev;
      var b = t;
      for (var k = 0; k < 5; k++) {
        let m = (a + b) * 0.5;
        let cc = frame.view_proj * vec4f(pos + dir * m, 1.0);
        let zz = view_z(max(textureLoad(g_depth, vec2i(clip_uv(cc) * frame.size.xy), 0), 1e-6));
        if (cc.w > zz) { b = m; } else { a = m; }
      }
      let fuv = clip_uv(frame.view_proj * vec4f(pos + dir * b, 1.0));
      let edge = smoothstep(0.0, 0.06, fuv.x) * smoothstep(1.0, 0.94, fuv.x) * smoothstep(0.0, 0.08, fuv.y);
      return vec4f(textureSampleLevel(scene, samp_clamp, fuv, 0.0).rgb, edge);
    }
    prev = t;
    t *= 1.19;
  }
  return vec4f(0.0);
}

// Rings where drops fall: which way the surface leans, and the drawn line itself.
fn rings(p: vec2f, t: f32, cell: f32) -> vec3f {
  let id = floor(p / cell);
  var s = vec3f(0.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = id + vec2f(f32(i), f32(j));
      let h = hash22(c + 3.7);
      let tt = t / (0.55 + 0.5 * h.x) + h.y * 7.0;
      let k = fract(tt);
      let q = hash22(c * 1.7 + floor(tt) * 13.1);
      let d = p - (c + 0.15 + 0.7 * q) * cell;
      let l = length(d);
      let r = sqrt(k) * cell * 0.62;
      let w = 0.005 + 0.012 * k;
      let line = smoothstep(w, 0.0, abs(l - r)) * (1.0 - k) * (1.0 - k);
      s += vec3f(d / max(l, 1e-3) * line, line);
    }
  }
  return s;
}

@fragment fn fs_wet(v: Full) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let d = textureLoad(g_depth, px, 0);
  if (d <= 0.0) { discard; }
  let pos = world_pos(v.uv, d);
  let still = frame.wind.w > 1.5;
  let step = min(abs(pos.y), select(abs(pos.y - 0.14), 9.0, still));
  if (step > 0.012 || oct_dec(textureLoad(g_normal, px, 0).xy).y < 0.9 || textureLoad(g_mat, px, 0).a > 0.018) { discard; }
  let under = textureLoad(scene, px, 0).rgb;
  let vv = frame.cam.xyz - pos;
  let dist = length(vv);
  let view = vv / dist;
  let t = frame.cam.w;
  var n = vec3f(0.0, 1.0, 0.0);
  var line = 0.0;
  var pool = 1.0;
  if (still) {
    // Each step sends one slow ring over it.
    let q = pos.xz - frame.hero.xz;
    let r = length(q);
    let w = sin(r * 9.0 - t * 5.0) * smoothstep(3.2, 0.2, r);
    n = normalize(vec3f(q.x / max(r, 0.05) * w * 0.012, 1.0, q.y / max(r, 0.05) * w * 0.012));
  } else {
    let a = textureSampleLevel(noise_tex, samp, pos.xz / 19.0, 0.0).r;
    let b = textureSampleLevel(noise_tex, samp, pos.xz / 5.3 + 0.4, 0.0).g;
    pool = smoothstep(0.500, 0.525, a * 0.72 + b * 0.28);
    let near = smoothstep(26.0, 9.0, dist);
    let r1 = rings(pos.xz, t, 0.42) + rings(pos.xz + 7.3, t * 1.13, 0.29);
    line = r1.z * near * frame.light_dir.w;
    // Asphalt is rough: what it shows is drawn out towards us. Pools are flat but for the rings.
    let h = hash22(v.pos.xy + 0.61803 * (frame.jitter.z % 64.0)) - 0.5;
    let away = normalize(vec2f(view.x, view.z) + 1e-4);
    let rough = away * h.x * 0.17 + vec2f(-away.y, away.x) * h.y * 0.030;
    n = normalize(vec3f(r1.x * 0.22 * near, 1.0, r1.y * 0.22 * near) + vec3f(rough.x, 0.0, rough.y) * mix(1.0, 0.05, pool));
  }
  let nv = sat(dot(n, view));
  var r = reflect(-view, n);
  r.y = abs(r.y) + 0.002;
  r = normalize(r);
  let hit = mirror(pos + vec3f(0.0, 0.004, 0.0), r, v.pos.xy);
  // Drawn water shows more than real water would.
  let fr = mix(0.10, 0.92, pow(1.0 - nv, 2.2)) * select(mix(0.42, 1.0, pool), 0.62, still);
  // Beyond the picture there is only haze.
  let haze = frame.fog_col.rgb * select(1.6, 1.0, still);
  let refl = mix(haze, hit.rgb, hit.a);
  var col = under * mix(1.0, select(0.55, 0.35, still), pool * 0.8) * (1.0 - fr) + refl * fr;
  col += (frame.ambient.rgb * 0.9 + refl * 0.7) * line * mix(0.35, 1.0, pool);
  return vec4f(mix(col, under, smoothstep(60.0, 110.0, dist)), 1.0);
}

// Rain hangs on five cylinders round the lens, each a curtain of short strokes, and it carries the
// light of whatever is behind it.
@fragment fn fs_rain(v: Full) -> @location(0) vec4f {
  let z = view_z(max(textureLoad(g_depth, vec2i(v.uv * frame.size.xy), 0), 1e-6));
  let dir = normalize(ray_dir(v.uv));
  let t = frame.cam.w;
  let az = atan2(dir.x, dir.z) / TAU + 0.5;
  let level = max(length(dir.xz), 0.05);
  var a = 0.0;
  for (var i = 0; i < 5; i++) {
    let f = f32(i);
    let r = 1.3 * pow(1.85, f);
    let depth = r / level * dot(dir, frame.cam_fwd.xyz);
    if (depth > z || depth < 0.1) { continue; }
    let y = frame.cam.y + dir.y / level * r;
    let n = floor(TAU * r / 0.17);
    let u = az * n + y * 0.075 * n / (TAU * r) * 1.0;
    let c = floor(u);
    let h = hash22(vec2f(c, f * 17.0 + 3.0));
    let gap = 1.5 + 1.9 * h.y;
    let yy = (y + t * (8.5 + 3.5 * h.x)) / gap + h.x * 31.0;
    let g = hash22(vec2f(c * 1.3 + floor(yy) * 7.7, f + 0.5));
    if (g.x > frame.light_dir.w * 0.62) { continue; }
    let len = 0.20 + 0.26 * g.y;
    let q = fract(yy) * gap;
    let dot_px = frame.cam_up.w * 2.0 * depth * frame.size.w;
    let w = max(0.0024, dot_px * 0.75);
    let x = (fract(u) - 0.5 - (g.y - 0.5) * 0.5) * TAU * r / n;
    a += smoothstep(w, w * 0.2, abs(x)) * smoothstep(0.0, len * 0.6, q) * smoothstep(len, len * 0.92, q) * min(0.0034 / w, 1.0) * mix(0.75, 0.42, f / 4.0);
  }
  let behind = textureSampleLevel(scene, samp_clamp, clamp(v.uv + vec2f(0.012, -0.05), vec2f(0.0), vec2f(1.0)), 0.0).rgb;
  let c = frame.ambient.rgb * 1.5 + min(behind, vec3f(on_screen() * 0.8)) * 0.55;
  return vec4f(c * a, 0.0);
}
