// Cuts, levels and packs the recordings for the page: node tools/sound/pack.mjs <folder with b/*/out> [speech.json with cuts]
// Leaves web/audio: index.json, fx.bin (all effects), loop-*.mp3, music-*.mp3 and v*.bin (the voices, in the order of the story).
import { spawn } from 'node:child_process';
import { cpus } from 'node:os';
import { mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const from = process.argv[2];
const here = (p) => new URL(p, import.meta.url);
const out = here('../../web/audio/');
const RATE = 44100;
const read = (p) => JSON.parse(readFileSync(p, 'utf8'));
const levels = read(here('levels.json'));

/** Where every recording is: 'fx/swing' → path. */
const found = new Map();
for (const b of readdirSync(join(from, 'b'))) for (const kind of ['fx', 'loop', 'music', 'say']) {
  const d = join(from, 'b', b, 'out', kind);
  if (existsSync(d)) for (const f of readdirSync(d)) if (f.endsWith('.wav')) found.set(`${kind}/${f.slice(0, -4)}`, join(d, f));
}

const run = (args, input) => new Promise((ok, no) => {
  const p = spawn('ffmpeg', ['-v', 'error', ...args], { stdio: ['pipe', 'pipe', 'inherit'] });
  const parts = [];
  p.stdout.on('data', (d) => parts.push(d));
  p.on('close', (c) => (c ? no(new Error(`ffmpeg ${args.join(' ')}`)) : ok(Buffer.concat(parts))));
  p.stdin.on('error', () => {});
  p.stdin.end(input);
});
/** Several at a time. */
async function each(list, go) {
  const todo = [...list.entries()];
  await Promise.all(Array.from({ length: Math.max(2, Math.min(8, cpus().length - 2)) }, async () => {
    for (let x; (x = todo.shift()); ) await go(x[1], x[0]);
  }));
}
async function load(path, channels) {
  const b = await run(['-i', path, '-f', 'f32le', '-ac', channels, '-ar', RATE, '-']);
  const all = new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + (b.length & ~3)));
  return Array.from({ length: channels }, (_, c) => Float32Array.from({ length: Math.floor(all.length / channels) }, (_, i) => all[i * channels + c]));
}
function mp3(chans, kbps, rate = RATE) {
  const n = chans[0].length;
  const all = new Float32Array(n * chans.length);
  chans.forEach((b, c) => { for (let i = 0; i < n; i++) all[i * chans.length + c] = b[i]; });
  return run(['-f', 'f32le', '-ac', chans.length, '-ar', RATE, '-i', '-', '-ar', rate, '-b:a', `${kbps}k`, '-map_metadata', '-1', '-id3v2_version', '0', '-f', 'mp3', '-'], Buffer.from(all.buffer));
}

