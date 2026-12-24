// The land.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 6144;
export const instances = "owland_count";
export const pointerEvents = "none";
export const shader = `
struct VertexOutput { at: vec3f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { return VertexOutput(ow_seat(ow_land(v.vertexIndex, j))); }
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  var v: ow_LandOut; let at = ow_home(c.at);
  v.pos = vec4f(vec2f(c.pixel), 0.0, 1.0); v.wpos = at;
  return vec4f(ow_shine_on(ow_fs_land(v), at), 1.0);
}
`;
