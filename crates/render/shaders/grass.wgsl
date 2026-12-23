// Grass and wildflowers. A compute pass scatters blades around the camera on a
// world-locked grid; the vertex shader bends each one into a curve.

struct Blade { a: vec4f, b: vec4f };  // root xyz, height | facing, width, hash, lean
struct Args { verts: u32, count: atomic<u32>, first_vertex: u32, first_instance: u32 };
struct Ring {
  a: vec4f,   // cell size, cells per side, inner radius, outer radius
  b: vec4f,   // blade width, segments, capacity, height scale
};
@group(2) @binding(0) var<uniform> ring: Ring;
@group(2) @binding(1) var<storage, read_write> out_blades: array<Blade>;
@group(2) @binding(2) var<storage, read_write> args: Args;

fn off_screen(p: vec3f, r: f32) -> bool {
  let q = p - frame.cam.xyz;
  let z = dot(q, frame.cam_fwd.xyz);
  if (z < -r) { return true; }
  let x = abs(dot(q, frame.cam_right.xyz));
  let y = abs(dot(q, frame.cam_up.xyz));
  return x > z * frame.cam_right.w + r * 1.6 || y > z * frame.cam_up.w + r * 1.6;
}

fn emit(b: Blade) {
  let cap = u32(ring.b.z);
  let i = atomicAdd(&args.count, 1u);
  if (i >= cap) { atomicSub(&args.count, 1u); return; }
  out_blades[i] = b;
}

// The biome, but bare where the village square is paved.
fn lush(p: vec2f) -> vec4f {
  let b = biome_at(p);
  return vec4f(b.rgb, b.a * smoothstep(20.0, 23.5, distance(p, vec2f(0.0, 20.0))));
}

@compute @workgroup_size(8, 8) fn cs_grass(@builtin(global_invocation_id) id: vec3u) {
  let cell = ring.a.x;
  if (any(vec2f(id.xy) >= vec2f(ring.a.y))) { return; }
  let c = floor(frame.cam.xz / cell) + vec2f(id.xy) - floor(ring.a.y * 0.5);
  let h = hash22(c);
  let k = hash22(c + 171.3);
  let p = (c + h) * cell;
  let d = distance(p, frame.cam.xz);
  // Rings overlap raggedly so no circle shows.
  let dd = d * (0.88 + 0.24 * k.x);
  if (dd < ring.a.z || dd >= ring.a.w) { return; }
  let b = lush(p);
  let clump = textureSampleLevel(noise_tex, samp, p / 9.0, 0.0);
  if (k.y > b.a * 1.55 - 0.05) { return; }
  let y = height_at(p);
  let height = (0.20 + 0.52 * b.a * b.a + 0.34 * (clump.r - 0.5)) * (0.72 + 0.56 * h.x) * ring.b.w;
  if (height < 0.05 || off_screen(vec3f(p.x, y + 0.2, p.y), 0.8)) { return; }
  let shrink = smoothstep(ring.a.w, ring.a.w * 0.72, dd) ;
  let last = select(1.0, shrink, ring.a.w > 90.0);
  let face = (clump.g * 9.0 + (h.y - 0.5) * 3.2);
  emit(Blade(vec4f(p.x, y - 0.03, p.y, height * last), vec4f(face, ring.b.x * (0.75 + 0.5 * k.x) * clamp(height * 2.2, 0.35, 1.0), h.y, 0.25 + 0.55 * k.y)));
}

@compute @workgroup_size(8, 8) fn cs_flower(@builtin(global_invocation_id) id: vec3u) {
  let cell = ring.a.x;
  if (any(vec2f(id.xy) >= vec2f(ring.a.y))) { return; }
  let c = floor(frame.cam.xz / cell) + vec2f(id.xy) - floor(ring.a.y * 0.5);
  let h = hash22(c + 11.7);
  let k = hash22(c + 371.9);
  let p = (c + h) * cell;
  let d = distance(p, frame.cam.xz);
  if (d > ring.a.w * (0.8 + 0.2 * k.x)) { return; }
  let b = lush(p);
  let patch_n = textureSampleLevel(noise_tex, samp, p / 47.0, 0.0);
  let kind_n = textureSampleLevel(noise_tex, samp, p / 71.0 + 0.4, 0.0);
  let amount = smoothstep(0.50, 0.78, patch_n.g) * step(0.25, b.a) + 0.02 * step(0.2, b.a);
  // At least, not more than: where nothing grows, a roll of zero must not win either.
  if (k.y >= amount * 0.8) { return; }
  let y = height_at(p);
  let height = (0.24 + 0.50 * b.a * b.a) * (0.80 + 0.35 * h.x);
  if (off_screen(vec3f(p.x, y + 0.3, p.y), 0.8)) { return; }
  // Red ones belong into the sun: under the trees they give way to blue and violet.
  var kind = floor(clamp(kind_n.r * 1.25 - 0.12 + (k.x - 0.5) * 0.16, 0.0, 0.999) * 4.0);
  if (b.g > 0.35 && kind == 2.0) { kind = select(1.0, 3.0, kind_n.g > 0.5); }
  let size = (0.030 + 0.026 * k.x) * smoothstep(ring.a.w, ring.a.w * 0.7, d);
  emit(Blade(vec4f(p.x, y, p.y, height), vec4f(h.y * TAU, size, k.x, kind)));
}
