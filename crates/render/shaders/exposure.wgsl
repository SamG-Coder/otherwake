// Adapts exposure to the average brightness of a small bloom level.
struct Env { sh: array<vec4f, 9>, exposure: vec4f };
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> env: Env;
@group(0) @binding(2) var<uniform> P: vec4f;   // dt, minimum, maximum, middle grey (negative: start afresh)

@compute @workgroup_size(1) fn cs() {
  let dim = vec2i(textureDimensions(src));
  var s = 0.0;
  var w = 0.0;
  for (var y = 0; y < dim.y; y++) {
    for (var x = 0; x < dim.x; x++) {
      let c = textureLoad(src, vec2i(x, y), 0).rgb;
      let l = dot(c, vec3f(0.2126, 0.7152, 0.0722));
      let q = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(dim) - 0.5;
      // Meter the middle, where the action is.
      let k = exp(-dot(q, q) * 5.0);
      s += log2(max(l, 1e-4)) * k;
      w += k;
    }
  }
  let avg = exp2(s / w);
  let goal = clamp(abs(P.w) / avg, P.y, P.z);
  let cur = env.exposure.x;
  let rate = select(1.1, 2.6, goal < cur);
  let k = select(1.0 - exp(-P.x * rate), 1.0, P.w < 0.0 || cur <= 0.0);
  env.exposure = vec4f(mix(cur, goal, k), avg, 0.0, 0.0);
}
