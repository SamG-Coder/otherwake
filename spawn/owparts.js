// Particles: sparks, smoke, fire, leaves, motes.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 6;
export const instances = "owparts_count";
export const pointerEvents = "none";
// Its light added, what is behind it dimmed by what it hides.
const OVER = { srcFactor: "one", dstFactor: "one-minus-src-alpha" };
export const pipeline = { depthWriteEnabled: false, blend: { color: OVER, alpha: OVER } };
export const shader = `
struct VertexOutput { at: vec3f, t: vec2f, col: vec4f, misc: vec4f, size: f32 }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { let o = ow_spark(v.vertexIndex, j); return VertexOutput(ow_seat(o.w), o.uv, o.col, o.misc, o.size); }
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  let w = ow_home(c.at);
  return ow_fx_out(ow_fs_part(ow_POut(vec4f(c.pixel / mainCamera.resolution * ow_frame.size.xy, ow_frame.cam_fwd.w / max(dot(w - ow_frame.cam.xyz, ow_frame.cam_fwd.xyz), 1e-3), 1.0), c.t, c.col, c.misc, w, c.size)));
}
`;
