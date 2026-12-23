// Quadtree terrain: one grid patch, instanced per node, morphing between levels.

struct VIn {
  @location(0) g: vec2f,         // grid coordinate, 0..32
  @location(1) node: vec4f,      // origin xz, cell size, unused
  @location(2) morph: vec4f,     // start, end
};
struct VOut {
  @builtin(position) pos: vec4f,
  @location(0) wpos: vec3f,
  @location(1) cur: vec4f,
  @location(2) prev: vec4f,
};

fn place(v: VIn) -> vec3f {
  let raw = v.node.xy + v.g * v.node.z;
  let d = distance(raw, frame.cam.xz);
  let k = sat((d - v.morph.x) / (v.morph.y - v.morph.x));
  let p = v.node.xy + (v.g - fract(v.g * 0.5) * 2.0 * k) * v.node.z;
  return vec3f(p.x, height_at(p), p.y);
}

@vertex fn vs(v: VIn) -> VOut {
  let w = place(v);
  var o: VOut;
  o.pos = frame.view_proj * vec4f(w, 1.0);
  o.wpos = w;
  o.cur = frame.view_proj_clean * vec4f(w, 1.0);
  o.prev = frame.prev_view_proj * vec4f(w, 1.0);
  return o;
}

const VILLAGE: vec2f = vec2f(0.0, 20.0);

// Worn ground is painted in long strokes along the way people go, with ruts where the carts
// went. Its coarse map tells the way: across is where it falls off.
fn worn(p: vec2f, gx: vec2f, gy: vec2f, dist: f32, wander: f32, turn: f32) -> vec3f {
  let e = WORLD / 1024.0;
  let c = biome_at(p).r;
  let l = biome_at(p - vec2f(e, 0.0)).r;
  let r = biome_at(p + vec2f(e, 0.0)).r;
  let u = biome_at(p - vec2f(0.0, e)).r;
  let d = biome_at(p + vec2f(0.0, e)).r;
  let s = vec2f(r - l, d - u) * 0.5;
  let xx = l + r - 2.0 * c;
  let yy = u + d - 2.0 * c;
  let xy = (biome_at(p - e).r + biome_at(p + e).r - biome_at(p + vec2f(e, -e)).r - biome_at(p + vec2f(-e, e)).r) * 0.25;
  // Where it is level all round, any direction will do.
  let any = vec2f(cos(turn * 12.0), sin(turn * 12.0)) * 0.05;
  let th = 0.5 * atan2(2.0 * (s.x * s.y + xy * (xx + yy) + any.x * any.y), s.x * s.x + xx * xx + any.x * any.x - s.y * s.y - yy * yy - any.y * any.y);
  let across = vec2f(cos(th), sin(th));
  let along = vec2f(-across.y, across.x);
  var k = 0.0;
  for (var i = -2; i <= 2; i++) {
    let n = textureSampleGrad(noise_tex, samp, (p + along * f32(i) * 0.66) / 5.3, gx / 5.3, gy / 5.3);
    k += n.b * 0.62 + n.g * 0.38;
  }
  k = (k * 0.2 - 0.5) * 2.3 + 0.5;
  let w = 0.018 + 0.20 * smoothstep(10.0, 70.0, dist);
  var col = mix(vec3f(0.400, 0.270, 0.156), vec3f(0.468, 0.328, 0.194), smoothstep(0.42 - w, 0.42 + w, k));
  col = mix(col, vec3f(0.540, 0.394, 0.244), smoothstep(0.66 - w, 0.66 + w, k));
  // How far it is to the middle of the track, in metres.
  let bend = xx * across.x * across.x + 2.0 * xy * across.x * across.y + yy * across.y * across.y;
  let off = -dot(s, across) / min(bend, -0.04) * e + (wander - 0.5) * 1.1;
  let rut = abs(abs(off) - 0.82) + (k - 0.5) * 0.34;
  return mix(col, vec3f(0.318, 0.208, 0.122), smoothstep(0.17 + w, 0.17 - w, rut) * smoothstep(-0.10, -0.22, bend) * smoothstep(80.0, 25.0, dist) * 0.85);
}

