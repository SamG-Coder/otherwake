// Which patches of meadow the eye can see. The blades themselves the graphics card works out.
import { kept, pics } from "./device.js";
import { link } from "./page/boot.js";
/** Cell, from, to, in metres: as in the game's grass.rs. */
const RINGS = [[0.105, 0, 15], [0.19, 15, 42], [0.46, 42, 118], [0.3, 0, 62]], MOST = 2048;
/** Pieces of six corners in a plant. */
export const PIECES = [5, 3, 1, 4];
export const patches = new Float32Array(2 * 4 * MOST), grown = [0, 0, 0, 0];
const high = (x, z) => { const u = Math.round((x / WORLD + 0.5) * 2048), v = Math.round((z / WORLD + 0.5) * 2048); return u < 0 || v < 0 || u > 2047 || v > 2047 ? 0 : pics.height[v * 2048 + u]; };
const WORLD = 4096;
export function grow() {
  const f = kept.frame, cx = f[64], cy = f[65], cz = f[66], indoors = f[107] > 0.5;
  for (let r = 0; r < 4; r++) {
    let n = 0; const [cell, near, far] = RINGS[r], side = cell * 16, half = side * 0.71 + 0.8, k = Math.ceil(far * 1.14 / side), x0 = Math.floor(cx / side), z0 = Math.floor(cz / side);
    if (!indoors && !(r === 2 && !link.quality)) for (let j = -k; j <= k; j++) for (let i = -k; i <= k; i++) {
      const x = (x0 + i + 0.5) * side, z = (z0 + j + 0.5) * side, dx = x - cx, dz = z - cz, d = Math.hypot(dx, dz);
      if (d - half > far * 1.14 || d + half < near * 0.89 || n >= MOST) continue;
      const dy = high(x, z) + 0.3 - cy, b = half + 1.2, a = dx * f[76] + dy * f[77] + dz * f[78]; if (a < -b) continue;
      if (Math.abs(dx * f[68] + dy * f[69] + dz * f[70]) > Math.max(a, 0) * f[71] + b * 1.6 || Math.abs(dx * f[72] + dy * f[73] + dz * f[74]) > Math.max(a, 0) * f[75] + b * 1.9) continue;
      const o = (r * MOST + n++) * 2; patches[o] = (x0 + i) * 16; patches[o + 1] = (z0 + j) * 16;
    }
    grown[r] = n;
  }
}