/** Loudest twelfth of a second, roughly as an ear weighs it, in decibels. */
function loudness(chans, window = 1 / 12) {
  const n = Math.round(RATE * window);
  const parts = chans.map((b) => {
    const kh = 1 - Math.exp((-2 * Math.PI * 62) / RATE), ks = 1 - Math.exp((-2 * Math.PI * 1500) / RATE);
    let a = 0, s = 0;
    return Float32Array.from(b, (x) => { a += (x - a) * kh; const h = x - a; s += (h - s) * ks; return h + (h - s) * 0.55; });
  });
  let sum = 0, most = 0;
  for (let i = 0; i < parts[0].length; i++) {
    for (const p of parts) { sum += p[i] * p[i]; if (i >= n) sum -= p[i - n] * p[i - n]; }
    most = Math.max(most, sum);
  }
  return 10 * Math.log10(most / (Math.min(n, parts[0].length) * parts.length) + 1e-12);
}
/** The middle of how loud it is, second by second: for things that go on. */
function steady(chans) {
  const l = [];
  for (let i = 0; i + RATE <= chans[0].length; i += RATE) l.push(loudness(chans.map((b) => b.subarray(i, i + RATE)), 1));
  return l.sort((a, b) => a - b)[Math.floor(l.length * 0.7)];
}
/** To this loudness. Whatever would be cut off is bent instead. */
function level(chans, now, db) {
  const g = 10 ** ((db - now) / 20);
  for (const b of chans) for (let i = 0; i < b.length; i++) { const x = b[i] * g, a = Math.abs(x); b[i] = a < 0.7 ? x : Math.sign(x) * (0.7 + 0.25 * Math.tanh((a - 0.7) / 0.25)); }
  return chans;
}
/** Without the silence around it. */
function trim(chans, a, b, under, before = 0.004, after = 0.03) {
  let top = 0;
  for (const c of chans) for (let i = a; i < b; i++) top = Math.max(top, Math.abs(c[i]));
  const loud = top * 10 ** (-under / 20);
  const on = (i) => chans.some((c) => Math.abs(c[i]) > loud);
  let i = a, j = b - 1;
  while (i < j && !on(i)) i++;
  while (j > i && !on(j)) j--;
  i = Math.max(0, i - Math.round(before * RATE)); j = Math.min(chans[0].length, j + Math.round(after * RATE));
  const parts = chans.map((c) => c.slice(i, j)), n = j - i, up = Math.round(0.002 * RATE), down = Math.min(n >> 1, Math.round(0.025 * RATE));
  for (const p of parts) { for (let k = 0; k < up; k++) p[k] *= k / up; for (let k = 0; k < down; k++) p[n - 1 - k] *= k / down; }
  return { parts, top };
}

/** The separate sounds in a run: each begins well above the quiet before it and lasts until the next. */
function pieces(chans) {
  const step = Math.round(RATE * 0.01), e = [];
  for (let i = 0; i + step <= chans[0].length; i += step) { let m = 0; for (const c of chans) for (let k = i; k < i + step; k++) m = Math.max(m, Math.abs(c[k])); e.push(20 * Math.log10(m + 1e-6)); }
  const top = [...e].sort((a, b) => b - a)[Math.floor(e.length * 0.03)], starts = [];
  for (let i = 0; i < e.length; i++) {
    const before = Math.min(...e.slice(Math.max(0, i - 12), i + 1));
    if (e[i] > top - 14 && e[i] > before + 12 && (!starts.length || i - starts.at(-1) > 32)) starts.push(i);
  }
  return starts.map((s, k) => [Math.max(0, s - 3) * step, Math.min(chans[0].length, ((starts[k + 1] ?? s + 160) - 4) * step)]).filter(([a, b]) => b - a > RATE * 0.05);
}

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const index = { fx: {}, loop: [], music: [], packs: 0, voice: {} };

// ---- Effects
const plan = read(join(from, 'fx.json'));
const cuts = [], weak = [];
await each(plan, async (j) => {
  const name = j.out.slice(3), path = found.get(j.out);
  if (!path) return weak.push(`${name} is missing`);
  const all = await load(path, 2);
  const made = [];
  for (let k = 0; k < j.takes; k++) {
    const a = Math.max(0, Math.round((k * j.slot - (k ? 0.03 : 0)) * RATE)), b = Math.min(all[0].length, j.takes === 1 ? all[0].length : Math.round(((k + 1) * j.slot - 0.03) * RATE));
    if (b - a > RATE * 0.05) made.push(trim(all, a, b, 46));
  }
  // A run of them, one after another: cut wherever it is quiet.
  if (found.has(`${j.out}~run`)) {
    const run = await load(found.get(`${j.out}~run`), 2);
    for (const [a, b] of pieces(run)) made.push(trim(run, a, b, 40));
  }
  const top = Math.max(...made.map((m) => m.top));
  const good = made.filter((m) => m.top > top * 0.2 && m.top > 0.003);
  if (good.length < made.length) weak.push(`${name}: ${made.length - good.length} of ${made.length} takes are empty`);
  if (!good.length) return;
  for (const [k, m] of good.entries()) {
    const now = loudness(m.parts);
    cuts.push({ name, k, long: m.parts[0].length / RATE, data: await mp3(level(m.parts, now, levels.fx[name] ?? -21), 96) });
  }
});
cuts.sort((a, b) => a.name.localeCompare(b.name) || a.k - b.k);
let at = 0;
for (const c of cuts) { (index.fx[c.name] ??= []).push([at, c.data.length]); at += c.data.length; }
writeFileSync(new URL('fx.bin', out), Buffer.concat(cuts.map((c) => c.data)));

