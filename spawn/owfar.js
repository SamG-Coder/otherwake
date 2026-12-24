// Trees far away: pictures of them on upright cards.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 6;
export const instances = "owfar_count";
export const pointerEvents = "none";
export const shader = `
struct VertexOutput { at: vec3f, t: vec2f, seen: vec4f, turn: vec4f, par: vec4f, away: f32 }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput {
  let o = ow_distant(v.vertexIndex, j);
  return VertexOutput(ow_seat(o.pos.xyz), o.uv, o.view, o.rot, o.par, o.dist);
}
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  var v: ow_IOut;
  v.pos = vec4f(vec2f(c.pixel), 0.0, 1.0); v.uv = c.t; v.view = c.seen; v.rot = c.turn; v.par = c.par; v.dist = c.away;
  return vec4f(ow_shine_on(ow_fs_imp(v), ow_home(c.at)), 1.0);
}
`;
