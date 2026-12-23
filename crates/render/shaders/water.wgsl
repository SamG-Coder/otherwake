// The lake and river: refraction, absorption, screen-space reflections and foam.

@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var scene: texture_2d<f32>;
@group(1) @binding(2) var shadow_map: texture_depth_2d_array;
@group(1) @binding(3) var samp_cmp: sampler_comparison;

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
