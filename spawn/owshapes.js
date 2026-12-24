// Volumes: shields, gates, crystals, flying rocks.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 384;
export const instances = "owshapes_count";
export const pointerEvents = "none";
// Its light added, what is behind it dimmed by what it hides.
const OVER = { srcFactor: "one", dstFactor: "one-minus-src-alpha" };
export const pipeline = { depthWriteEnabled: false, blend: { color: OVER, alpha: OVER } };
export const shader = `
struct VertexOutput { at: vec3f, n: vec3f, t: vec2f, id: f32, loc: vec3f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { let o = ow_glow_shape(v.vertexIndex, j); return VertexOutput(ow_seat(o.w), o.n, o.uv, f32(o.id), o.l); }
@diagnostic(off, derivative_uniformity) fn fragment(c: VertexOutput) -> vec4f {
  let w = ow_home(c.at);
  return ow_fx_out(ow_fs_shape(ow_fx_SOut(vec4f(c.pixel / mainCamera.resolution * ow_frame.size.xy, ow_frame.cam_fwd.w / max(dot(w - ow_frame.cam.xyz, ow_frame.cam_fwd.xyz), 1e-3), 1.0), w, c.n, c.t, u32(c.id + 0.5), c.loc)));
}
`;
