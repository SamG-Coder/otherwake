// The lake and the river.
export const schema = { count: "u32" };
export const local = true;
export const vertexCount = 6;
export const instances = "owwater_count";
export const pointerEvents = "none";
export const pipeline = { depthCompare: "less", depthWriteEnabled: false, blend: { color: { srcFactor: "src-alpha", dstFactor: "one-minus-src-alpha" }, alpha: { srcFactor: "one", dstFactor: "one-minus-src-alpha" } } };
export const shader = `
struct VertexOutput { at: vec3f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput {
  var q = array<vec2f, 6>(vec2f(0.0, 0.0), vec2f(0.0, 1.0), vec2f(1.0, 1.0), vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(1.0, 0.0));
  let p = mix(vec2f(-190.0, -720.0), vec2f(660.0, 320.0), q[v.vertexIndex]);
  return VertexOutput(ow_seat(vec3f(p.x, 0.0, p.y)));
}
fn fragment(c: VertexOutput) -> vec4f { return ow_lake(ow_home(c.at), vec2f(c.pixel) / mainCamera.resolution); }
`;
