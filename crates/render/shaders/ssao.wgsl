// Ground-truth ambient occlusion at half resolution, then a small depth-aware blur.

@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var g_normal: texture_2d<f32>;

fn vpos(uv: vec2f) -> vec3f {
  let d = textureLoad(g_depth, vec2i(uv * frame.size.xy), 0);
  let z = view_z(max(d, 1e-5));
  let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - frame.jitter.xy;
  return vec3f(ndc.x * frame.cam_right.w * z, ndc.y * frame.cam_up.w * z, -z);
}

@fragment fn fs(v: Full) -> @location(0) vec4f {
  let d = textureLoad(g_depth, vec2i(v.uv * frame.size.xy), 0);
  if (d <= 0.0) { return vec4f(1.0, 1e5, 0.0, 0.0); }
  let p = vpos(v.uv);
  let z = -p.z;
  let nw = oct_dec(textureLoad(g_normal, vec2i(v.uv * frame.size.xy), 0).xy);
  let n = normalize((frame.view * vec4f(nw, 0.0)).xyz);
  let view = normalize(-p);
  let radius = 0.55 + z * 0.018;
  let rs = min(radius / (z * frame.cam_up.w) * 0.5, 0.16);
  let noise = ign(v.pos.xy);
  let noise2 = fract(noise * 7.31 + 0.37);
  var occ = 0.0;
  let slices = 2.0;
  let steps = 5.0;
  for (var s = 0.0; s < slices; s += 1.0) {
    let phi = (s + noise) / slices * PI;
    let dir = vec2f(cos(phi), sin(phi));
    let dv = vec3f(dir, 0.0);
    let ortho = dv - view * dot(dv, view);
    let axis = normalize(cross(dv, view));
    let pn = n - axis * dot(n, axis);
    let pl = max(length(pn), 1e-4);
    let sg = sign(dot(ortho, pn));
    let gamma = sg * acos(clamp(dot(pn, view) / pl, -1.0, 1.0));
    var hz = vec2f(cos(gamma + PI * 0.5), cos(gamma - PI * 0.5));
    for (var k = 0.0; k < steps; k += 1.0) {
      let t = (k + noise2) / steps;
      let o = dir * vec2f(frame.size.y * frame.size.z, -1.0) * rs * (t * t + 0.008);
      for (var side = 0; side < 2; side++) {
        let sgn = select(1.0, -1.0, side == 1);
        let q = vpos(clamp(v.uv + o * sgn, vec2f(0.001), vec2f(0.999))) - p;
        let ql = length(q);
        let fall = sat(1.6 - 1.6 * ql / radius);
        let low = cos(gamma + sgn * PI * 0.5);
        let h = mix(low, dot(q / max(ql, 1e-4), view), fall);
        if (side == 0) { hz.x = max(hz.x, h); } else { hz.y = max(hz.y, h); }
      }
    }
    let h1 = acos(clamp(hz.x, -1.0, 1.0));
    let h2 = -acos(clamp(hz.y, -1.0, 1.0));
    let cg = cos(gamma);
    let sg2 = sin(gamma);
    let a1 = (cg + 2.0 * h1 * sg2 - cos(2.0 * h1 - gamma)) * 0.25;
    let a2 = (cg + 2.0 * h2 * sg2 - cos(2.0 * h2 - gamma)) * 0.25;
    occ += pl * (a1 + a2);
  }
  return vec4f(clamp(occ / slices, 0.04, 1.0), z, 0.0, 0.0);
}

@group(2) @binding(0) var ao_in: texture_2d<f32>;
@fragment fn fs_blur(v: Full) -> @location(0) vec4f {
  let c = vec2i(v.pos.xy);
  let dim = vec2i(textureDimensions(ao_in)) - 1;
  let m = textureLoad(ao_in, c, 0);
  var s = 0.0;
  var w = 0.0;
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let t = textureLoad(ao_in, clamp(c + vec2i(i, j), vec2i(0), dim), 0);
      let k = exp(-f32(i * i + j * j) * 0.22) * sat(1.0 - abs(t.g - m.g) / (0.04 * m.g + 0.02));
      s += t.r * k;
      w += k;
    }
  }
  return vec4f(pow(s / max(w, 1e-4), 1.25), m.g, 0.0, 0.0);
}
