// What the sun sees, near to far. The nearest is drawn every frame, the others in turn, as the game does it.
import { cast, kept } from "./device.js";
import { link } from "./page/boot.js";
const at = (size) => ({ format: "depth32float", size });
export const textures = { owShade0: at([2048, 2048]), owShade1: at([4096, 2048]), owShade3: at([2048, 2048]) };
const eye = (space, wide, high, w, h) => (view, out) => {
  out.at.space = space; out.at.x = out.at.y = out.at.z = 0; out.rotation.x = out.rotation.y = out.rotation.z = 0;
  out.fov = 0; out.size.x = wide; out.size.y = high; out.size.z = 2; out.resolution.x = w; out.resolution.y = h;
};
export const owSun0 = eye(2, 2, 2, 2048, 2048), owSun1 = eye(3, 2, 1, 4096, 2048), owSun3 = eye(4, 2, 2, 2048, 2048);
/** Which are drawn in this frame, and by which numbers each was drawn: what is read has to go by the same ones. */
export const due = [1, 1, 1], slices = new Float32Array(72), buffers = { owSlices: slices };
let turn = 0; const fits = new Float32Array(68);
/** How much of the picture is wanted, 0 to 1: the quality chosen, and what the pace leaves of it. */
export const want = () => [0.35, 0.6, 1, 1][link.quality] * link.ease;
/** -> whose things have to go to the graphics card. */
export function sunlit() {
  const f = kept.frame, first = turn < 8; turn++;
  for (let c = 0; c < 4; c++) if (cast[c].fresh) { cast[c].fresh = false; fits.set(f.subarray(132 + c * 16, 148 + c * 16), c * 16); fits[64 + c] = f[200 + c]; }
  due[0] = 1; due[1] = +(first || turn % (want() < 0.5 ? 4 : 2) === 0); due[2] = +(first || turn % (want() < 0.5 ? 12 : 6) === 1);
  const go = [0, 1, 2, 3].filter((c) => due[c === 0 ? 0 : c === 3 ? 2 : 1]);
  for (const c of go) { slices.set(fits.subarray(c * 16, c * 16 + 16), c * 16); slices[64 + c] = fits[64 + c]; }
  slices[68] = want(); gpu.writeBuffer(slices); return go;
}
const pass = (n, k, camera) => ({ label: "otherwake shadows " + n, shader: "owCasts", target: "owShade" + n, camera, times: () => due[k], pipeline: { cullMode: "none" } });
export const passes = [pass(0, 0, owSun0), pass(1, 1, owSun1), pass(3, 2, owSun3)];
