// Figures are lit like the cels of an animated film: one tone in the light, one in the
// shade, one in the creases, with a clean border between them, and a line of light
// along the edge.

struct Figure {
  alb: vec3f,
  n: vec3f,
  kind: u32,     // 0 cloth and metal, 2 skin, 3 hair
  extra: f32,    // skin: eyeball, hair: ring of light
  rough: f32,
  metal: f32,    // on skin: it is a face
  ao: f32,
  rim: f32,
};

fn border(x: f32, at: f32, w: f32) -> f32 { return smoothstep(at - w, at + w, x); }

fn cel(f: Figure, pos: vec3f, vdir: vec3f, uv: vec2f, px: vec2f, z: f32) -> vec3f {
  let l = frame.light_dir.xyz;
  let indoor = frame.ambient.w > 0.5;
  let face = f.kind == 2u && f.metal > 0.5;
  let metal = select(0.0, f.metal, f.kind == 0u);
  let right = frame.cam_right.xyz;
  let up = frame.cam_up.xyz;
  let sky = irradiance(normalize(vec3f(f.n.x * 0.3, 1.0, f.n.z * 0.3)));
  let open = border(f.ao, 0.46, 0.05);

  // ---- In the sun or not
  var sun = frame.light_col.rgb;
  var lit = 0.0;
  // How far from the border: on skin the light is warmest right beside the shade.
  var deep_in = 1.0;
  if (lum(sun) > 1e-4) {
    if (indoor) { sun *= opening(through(pos)); } else { sun *= cloud_shadow(pos); }
    lit = border(dot(f.n, l), 0.05, 0.035) * open;
    if (lit > 0.0) {
      // Hair and collar draw no map of shadows on a face.
      let q = select(pos + l * 0.045, pos + l * 0.30, face);
      // Blurred first and cut afterwards: small islands of light and shade go under.
      let free = sun_shadow_wide(q, f.n, px, 12.0, 1.35);
      lit *= border(free, 0.50, 0.15);
      deep_in = border(dot(f.n, l), 0.135, 0.035) * border(free, 0.80, 0.12);
      if (face) {
        // The fringe throws a band of shade: whatever hair lies a finger's breadth
        // towards the light on the screen is in the way.
        let s = vec2f(dot(l, right) * 0.7, -max(dot(l, up), 0.45)) * 0.019 / (z * frame.cam_up.w * 2.0) * frame.size.y;
        let q2 = clamp(vec2i(px + s), vec2i(0), vec2i(frame.size.xy) - 1);
        let over = u32(textureLoad(g_normal, q2, 0).w * 3.0 + 0.5) == 3u && textureLoad(g_mat, q2, 0).a > 0.018;
        let near = view_z(max(textureLoad(g_depth, q2, 0), 1e-6)) < z + 0.01;
        if (over && near) { lit *= f.extra; }
      }
    }
  }
  let key = sun * 0.52 + sky;
  let dim = sky * 1.05 + sun * 0.17;

  // Shade is not grey: it leans towards the colour of the thing itself and towards blue.
  let peak = max(max(f.alb.r, f.alb.g), max(f.alb.b, 1e-3));
  var cool = vec3f(0.84, 0.82, 1.02);
  var deep = 0.70;
  if (f.kind == 2u) { cool = mix(vec3f(1.00, 0.80, 0.80), vec3f(0.90, 0.90, 1.02), f.extra); deep = 0.80; }
  var full = 0.30;
  var soft = dim;
  if (f.kind == 3u) {
    // Under a blue sky fair hair would turn grey in the shade; drawn, it stays honey.
    let fair = sat((f.alb.r - f.alb.b) / peak * 1.9) * smoothstep(0.10, 0.45, peak);
    cool = mix(vec3f(0.84, 0.80, 1.00), vec3f(1.02, 0.84, 0.74), fair);
    full = mix(0.30, 0.60, fair);
    soft = mix(dim, vec3f(lum(dim)), 0.65 * fair);
  }
  // What is dark already loses less in the shade, or all of it would run together in one shape.
  // And under a blue sky black must not turn into blue.
  let black = select(smoothstep(0.24, 0.03, peak), 0.0, f.kind == 2u);
  soft = mix(soft, vec3f(lum(soft)), 0.55 * black);
  let rich = f.alb * mix(vec3f(1.0), f.alb / peak, full * (1.0 - 0.7 * black)) * cool * (1.0 + 0.55 * black);
  // Without the sun, what faces up and towards us is still a little lighter.
  let form = mix(0.84, 1.0, border(dot(f.n, normalize(vec3f(0.0, 0.75, 0.0) + right * -0.30 - frame.cam_fwd.xyz * 0.55)), 0.10, 0.05));
  var shade = rich * soft * form;
  shade *= mix(deep, 1.0, open);
  if (f.kind == 2u) {
    // Skin in the shade is redder, not darker: it takes after its own light, and only half of
    // the colour of the sky, or a violet evening would paint it pink.
    let warm = f.alb * mix(key, vec3f(lum(key)), 0.5) * mix(vec3f(0.64, 0.475, 0.470), vec3f(0.58, 0.56, 0.68), f.extra * f32(face)) * mix(vec3f(0.56, 0.44, 0.40), vec3f(1.0), open);
    shade = mix(warm, shade, 0.15);
    // Right under the jaw a drawing is all but black.
    shade *= mix(vec3f(0.20, 0.15, 0.20), vec3f(1.0), max(border(f.ao, 0.13, 0.03), f32(face)));
  }
  var light = f.alb * key;
  if (f.kind == 2u) { light *= mix(vec3f(1.06, 0.80, 0.72), vec3f(1.0), max(deep_in, f.extra)); }

  if (metal > 0.5) {
    // Steel as it is drawn: a dark belt between the light of the sky above and of the
    // ground below, and one hard streak that follows the form.
    let s = dot(vec2f(dot(f.n, right), dot(f.n, up)), vec2f(-0.42, 0.91));
    let sky_part = border(s, 0.16, 0.03);
    let tone = 0.62 + 0.42 * sky_part + 0.16 * border(-s, 0.52, 0.04);
    let streak = border(s, 0.44, 0.015) * (1.0 - border(s, 0.60, 0.015)) + border(s, 0.67, 0.012) * (1.0 - border(s, 0.715, 0.012));
    light *= tone;
    shade *= mix(1.0, tone, 0.85);
    let gleam = f.alb * 1.1 + mix(0.50, 0.12, f.rough);
    light = mix(light, gleam * key, streak * 0.85);
    shade = mix(shade, gleam * dim * 0.8, streak * 0.55);
  } else if (f.kind != 2u && f.rough < 0.45) {
    // Lacquer and jelly.
    let h = border(dot(f.n, normalize(l + vdir)), mix(0.998, 0.94, f.rough * 2.0), 0.004);
    light = mix(light, (f.alb * 0.3 + 0.8) * key, h * 0.85);
  }
  if (f.kind == 3u) {
    // Its own colour, only lighter; black hair shines blue.
    let glint = f.alb * 1.45 + mix(vec3f(0.042, 0.066, 0.135), vec3f(0.150, 0.125, 0.085), smoothstep(0.04, 0.35, peak));
    light = mix(light, glint * key, f.extra);
    shade = mix(shade, glint * dim, f.extra * 0.40 * open);
  }
  var c = mix(shade, light, lit) / PI;

  // ---- Edge: a line of light, equally wide all round, where nothing lies close behind.
  let m = vec2f(dot(f.n, right), -dot(f.n, up));
  let reach = clamp(0.012 / (z * frame.cam_up.w * 2.0) * frame.size.y, 1.5, 9.0);
  let far = view_z(max(textureLoad(g_depth, clamp(vec2i(px + m * reach), vec2i(0), vec2i(frame.size.xy) - 1), 0), 1e-6));
  let edge = border(far - z, 0.14 + z * 0.012, 0.05) * border(length(m), 0.55, 0.12) * open;
  let toward = sat(dot(f.n, l) * 0.6 + 0.45);
  let behind = sat(dot(-vdir, l));
  let glow = sun * toward * (0.16 + 0.55 * behind) * mix(0.35, 1.0, lit) + sky * 0.22 * sat(f.n.y * 0.6 + 0.6);
  c += (f.alb * 0.55 + peak * 0.25 + 0.10) * glow * edge * (1.0 + 2.0 * f.rim) * (1.0 - f.extra * f32(face)) / PI;
  // Whoever shines by themselves does it here.
  c += sky * max(f.rim - 0.03, 0.0) * border(1.0 - max(dot(f.n, vdir), 0.0), 0.62, 0.08) * 0.35 / PI;

  // ---- Lamps, fires and magic
  let tile = vec2u(uv * frame.tiles.xy);
  let mask = tiles[tile.y * u32(frame.tiles.x) + tile.x];
  for (var w = 0u; w < 2u; w++) {
    var bits = mask[w];
    while (bits != 0u) {
      let i = firstTrailingBit(bits);
      bits &= bits - 1u;
      let li = lights[w * 32u + i];
      let to = li.pos.xyz - pos;
      let d2 = dot(to, to);
      let rad = li.pos.w;
      if (d2 > rad * rad) { continue; }
      let win = sq(sat(1.0 - sq(d2 / (rad * rad))));
      let att = win / (d2 + li.col.w * li.col.w + 0.35);
      let nl = dot(f.n, to / sqrt(d2));
      // A light that is there for the ground would paint a figure in its colour: thin rim only.
      let own = select(1.0, 0.10, li.col.w < 0.0);
      let k = mix(0.22, 0.95, border(nl, 0.10, 0.08) * mix(0.5, 1.0, open)) * own;
      c += f.alb * k * li.col.rgb * att / PI;
      c += (f.alb * 0.5 + 0.1) * edge * sat(nl + 0.2) * li.col.rgb * att * 0.6 / PI;
    }
  }
  return c;
}