// ---- What goes on: the surroundings and the music. The page lets the end run into the beginning.
await each([...found].filter(([k]) => /^(loop|music)\//.test(k)), async ([k, path]) => {
  const [kind, name] = k.split('/');
  const all = await load(path, 2);
  const { parts } = trim(all, 0, all[0].length, 42, 0.01, 0.05);
  const data = await mp3(level(parts, steady(parts), kind === 'music' ? -19 : (levels.loop[name] ?? -26)), kind === 'music' ? 128 : 96);
  index[kind].push(name);
  writeFileSync(new URL(`${kind}-${name}.mp3`, out), data);
});
index.loop.sort(); index.music.sort();

// ---- Voices
const says = existsSync(join(from, 'cuts.json')) ? read(join(from, 'cuts.json')) : [];
const spoken = [];
const open = new Map();
await each(says, async (l, i) => {
  const path = found.get(l.take);
  if (!path) return;
  if (!open.has(l.take)) open.set(l.take, load(path, 1));
  const all = await open.get(l.take);
  const { parts } = trim(all, Math.max(0, Math.round((l.a - 0.06) * RATE)), Math.min(all[0].length, Math.round((l.b + 0.12) * RATE)), 40, 0.02, 0.08);
  spoken.push({ i, l, data: await mp3(level(parts, loudness(parts, 0.4), l.face === 'shout' ? -15 : -17), 48, 24000) });
});
spoken.sort((a, b) => a.i - b.i);
/** The page finds a line by its words. The same words from two people get the name in front. */
const fnv = (s) => { let h = 0x811c9dc5; for (const c of new TextEncoder().encode(s)) h = Math.imul(h ^ c, 0x01000193) >>> 0; return h.toString(36); };
const twice = new Map();
for (const { l } of spoken) twice.set(l.key, (twice.get(l.key) ?? 0) + 1);
let pack = [], size = 0, of = '';
const close = () => { if (pack.length) writeFileSync(new URL(`v${index.packs++}.bin`, out), Buffer.concat(pack)); pack = []; size = 0; };
for (const { l, data } of spoken) {
  if (size > 420e3 || l.group !== of) close();
  of = l.group;
  const key = fnv(twice.get(l.key) > 1 ? `${l.who}|${l.key}` : l.key);
  if (index.voice[key]) throw new Error(`Two lines with one number: ${l.key}`);
  index.voice[key] = [index.packs, size, data.length];
  pack.push(data); size += data.length;
}
close();
/** The packs that are needed at any moment: what is shouted in a fight. */
index.early = [...new Set(spoken.filter(({ l }) => l.group === 'fight').map(({ l }) => index.voice[fnv(twice.get(l.key) > 1 ? `${l.who}|${l.key}` : l.key)][0]))];
writeFileSync(new URL('index.json', out), JSON.stringify(index));
const total = readdirSync(out).reduce((n, f) => n + statSync(new URL(f, out)).size, 0);
console.log(`${cuts.length} effects for ${Object.keys(index.fx).length} names (${(at / 1e6).toFixed(1)} MB), ${index.loop.length} surroundings, ${index.music.length} pieces, ${spoken.length} lines in ${index.packs} packs, ${(total / 1e6).toFixed(1)} MB in all`);
if (weak.length) console.log(weak.join('\n'));
const long = cuts.filter((c) => c.long > 3.5).map((c) => `${c.name} ${c.long.toFixed(1)}`);
if (long.length) console.log('Long:', long.join(', '));
