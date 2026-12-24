// Shared by everything of Otherwake that Spawn draws: its memory, its pictures and its paint.
import { sunlit } from "./owshade.js";
import { patches, grown } from "./owmeadow.js";
import { drawn, kept, pics, props, folk, distant, glows, casts, cast, REGION } from "./device.js";
export const small = { noise: new Uint8Array(256 * 256 * 4), clouds: new Uint8Array(256 * 128 * 4 * 6), albedo: new Uint8Array(128 * 128 * 4 * 16), normal: new Uint8Array(128 * 128 * 4 * 16), albedoFar: new Uint8Array(16 * 16 * 4 * 16), normalFar: new Uint8Array(16 * 16 * 4 * 16), far: new Uint8Array(512 * 256 * 4 * 12), farNormal: new Uint8Array(256 * 128 * 4 * 12), farFar: new Uint8Array(128 * 64 * 4 * 12) };
export const buffers = {
  ow_frame: kept.frame, ow_insts: kept.instances, ow_joints: kept.joints, ow_actors: kept.actors, owNodes: kept.nodes,
  owModels: kept.models, owModelIdx: kept["model idx"], owBodies: kept.bodies, owBodyIdx: kept["body idx"], owProps: props, owFolk: folk, owDistant: distant, ow_imp_info: kept["impostor info"],
  ow_parts: kept.particles, owTrails: kept.ribbons, ow_marks: kept.marks, ow_shapes: kept.shapes, owShapeVerts: kept["shape verts"], owShapeIdx: kept["shape idx"], owShapePieces: glows, ow_lights: kept.lights, ow_tiles: kept.tiles,
  owCastInsts: casts.insts, owCastProps: casts.props, owCastFolk: casts.folk, owCastNodes: casts.land, owCastFar: casts.far, owPatches: patches,
};
const layers = (source, w, h, n) => ({ source, size: n ? [w, h, n] : [w, h], format: "rgba8unorm" });
export const textures = {
  ow_noise_tex: layers(small.noise, 256, 256), ow_cloud_pics: layers(small.clouds, 256, 128, 6),
  owAlbedo: layers(small.albedo, 128, 128, 16), owNormal: layers(small.normal, 128, 128, 16), owAlbedoFar: layers(small.albedoFar, 16, 16, 16), owNormalFar: layers(small.normalFar, 16, 16, 16),
  owFar: layers(small.far, 512, 256, 12), owFarFar: layers(small.farFar, 128, 64, 12), owFarNormal: layers(small.farNormal, 256, 128, 12),
  owLeaf: layers(pics["leaf albedo 1"], 256, 256, 8), owLeafFar: layers(pics["leaf albedo 4"], 32, 32, 8), owLeafNormal: layers(pics["leaf normal 1"], 256, 256, 8),
  ow_t_height: { source: pics.height, size: [2048, 2048], format: "r32float" }, ow_t_normal: { source: pics["terrain normal"], size: [2048, 2048], format: "rg16float" }, ow_t_biome: layers(pics.biome, 1024, 1024),
};
/** The same pictures with `k` by `k` texels made one. */
function shrink(from, to, w, h, n, k) {
  const W = w / k, H = h / k;
  for (let l = 0; l < n; l++) for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) for (let c = 0; c < 4; c++) {
    let s = 0; for (let v = 0; v < k; v++) for (let u = 0; u < k; u++) s += from[((l * h + y * k + v) * w + x * k + u) * 4 + c];
    to[((l * H + y) * W + x) * 4 + c] = Math.round(s / (k * k));
  }
}
/** Once, when the game has filled its memory. `packed`: the small pictures, one after the other. */
export function fill(packed) {
  let at = 0;
  for (const k of ["noise", "clouds", "albedo", "normal", "far", "farNormal"]) { small[k].set(packed.subarray(at, at + small[k].length)); at += small[k].length; }
  shrink(small.albedo, small.albedoFar, 128, 128, 16, 8); shrink(small.normal, small.normalFar, 128, 128, 16, 8); shrink(small.far, small.farFar, 512, 256, 12, 4);
  for (const t of Object.values(textures)) gpu.writeTexture(t.source, [0, 0, 0], [t.size[0], t.size[1], t.size[2] ?? 1]);
  for (const b of Object.values(buffers)) gpu.writeBuffer(b);
}
const dpr = () => globalThis.devicePixelRatio || 1;
/** Every frame, after the game has drawn. */
export function tell() {
  const f = kept.frame, lc = 0.2126 * f[92] + 0.7152 * f[93] + 0.0722 * f[94], day = Math.min(1, Math.max(0, (f[97] - 0.08) / 0.22));
  // The game moves its picture by parts of a pixel and smooths that over time. Here nothing would smooth it: water shook.
  f.copyWithin(0, 16, 32); f[84] = f[85] = 0;
  f[86] = 0; // no grain that dances: nothing here smooths it over time
  f[87] = (f[107] > 0.5 ? 1.1 : 3 + (4.2 * 0.92 / Math.max(lc, 0.5) - 3) * day) * f[115]; // how far the eye is open
  f[80] = canvas.width * dpr(); f[81] = canvas.height * dpr(); f[82] = 1 / f[80]; f[83] = 1 / f[81];
  for (const b of [f, kept.instances, kept.joints, kept.actors, kept.nodes, props, folk, distant, kept.lights, kept.tiles]) gpu.writeBuffer(b);
  for (const c of sunlit()) { for (const [k, w] of [["insts", 12], ["props", 4], ["folk", 4], ["land", 8], ["far", 1]]) if (cast[c][k]) gpu.writeBuffer(casts[k], c * REGION[k] * w, cast[c][k] * w); }
  for (let r = 0; r < 4; r++) if (grown[r]) gpu.writeBuffer(patches, r * 4096, grown[r] * 2);
  // Only what there is of it.
  if (drawn.parts) gpu.writeBuffer(kept.particles, 0, drawn.parts * 16); if (drawn.trails) gpu.writeBuffer(kept.ribbons, 0, drawn.trails * 13); if (drawn.marks) gpu.writeBuffer(kept.marks); if (drawn.shapes) { gpu.writeBuffer(kept.shapes); gpu.writeBuffer(glows, 0, drawn.shapes * 4); }
}
// Spawn's camera may be of another frame than the game's numbers. So everything is put before Spawn's camera
// where it lies before the game's: ow_seat. ow_home is the way back, for whoever asks where in the world that is.
export const shader = `/*OTHERWAKE*/
fn ow_seat(p: vec3f) -> vec3f {
  let d = p - ow_frame.cam.xyz; let k = tan(mainCamera.fov * 0.5) / max(ow_frame.cam_up.w, 1e-4);
  return mainCamera.at + (mainCamera.right * dot(d, ow_frame.cam_right.xyz) + mainCamera.up * dot(d, ow_frame.cam_up.xyz)) * k + mainCamera.forward * dot(d, ow_frame.cam_fwd.xyz);
}
fn ow_home(p: vec3f) -> vec3f {
  let d = p - mainCamera.at; let k = max(ow_frame.cam_up.w, 1e-4) / tan(mainCamera.fov * 0.5);
  return ow_frame.cam.xyz + (ow_frame.cam_right.xyz * dot(d, mainCamera.right) + ow_frame.cam_up.xyz * dot(d, mainCamera.up)) * k + ow_frame.cam_fwd.xyz * dot(d, mainCamera.forward);
}
fn post(c: vec3f, uv: vec2f) -> vec3f { return ow_finish(c, uv); }
fn bloom(c: vec3f) -> vec3f { return c * smoothstep(0.45, 0.90, dot(c, vec3f(0.2126, 0.7152, 0.0722))); }
`;
