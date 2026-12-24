// The land, as the sun sees them. Only its picture shows them.
export const schema = { count: "u32", ring: "u32" };
export const local = true;
export const vertexCount = 6144;
export const instances = "owcastl_count";
export const pointerEvents = "none";
export const shader = `
struct VertexOutput { at: vec3f, q: vec2f, t: vec2f, layer: f32 }
fn vertex(v: VertexInput, k: Thing, j: u32) -> VertexOutput { let o = ow_cast_land(v.vertexIndex, j, u32(owcastl_ring(k) + 0.5)); return VertexOutput(o.at, o.q, o.uv, o.layer); }
fn owCasts(c: VertexOutput) -> bool { return all(abs(c.q) <= vec2f(1.0)); }
fn fragment(c: VertexOutput) -> vec4f { return vec4f(1.0); }
`;
