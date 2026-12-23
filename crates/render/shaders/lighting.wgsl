// Deferred lighting: one fullscreen pass over the G-buffer.

struct Light {
  pos: vec4f,   // xyz, radius of influence
  col: vec4f,   // rgb intensity, source size
};
@group(1) @binding(0) var g_albedo: texture_2d<f32>;
@group(1) @binding(1) var g_normal: texture_2d<f32>;
@group(1) @binding(2) var g_mat: texture_2d<f32>;
@group(1) @binding(3) var g_depth: texture_depth_2d;
@group(1) @binding(4) var shadow_map: texture_depth_2d_array;
@group(1) @binding(5) var samp_cmp: sampler_comparison;
@group(1) @binding(6) var ao_tex: texture_2d<f32>;
@group(1) @binding(7) var<storage, read> lights: array<Light>;
@group(1) @binding(8) var<storage, read> tiles: array<vec2u>;

// Joint bilateral upsample of half-resolution ambient occlusion.
fn upsample_ao(px: vec2i, z: f32) -> f32 {
  let dim = vec2i(textureDimensions(ao_tex)) - 1;
  let h = (vec2f(px) + 0.5) * 0.5 - 0.5;
  let b = vec2i(floor(h));
  let f = fract(h);
  var s = 0.0;
  var w = 0.0;
  for (var j = 0; j < 2; j++) {
    for (var i = 0; i < 2; i++) {
      let t = textureLoad(ao_tex, clamp(b + vec2i(i, j), vec2i(0), dim), 0);
      let bw = select(1.0 - f.x, f.x, i == 1) * select(1.0 - f.y, f.y, j == 1);
      let k = bw / (0.002 + abs(t.g - z) / z) + 1e-5;
      s += t.r * k;
      w += k;
    }
  }
  return s / w;
}

// Short march towards the light through the depth buffer. Grounds grass and
// small details that the shadow map is too coarse for.
fn contact(pos: vec3f, z: f32, px: vec2f) -> f32 {
  if (z > 60.0) { return 1.0; }
  let len = 0.10 + z * 0.018;
  let noise = ign(px + 17.0);
  let n = 10.0;
  for (var i = 0.0; i < n; i += 1.0) {
    let p = pos + frame.light_dir.xyz * len * (i + noise + 0.15) / n;
    let c = frame.view_proj * vec4f(p, 1.0);
    let uv = clip_uv(c);
    if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return 1.0; }
    let d = view_z(textureLoad(g_depth, vec2i(uv * frame.size.xy), 0));
    let dz = c.w - d;
    if (dz > 0.010 + z * 0.0022 && dz < 0.035 + z * 0.012) {
      return mix(0.35, 1.0, smoothstep(40.0, 60.0, z) + 0.45 * i / n);
    }
  }
  return 1.0;
}

fn scan_glow(pos: vec3f) -> vec3f {
  if (frame.scan_col.w <= 0.0) { return vec3f(0.0); }
  let d = distance(pos, frame.scan.xyz);
  let r = frame.scan.w;
  let front = smoothstep(r - 1.2, r, d) * step(d, r);
  let trail = smoothstep(r - 16.0, r, d) * step(d, r);
  // Contour lines every metre plus a fine floor grid.
  let h = abs(fract(pos.y * 1.5) - 0.5) * 2.0;
  let g = abs(fract(pos.xz * 0.5) - 0.5) * 2.0;
  let wy = fwidth(pos.y * 1.5) * 2.5 + 0.02;
  let line = smoothstep(1.0 - wy, 1.0, h);
  let dots = smoothstep(0.90, 0.99, g.x) * smoothstep(0.90, 0.99, g.y);
  return frame.scan_col.rgb * frame.scan_col.w * (front * 2.2 + trail * (line * 0.9 + dots * 1.6 + 0.04));
}

