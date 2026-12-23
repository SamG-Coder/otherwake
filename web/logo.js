// The name of the game, drawn: a ring with Claude's spark in it, a sword for a T, and the second
// half of the word in the colour of a morning. Capitals are 100 high; y grows downwards.
const STEM = (x) => `M${x} 0h33l-8 6v88l8 6h-33l8-6v-88Z`;
const E = (x) => `M${x} 0h60l3 23h-5q-3-16-18-16h-15v37h13q8 0 9-9h4v27h-4q-1-10-9-10h-13v41h18q14 0 18-18h5l-4 25h-62l8-6v-88Z`;
const at = (x, d) => `<g transform="translate(${x} 0)">${d}</g>`;
const p = (d, more = '') => `<path fill-rule="evenodd" d="${d}" ${more}/>`;

const O = p('M52-4C83-4 104 19 104 50S83 104 52 104 0 81 0 50 21-4 52-4ZM52 5C35 5 21 23 21 50s14 45 31 45 31-18 31-45S69 5 52 5Z');
const T = p('M34-7V-29a7.500 7.500 0 1 1 8 0V-7H76L80 16q-5-10-20-10H49L47 101 38 124 29 101 27 6H16Q1 6-4 16L0-7Z');
const H = p(`${STEM(0)}${STEM(47)}M25 46h30v8h-30Z`);
const R = p('M0 0h39c20 0 29 11 29 26 0 13-8 22-21 25l24 38q5 8 13 11h-24l-28-46h-7v40l8 6h-33l8-6v-88ZM25 7v40h9c10 0 15-7 15-21s-5-19-15-19Z');
const W = p('M-5 0h34l-7 6 20 62 15-46-5-16-6-6h33l-6 6 19 62 15-60-9-8h26l-8 8-27 96h-5l-22-66-22 66h-5L6 6Z');
const A = p('M44-6h5L84 93l9 7H57l8-7-7-21H31l-7 21 9 7H1l10-7ZM44 27 33 65h23Z');
const K = p(`${STEM(0)}M25 53 61 7l-8-7h27l-10 7-28 34 32 49q6 8 15 10h-26L33 52l-8 10Z`);
const RAYS = [0, 1, 2, 3, 4, 5, 6, 7].map((k) => {
  const a = (k * Math.PI) / 4;
  const r = k % 2 ? 20 : 25;
  return `M${(52 + Math.sin(a) * r).toFixed(1)} ${(50 - Math.cos(a) * r).toFixed(1)}L${(52 + Math.sin(a) * 7.5).toFixed(1)} ${(50 - Math.cos(a) * 7.5).toFixed(1)}`;
}).join('');

const LETTERS = [[O, 104], [T, 88], [H, 80], [at(0, p(E(0))), 65], [R, 84], [W, 114], [A, 92], [K, 86], [at(0, p(E(0))), 65]];
let x = 0;
const placed = LETTERS.map(([d, w], i) => {
  const g = at(x + (i === 1 ? 6 : 0), d);
  x += w + 11 + (i === 1 ? 4 : 0) - (i === 5 ? 9 : 0);
  return g;
});
const LONG = x - 11;
let used = 0;
/** The finished drawing. Every copy needs names of its own for its colours. */
export function logo() {
  const n = ++used;
  return `<svg class="logo" viewBox="-14 -48 ${LONG + 28} 184" aria-hidden="true">
<defs><linearGradient id="lo-a${n}" x1="0" y1="-30" x2="0" y2="112" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#fff"/><stop offset=".55" stop-color="#f3f7ff"/><stop offset="1" stop-color="#a9c4ea"/></linearGradient>
<linearGradient id="lo-b${n}" x1="0" y1="-10" x2="0" y2="108" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#fff3d6"/><stop offset=".45" stop-color="#ffc48f"/><stop offset="1" stop-color="#ea6a3c"/></linearGradient></defs>
<g class="ink">${placed.join('')}</g><g fill="url(#lo-a${n})">${placed.slice(0, 5).join('')}</g><g fill="url(#lo-b${n})">${placed.slice(5).join('')}</g>
<path class="fuller" d="M${104 + 11 + 6 + 38} 12V104"/><g class="ray"><path class="ink" d="${RAYS}"/><path d="${RAYS}"/></g></svg>`;
}
