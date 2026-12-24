// What the game draws over its picture: damage, marks and names. It lies under the page's boxes.
import { over } from "./page/dom.js";
export const schema = { count: "u32", x: "f32", y: "f32" };
export const local = true;
export const vertexCount = 6;
export const instances = "owover_count";
export const pointerEvents = "none";
export const pipeline = { depthCompare: "always", depthWriteEnabled: false };
export const textures = { owOverPic: { source: over.real } };
export const shader = `
struct VertexOutput { at: vec3f }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput {
  var q = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
  let p = q[v.vertexIndex] * 1.02 * tan(mainCamera.fov * 0.5);
  let r = mainCamera.resolution;
  return VertexOutput(mainCamera.at + mainCamera.forward + mainCamera.up * p.y + mainCamera.right * p.x * r.x / r.y);
}
fn overlay(c: VertexOutput) -> vec4f {
  let uv = c.pixel.xy / mainCamera.resolution;
  return textureSampleLevel(owOverPic, linearSampler, uv * vec2f(owover_x(c.thing), owover_y(c.thing)), 0.0);
}
`;
