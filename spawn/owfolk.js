// Everybody, and the ink line round them.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 384;
export const instances = "owfolk_count";
export const pointerEvents = "none";
export const shader = `
struct VertexOutput { at: vec3f, n: vec3f, t: vec2f, col: vec4f, mat: vec4f, par: vec4f, glow: vec4f, loc: vec3f, ext: vec2f, who: vec2f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput {
  let o = ow_person(v.vertexIndex, j);
  return VertexOutput(ow_seat(o.wpos), o.normal, o.uv, o.color, vec4f(o.mat), o.par, o.glow, o.local, o.ext, vec2f(f32(o.who), f32(owFolk[j].w >> 16u)));
}
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  var v: ow_VOut; let at = ow_home(c.at);
  v.pos = vec4f(vec2f(c.pixel), 0.0, 1.0); v.wpos = at; v.normal = c.n; v.uv = c.t; v.color = c.col; v.mat = vec4u(c.mat + 0.5);
  v.par = c.par; v.glow = c.glow; v.local = c.loc; v.ext = c.ext; v.who = u32(c.who.x + 0.5);
  if (c.who.y > 0.5) { if (c.frontFacing) { discard; } return vec4f(ow_shine_on(ow_fs_ink(v), at), 1.0); }
  return vec4f(ow_shine_on(ow_fs(v, c.frontFacing), at), 1.0);
}
`;
