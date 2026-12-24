// Ribbons: cuts, tails and lightning. One thing, as many corners as there are.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 384;
export const instances = "owtrails_count";
export const pointerEvents = "none";
// Its light added, what is behind it dimmed by what it hides.
const OVER = { srcFactor: "one", dstFactor: "one-minus-src-alpha" };
export const pipeline = { depthWriteEnabled: false, blend: { color: OVER, alpha: OVER } };
export const shader = `
struct VertexOutput { at: vec3f, t: vec2f, col: vec4f, misc: vec4f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { let o = ow_trail(v.vertexIndex + j * 384u); return VertexOutput(ow_seat(o.w), o.uv, o.col, o.misc); }
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  let w = ow_home(c.at);
  return ow_fx_out(ow_fs_ribbon(ow_ROut(vec4f(c.pixel / mainCamera.resolution * ow_frame.size.xy, ow_frame.cam_fwd.w / max(dot(w - ow_frame.cam.xyz, ow_frame.cam_fwd.xyz), 1e-3), 1.0), c.t, c.col, c.misc, w)));
}
`;