@fragment fn fs(v: Full) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let d = textureLoad(g_depth, px, 0);
  let ray = ray_dir(v.uv);
  if (d <= 0.0) {
    if (frame.ambient.w > 0.5) { return vec4f(frame.fog_col.rgb, 1.0); }
    let dir = normalize(ray);
    return vec4f(clouds(sky_full(dir), dir), 1.0);
  }
  let ga = textureLoad(g_albedo, px, 0);
  let gn = textureLoad(g_normal, px, 0);
  let gm = textureLoad(g_mat, px, 0);
  let z = view_z(d);
  let pos = frame.cam.xyz + ray * z;
  let vdir = -normalize(ray);
  let alb = ga.rgb;
  let n = oct_dec(gn.xy);
  let mdl = u32(gn.w * 3.0 + 0.5);
  let trans = gn.z;
  let rough = gm.r;
  // Grass keeps something else in that place.
  let metal = select(gm.g, 0.0, gm.a > 0.002 && gm.a < 0.01);
  let emis = gm.b * gm.b * 32.0;
  if (gm.a > 0.018) {
    let f = Figure(alb, n, mdl, trans, rough, metal, ga.a, gm.a);
    let c = cel(f, pos, vdir, v.uv, v.pos.xy, z) + shining(alb, emis);
    return vec4f(apply_fog(c, pos) + scan_glow(pos), 1.0);
  }
  let ao = ga.a * upsample_ao(px, z);

  // The world is the painted background behind the figures: the same key light, a softer
  // border, a shade that keeps its colour, and hardly any shine.
  let f0 = mix(vec3f(0.04), alb, metal);
  let nv = max(dot(n, vdir), 1e-3);
  let shiny = max(metal, smoothstep(0.42, 0.25, rough));
  // What burns by itself is not lit by anything else.
  let diff = alb * (1.0 - metal * 0.6) * (1.0 - smoothstep(0.30, 0.90, emis));
  let leaf = mdl == 1u;
  // Blossom keeps its pink in the shade, whatever colour the sky has.
  let bloom = select(0.0, smoothstep(0.97, 0.86, alb.g / max(alb.r, 1e-4)), leaf);
  let skyl = irradiance(normalize(vec3f(n.x * 0.3, 1.0, n.z * 0.3)));
  let dark = max(frame.ambient.w, frame.sun_dir.w);
  let cool = mix(select(vec3f(0.86, 0.95, 1.13), vec3f(0.74, 1.02, 1.00), leaf), vec3f(0.97, 0.98, 1.03), dark);

  // ---- Sun or moon
  let l = frame.light_dir.xyz;
  var lc = frame.light_col.rgb;
  var lit = 0.0;
  var sh = 0.0;
  if (lum(lc) > 1e-4) {
    if (frame.ambient.w < 0.5) { lc *= cloud_shadow(pos); } else { lc *= opening(through(pos)); }
    let nl = dot(n, l);
    if (leaf) {
      // Clumps are balls: light on top, a middle tone, and the shade below.
      let h = nl * 0.5 + 0.5;
      lit = smoothstep(0.36, 0.43, h) * 0.55 + smoothstep(0.60, 0.67, h) * 0.45;
    } else {
      lit = smoothstep(-0.05, 0.22, nl) * (0.90 + 0.10 * sat(nl));
    }
    if (lit > 0.0) {
      sh = sun_shadow(pos + l * select(0.0, 0.35, leaf), n, v.pos.xy, 14.0);
      if (sh > 0.02 && !leaf) { sh *= contact(pos + n * 0.006, z, v.pos.xy); }
      sh = smoothstep(0.28, 0.72, sh);
      lit *= sh;
    }
  }
  // Creases are filled with colour, not with soot.
  let ao3 = mix(vec3f(0.52, 0.52, 0.72), vec3f(1.0), smoothstep(0.10, 0.90, ao));
  // Yellow under a blue sky would go olive. A painter takes orange, then brown.
  let top = max(max(diff.r, diff.g), 1e-3);
  let amber = sat((diff.r - diff.b) / top) * smoothstep(0.0, 0.16, (diff.r - diff.g) / top);
  let own = diff * mix(vec3f(1.0), vec3f(1.30, 0.80, 0.86), amber);
  let under = skyl * 0.90 + lc * select(0.10, 0.15, leaf);
  let shade = own * mix(cool * under, lum(under) * vec3f(1.78, 1.06, 1.00), bloom * (0.90 - 0.45 * dark)) * ao3;
  let light = diff * (skyl + lc * 0.52) * mix(ao3, vec3f(1.0), 0.55);
  var c = mix(shade, light, lit) / PI;
  if (leaf) {
    // Against the sun, leaves and grass glow yellow-green.
    let back = pow(sat(dot(-vdir, normalize(l + n * 0.25))), 4.0);
    c += alb * mix(vec3f(1.15, 1.20, 0.45), vec3f(1.20, 0.95, 1.00), bloom) * trans * back * lc * max(sh, lit) * 0.45 / PI;
  }
  if (shiny > 0.01 && sh > 0.0) { c += spec(n, vdir, l, max(rough, 0.22), f0) * lc * sh * shiny * 0.8; }
  if (shiny > 0.01) {
    let r = reflect(-vdir, n);
    var sp: vec3f;
    if (frame.ambient.w > 0.5) { sp = irradiance(r) / PI; } else { sp = sky_spec(r, rough); }
    c += sp * env_brdf(f0, rough, nv) * shiny * ao;
  }

  // ---- Lamps, fires and magic
  let tile = vec2u(v.uv * frame.tiles.xy);
  let mask = tiles[tile.y * u32(frame.tiles.x) + tile.x];
  for (var w = 0u; w < 2u; w++) {
    var m = mask[w];
    while (m != 0u) {
      let b = firstTrailingBit(m);
      m &= m - 1u;
      let li = lights[w * 32u + b];
      let to = li.pos.xyz - pos;
      let d2 = dot(to, to);
      let rad = li.pos.w;
      if (d2 > rad * rad) { continue; }
      let ld = to / sqrt(d2);
      let win = sq(sat(1.0 - sq(d2 / (rad * rad))));
      let att = win / (d2 + li.col.w * li.col.w + 0.05);
      let nl = dot(n, ld);
      let e = li.col.rgb * att;
      let k = 0.12 + 0.88 * smoothstep(-0.15, 0.60, nl);
      c += diff / PI * k * e * (0.45 + 0.55 * ao);
      if (shiny > 0.01) { c += spec(n, vdir, ld, max(rough, 0.18), f0) * e * ao * shiny; }
    }
  }

  c += shining(alb, emis);
  c = apply_fog(c, pos);
  c += scan_glow(pos);
  return vec4f(c, 1.0);
}