@fragment fn fs(v: VOut) -> GBuf {
  let p = v.wpos;
  let n0 = ground_normal(p.xz);
  let b = biome_at(p.xz);
  let slope = 1.0 - n0.y;
  let dist = distance(p, frame.cam.xyz);
  let big = textureSample(noise_tex, samp, p.xz / 61.0);
  let mid = textureSample(noise_tex, samp, p.xz / 13.0);
  let vast = textureSample(noise_tex, samp, p.xz / 470.0);

  // Two scales break up tiling.
  let far = smoothstep(18.0, 70.0, dist);
  let uv = p.xz;
  var grass = lay_mix(lay(0, uv * 0.42), lay(0, uv.yx * 0.113 + 0.3), 0.35 + 0.4 * far);
  let gc = grass_color(p.xz);
  // The texture only knows light and dark; it calms down with distance.
  grass.alb = gc * mix(grass.alb * 2.0, vec3f(1.0), smoothstep(26.0, 105.0, dist) * (0.35 + 0.65 * b.a));
  // Under the blades lies the shade of their roots.
  grass.alb *= mix(vec3f(1.0), vec3f(0.56, 0.72, 0.72), sat(b.a * 1.4) * smoothstep(75.0, 30.0, dist));
  let forest = lay_mix(lay(1, uv * 0.34), lay(1, uv.yx * 0.10 + 0.7), 0.3 + 0.4 * far);
  var s = lay_over(grass, forest, sat(b.g * 0.95 + (mid.r - 0.5) * 0.35 * b.g));

  var dirt = lay(2, uv * 0.36);
  let fine = textureSample(noise_tex, samp, p.xz / 2.7);
  let bare = smoothstep(0.10, 0.17, slope + (mid.g - 0.5) * 0.10) * 0.6;
  // The grass comes in from the side in tongues.
  let trod = b.r + ((mid.b - 0.5) * 0.62 + (fine.r - 0.5) * 0.24) * sat(b.r * 5.0);
  let tw = 0.025 + 0.10 * smoothstep(20.0, 90.0, dist);
  let on = smoothstep(0.42 - tw, 0.42 + tw, trod);
  if (max(b.r, bare) > 0.004) {
    let earth = worn(uv, dpdx(uv), dpdy(uv), dist, fine.g * 0.35 + mid.r * 0.65, big.b);
    // Stones lie together, not everywhere.
    let stone = smoothstep(0.56, 0.62, dirt.h) * smoothstep(0.585, 0.61, mid.g * 0.72 + fine.b * 0.28) * smoothstep(45.0, 25.0, dist);
    dirt.alb = mix(earth, dirt.alb, stone);
    dirt.n *= stone;
  }
  s = lay_over(s, dirt, max(bare, on));
  // The turf ends in a small step.
  s.alb *= 1.0 - 0.9 * on * (1.0 - on) * smoothstep(40.0, 15.0, dist);
  let gravel = lay(4, uv * 0.42);
  s = lay_over(s, gravel, b.b);
  let vd = distance(p.xz, VILLAGE);
  var cobble = lay(6, uv * 0.34);
  // The square is laid out in rings with a star between them.
  let hub = p.xz - vec2f(0.0, 22.0);
  let hd = length(hub);
  if (hd < 12.0) {
    let ray = abs(fract(atan2(hub.x, hub.y) / TAU * 8.0) - 0.5) * 2.0;
    let star = step(hd, mix(4.6, 8.7, ray * ray));
    var tone = mix(vec3f(0.90, 0.93, 1.02), vec3f(1.16, 1.10, 1.00), star);
    tone = mix(tone, vec3f(1.12, 0.66, 0.54), step(abs(hd - 9.15), 0.42) + step(abs(hd - 4.05), 0.30));
    cobble.alb *= mix(vec3f(1.0), tone, step(hd, 9.6));
  }
  s = lay_over(s, cobble, smoothstep(22.0, 17.5, vd + (mid.r - 0.5) * 5.0));

  // Cliffs are textured from the side so that strata stay level. From afar rock and grass are
  // broad patches.
  let calm = smoothstep(60.0, 380.0, dist);
  let nb = broad_normal(p.xz, 22.0);
  let lie = mix(slope, 1.0 - nb.y, calm * 0.92);
  let nw = smoothstep(0.17, 0.27, lie + (big.g - 0.5) * 0.09 * (1.0 - calm) + (mid.r - 0.5) * 0.05 * (1.0 - calm) + (vast.b - 0.5) * 0.16 * calm);
  let ax = abs(n0.x) / (abs(n0.x) + abs(n0.z) + 1e-4);
  let ruv = select(vec2f(p.x, p.y), vec2f(p.z, p.y), ax > 0.5);
  let gx = dpdx(p);
  let gy = dpdy(p);
  let gxr = select(vec2f(gx.x, gx.y), vec2f(gx.z, gx.y), ax > 0.5);
  let gyr = select(vec2f(gy.x, gy.y), vec2f(gy.z, gy.y), ax > 0.5);
  // Taller than wide, the way a cliff breaks.
  let cs = vec2f(0.095, 0.050);
  let ct = vec2f(0.034, 0.018);
  var rock = lay_mix(lay_grad(3, ruv * cs, gxr * cs, gyr * cs), lay_grad(3, ruv * ct + 0.4, gxr * ct, gyr * ct), 0.40 + 0.3 * far);
  rock.alb = mix(rock.alb, vec3f(0.400, 0.385, 0.430), 0.25);
  // Far cliffs are planes of one colour: the grain is for near ones.
  rock.alb = mix(rock.alb, vec3f(0.400, 0.405, 0.480), calm * 0.90);
  rock.ao = mix(rock.ao, 1.0, calm);
  rock.alb *= 0.86 + 0.30 * smoothstep(0.42, 0.58, vast.r);
  // Growth clings to the gentler ledges.
  let broad = textureSampleLevel(noise_tex, samp, p.xz / 233.0, 3.0);
  let growth = mix(big.b * 0.70 + mid.r * 0.20 + fine.r * 0.10, broad.b, calm) + 0.10 * smoothstep(0.30, 0.20, lie) - 0.16 * smoothstep(0.24, 0.42, lie);
  let gw = 0.006 + 0.05 * smoothstep(40.0, 300.0, dist);
  rock.alb = mix(rock.alb, gc * mix(0.62, 0.92, smoothstep(0.55 - gw, 0.55 + gw, growth)), smoothstep(0.50 - gw, 0.50 + gw, growth) * smoothstep(330.0, 200.0, p.y));
  s = lay_over(s, rock, nw);

  let snow_line = 318.0 + (vast.g - 0.5) * 190.0 + (broad.r - 0.5) * 60.0;
  let blur = 0.18 * (1.0 + 60.0 * calm);
  let snow = lay_grad(5, uv * 0.18, gx.xz * blur, gy.xz * blur);
  // It lies by the lie of the land, not on every ledge.
  s = lay_over(s, snow, smoothstep(snow_line, snow_line + 9.0, p.y + (broad.g - 0.5) * 70.0) * smoothstep(0.500, 0.465, 1.0 - nb.y + (broad.b - 0.5) * 0.22));

  // Wet margin along the water.
  let wet = smoothstep(0.55, 0.05, p.y) * (1.0 - nw * 0.5);
  s.alb *= mix(1.0, 0.45, wet);
  s.r = mix(s.r, 0.28, wet * 0.8);
  s.r = mix(s.r, 0.35, frame.wind.w * 0.5 * sat(1.2 - s.h));

  // Right under one's nose the blades do the work, not the bumps.
  let nstr = (1.0 - 0.75 * smoothstep(40.0, 260.0, dist)) * mix(1.0 - 0.6 * sat(b.a * 1.5), 1.0, smoothstep(1.5, 7.0, dist));
  var n = n0;
  if (nw > 0.5) {
    let t = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), ax > 0.5);
    let tt = normalize(t - n0 * dot(t, n0));
    let bb = normalize(vec3f(0.0, 1.0, 0.0) - n0 * n0.y + vec3f(1e-4));
    n = normalize(n0 + (tt * s.n.x + bb * s.n.y) * 1.5 * nstr);
  } else {
    let tt = normalize(vec3f(n0.y, -n0.x, 0.0));
    let bb = normalize(vec3f(0.0, -n0.z, n0.y));
    n = normalize(n0 + (tt * s.n.x + bb * s.n.y) * nstr);
  }

  // From afar a mountain is a few big planes.
  n = normalize(mix(n, nb, 0.88 * smoothstep(110.0, 420.0, dist) * smoothstep(0.10, 0.24, 1.0 - nb.y)));

  let meadow = b.a * (1.0 - nw) * smoothstep(30.0, 110.0, dist);
  var o: GBuf;
  o.albedo = vec4f(s.alb, mix(s.ao, 1.0, meadow * 0.7) * mix(1.0, 0.72, b.g * 0.6));
  o.normal = vec4f(oct_enc(n), 0.45 * meadow, select(0.0, 1.0 / 3.0, meadow > 0.4));
  o.mat = vec4f(s.r, 0.0, 0.0, 0.0);
  o.vel = velocity(v.cur, v.prev);
  return o;
}

@group(2) @binding(0) var<uniform> cascade: vec4u;
@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
  return frame.shadow_mat[cascade.x] * vec4f(place(v), 1.0);
}
