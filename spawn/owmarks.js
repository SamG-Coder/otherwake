// Marks on the ground: warnings, spell circles, cracks.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 36;
export const instances = "owmarks_count";
export const pointerEvents = "none";
// Its light added, what is behind it dimmed by what it hides.
const OVER = { srcFactor: "one", dstFactor: "one-minus-src-alpha" };
export const pipeline = { depthWriteEnabled: false, depthCompare: "always", blend: { color: OVER, alpha: OVER } };
export const shader = `
struct VertexOutput { at: vec3f, id: f32 }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { return VertexOutput(ow_seat(ow_mark(v.vertexIndex, j).w), f32(j)); }
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  if (c.frontFacing) { discard; }
  let w = ow_home(c.at);
  return ow_fx_out(ow_fs_mark(ow_MOut(vec4f(c.pixel / mainCamera.resolution * ow_frame.size.xy, ow_frame.cam_fwd.w / max(dot(w - ow_frame.cam.xyz, ow_frame.cam_fwd.xyz), 1e-3), 1.0), u32(c.id + 0.5))));
}
`;
