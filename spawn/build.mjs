// Puts Otherwake for Spawn into the clone of a Spawn game: node spawn/build.mjs <folder>
import { readFileSync, writeFileSync, copyFileSync } from 'node:fs';
import { mkdirSync, readdirSync, rmSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { gzipSync } from 'node:zlib';
const out = process.argv[2]; if (!out) throw new Error('Which folder?');
const at = (p) => new URL(p, import.meta.url);
let js = readFileSync(at('../dist/otherwake.js'), 'utf8').replace(/\r\n/g, '\n');
const swap = (a, b) => { if (js.split(a).length !== 2) throw new Error('Not there exactly once: ' + a); js = js.replace(a, () => b); };
// The page it is given is ours, and it fetches nothing by itself.
swap("typeof globalThis === 'undefined' ? undefined : globalThis", 'page');
swap("typeof self === 'undefined' ? undefined : self", 'page');
swap("typeof window === 'undefined' ? undefined : window", 'page');
const a = js.indexOf('async function __wbg_load('), b = js.indexOf('function initSync('), c = js.indexOf('async function __wbg_init(');
if (a < 0 || b < a || c < b) throw new Error('The glue looks different than expected');
js = js.slice(0, a) + js.slice(b, c) + 'export { initSync };\n';
writeFileSync(`${out}/otherwake.js`, `// Made by wasm-bindgen from Otherwake's Rust. Do not edit.\nimport { page } from "./device.js";\n${js}`);
// A Spawn game's folder carries text only, so the packed code goes in as base64.
writeFileSync(`${out}/otherwake.wasm.gz.base64.txt`, gzipSync(readFileSync(at('../dist/otherwake_bg.wasm')), { level: 9 }).toString('base64').replace(/.{1,120}/g, '$&\n'));
import { carry } from './wgsl.mjs';
const wgsl = carry([['common'], ['brdf'], ['cel'], ['lighting', { fs: 'lit_up' }], ['materials'], ['skybox'], ['post'], ['terrain', { fs: 'fs_land', VOut: 'LandOut', VIn: 'LandIn' }], ['scene'], ['face'], ['impostor'], ['grass'], ['grass_draw', { VOut: 'BladeOut', vs: 'vs_blade', fs: 'fs_blade' }], ['fx'], ['water']],
  ['prop', 'person', 'land', 'lake', 'background', 'shine_on', 'fs', 'fs_ink', 'fs_land', 'distant', 'fs_imp', 'spark', 'fs_part', 'trail', 'fs_ribbon', 'mark', 'fs_mark', 'glow_shape', 'fs_shape', 'fx_out', 'finish', 'cast_prop', 'cast_person', 'cast_land', 'cast_far', 'cast_leaf', 'cast_card', 'blade', 'fs_blade', 'fs_flower'], readFileSync(at('look.wgsl'), 'utf8').replace(/\r\n/g, '\n'));
/** The same pictures at half their size. */
const half = (b, w, h, n) => { const o = Buffer.alloc(b.length / 4); for (let l = 0, p = 0; l < n; l++) for (let y = 0; y < h; y += 2) for (let x = 0; x < w; x += 2) for (let c = 0; c < 4; c++) { const q = ((l * h + y) * w + x) * 4 + c; o[p++] = (b[q] + b[q + 4] + b[q + w * 4] + b[q + w * 4 + 4] + 2) >> 2; } return o; };
const pack = Buffer.concat(['noise-2d', 'clouds', 'surface-albedo', 'surface-normal', 'impostor-albedo', 'impostor-normal'].map((f) => { const b = readFileSync(at(`pics/${f}.bin`)); return f === 'impostor-normal' ? half(b, 512, 256, 12) : b; }));
writeFileSync(`${out}/otherwake.pics.gz.base64.txt`, gzipSync(pack, { level: 9 }).toString('base64').replace(/.{1,120}/g, '$&\n'));
writeFileSync(`${out}/owscene.js`, readFileSync(at('owscene.js'), 'utf8').replace('/*OTHERWAKE*/', () => '\n' + wgsl + '\n'));
for (const f of ['boot.js', 'plain.js', 'baker.js', 'owkeys.js', 'owsave.js', 'owseen.js', 'device.js', 'look.js', 'owprops.js', 'owfolk.js', 'owland.js', 'owwater.js', 'oweye.js', 'owfar.js', 'owover.js', 'owparts.js', 'owtrails.js', 'owmarks.js', 'owshapes.js', 'owcastp.js', 'owcastf.js', 'owcastl.js', 'owcasti.js', 'owshade.js', 'owmeadow.js', 'owmine.js']) copyFileSync(at(f), `${out}/${f}`);
// The meadow: 256 plants in a patch, in pieces of six corners.
for (const [name, named, paint] of [['owgrass', 'Grass', 'ow_fs_blade'], ['owflower', 'Wildflowers', 'ow_fs_flower']]) writeFileSync(`${out}/${name}.js`, readFileSync(at('grass.txt'), 'utf8').replace(/NAMED/g, named).replace(/NAME/g, name).replace(/PAINT/g, paint));
// The game's own page: its files as they are, but with a browser that is ours.
const web = (f) => readFileSync(at('../web/' + f), 'utf8').replace(/\r\n/g, '\n');
mkdirSync(`${out}/page`, { recursive: true });
for (const f of readdirSync(at('page/'))) copyFileSync(at('page/' + f), `${out}/page/${f}`);
const GLOBALS = ['document', 'window', 'localStorage', 'navigator', 'matchMedia', 'getComputedStyle', 'requestAnimationFrame', 'cancelAnimationFrame', 'location', 'history', 'screen', 'innerWidth', 'innerHeight', 'devicePixelRatio', 'visualViewport', 'addEventListener', 'removeEventListener', 'dispatchEvent', 'KeyboardEvent', 'Event', 'HTMLButtonElement', 'HTMLInputElement', 'HTMLTextAreaElement', 'HTMLElement', 'Element', 'scrollTo', 'getSelection', 'console', 'performance'];
/** The few places where Spawn wants something else than a browser. Each has to be there exactly once. */
const OTHER = {
  // Tab belongs to Spawn.
  'keys.js': [["A('system', 'The System', 'Aldovic and menus', ['Tab', null], 'Tab')", "A('system', 'The System', 'Aldovic and menus', ['KeyG', null], 'Tab')"]],
  // The recordings lie there as text or in Spawn's own store.
  'store.js': [["  const r = await fetch(new URL(`./audio/${name}`, import.meta.url));\n  if (!r.ok) throw new Error(`${name}: ${r.status}`);\n  return new Uint8Array(await r.arrayBuffer());\n", '  if (STORED[name]) {\n    const b = await files.bytes(STORED[name]);\n    if (!b?.length) throw new Error(`${name} did not arrive`);\n    return b;\n  }\n  const text = await files.bytes(`audio/${name}.txt`);\n  if (!text) throw new Error(`${name} did not arrive`);\n  return plain(text);\n'], ['/** One file of', 'import { plain } from "../plain.js";\nimport { STORED } from "./stored.js";\n/** One file of']],
};
for (const f of readdirSync(at('../web/')).filter((f) => f.endsWith('.js') && !['boot.js', 'worker.js'].includes(f))) {
  let s = web(f);
  for (const [a, b] of OTHER[f] ?? []) { if (s.split(a).length !== 2) throw new Error(`${f}: not there exactly once: ${a}`); s = s.replace(a, () => b); }
  const code = s.replace(/^\s*(\/\/|\*|\/\*).*$/gm, ''), uses = GLOBALS.filter((g) => new RegExp(`(?<![.\\w$'"-])${g}(?![\\w$'":-])`).test(code));
  writeFileSync(`${out}/page/${f}`, `// Otherwake's web/${f}, copied by spawn/build.mjs. Do not edit.\n${uses.length ? `import { ${uses.join(', ')} } from "./browser.js";\n` : ''}${s}`);
}
// The recordings, in lines of base64. What is gone from the game goes from there as well.
const text = (b) => b.toString('base64').replace(/.{1,120}/g, '$&\n');
rmSync(`${out}/audio`, { recursive: true, force: true });
mkdirSync(`${out}/audio`, { recursive: true });
// Music and surroundings are too big for that: `spawn upload` in the clone puts each into the game's store, under the sum of its bytes.
const stored = {};
for (const f of readdirSync(at('../web/audio/'))) {
  const b = readFileSync(at('../web/audio/' + f));
  if (f.endsWith('.mp3')) stored[f] = `cdn/value.${createHash('sha256').update(b).digest('hex')}.mp3`;
  else writeFileSync(`${out}/audio/${f}.txt`, text(b));
}
writeFileSync(`${out}/page/stored.js`, `// Where the longer recordings lie, written by spawn/build.mjs. Do not edit.\nexport const STORED = {\n${Object.entries(stored).map(([k, v]) => `  "${k}": "${v}",\n`).join('')}};\n`);
for (const f of ['choir.js', 'synth.js']) rmSync(`${out}/page/${f}`, { force: true });
const html = web('index.html'), body = html.slice(html.indexOf('<body>') + 6, html.indexOf('<script type="module"'));
writeFileSync(`${out}/page/sheets.js`, `// Otherwake's style sheets and the skeleton of its page, copied by spawn/build.mjs. Do not edit.\nexport const styles = ${JSON.stringify(['style.css', 'past.css', 'fate.css', 'touch.css'].map(web).join('\n'))};\nexport const body = ${JSON.stringify(body)};\n`);
console.log('shader text', wgsl.length);
