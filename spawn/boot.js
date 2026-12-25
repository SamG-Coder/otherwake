// Otherwake on Spawn. Its rules run as they are, and Spawn draws what they ask for. A board speaks up when something breaks.
import { initSync, Loader, bake, parts, buttons } from "./otherwake.js";
import { canvas as glass, told, kept, drawn, cast } from "./device.js";
import { fill, tell } from "./owscene.js";
import { grow, grown, PIECES } from "./owmeadow.js";
import { codes } from "./owkeys.js";
import { link } from "./page/boot.js";
import * as web from "./page/browser.js";
import { heard, over } from "./page/dom.js";
import { sheet } from "./page/css.js";
import { styles, body } from "./page/sheets.js";
// Everybody plays a story of their own, and sees where the others are in theirs. All that is drawn belongs to this device alone.
room.maxPlayers = 8;
const board = spawn({ owmine: true, at: [0, 24, 24, 5], style: "position:absolute;z-index:9000;pointer-events:none;right:60px;bottom:8px;padding:8px;font:10px monospace;white-space:pre-wrap;max-width:460px;color:white;text-shadow:0 1px 2px black", text: "Otherwake: waking up" });
const here = [1, 0, 0, 0];
const things = { props: spawn({ at: here, owprops: { count: 0 } }), far: spawn({ at: here, owfar: { count: 0 } }), folk: spawn({ at: here, owfolk: { count: 0 } }), land: spawn({ at: here, owland: { count: 0 } }), water: spawn({ at: here, owwater: { count: 0 } }), parts: spawn({ at: here, owparts: { count: 0 } }), trails: spawn({ at: here, owtrails: { count: 0 } }), marks: spawn({ at: here, owmarks: { count: 0 } }), shapes: spawn({ at: here, owshapes: { count: 0 } }), over: spawn({ at: here, owover: { count: 1, x: 0.5, y: 0.5 } }) };
const eye = spawn({ camera: 1, at: [1, 0, 30, 0], rotation: [0, 0, 0], oweye: true });
/** Whoever throws a shadow stands where only the sun looks. */
const dark = [0, 1, 2, 3].map((c) => Object.fromEntries([["props", "owcastp"], ["folk", "owcastf"], ["land", "owcastl"], ["far", "owcasti"]].map(([n, k]) => [n, [k, spawn({ at: [[2, 3, 3, 4][c], 0, 0, 0], [k]: { count: 0, ring: c } })]])));
const meadow = [0, 1, 2, 3].map((r) => spawn({ at: here, [r === 3 ? "owflower" : "owgrass"]: { count: 0, ring: r } }));
/** How often a thing is drawn. The part may come later than the thing. */
const many = (t, k, n) => { if (t[k]) { if (t[k].count !== n) t[k].count = n; } else t[k] = { count: n }; };
/** Spawn looks from where the game looks. */
function look() {
  const f = kept.frame, [x, y, z] = f.subarray(64, 67), [fx, fy, fz] = f.subarray(76, 79), [rx, ry, rz] = f.subarray(68, 71);
  const turn = Math.atan2(-fx, -fz), tilt = Math.asin(Math.max(-1, Math.min(1, fy)));
  // Which way right would be with a level head, and up from there.
  const lx = Math.cos(turn), lz = -Math.sin(turn), ux = -lz * fy, uy = lz * fx - lx * fz, uz = lx * fy;
  eye.at.x = x; eye.at.y = y; eye.at.z = z;
  eye.rotation.x = tilt; eye.rotation.y = turn; eye.rotation.z = Math.atan2(rx * ux + ry * uy + rz * uz, rx * lx + rz * lz);
  eye.camera = 2 * Math.atan(f[75]);
}
const tour = null; /*TOUR*/
const lines = [];
/** While it wakes the board says how far it is, then only what went wrong. For whoever builds this: `CHATTY`. */
const CHATTY = false, wrong = () => lines.filter((l) => /^!|^PAGE|FAILED/.test(l)).slice(-3);
const say = (s) => { lines.push(s); board.text = (CHATTY ? lines : wrong()).join("\n"); };
const t0 = performance.now(), ms = () => Math.round(performance.now() - t0);
let game = null, frames = 0, spent = 0, worst = 0, calls = 0, shown = 0;

const unzip = async (bytes) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
/** Base64 back into bytes. */
function plain(text) {
  const of = new Uint8Array(256).fill(255), out = new Uint8Array((text.length * 3) >> 2);
  [..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"].forEach((c, i) => (of[c.charCodeAt(0)] = i));
  let n = 0, have = 0, bits = 0;
  for (let i = 0; i < text.length; i++) {
    const v = of[text[i]];
    if (v === 255) continue;
    bits = ((bits << 6) | v) & 0xffffff; have += 6;
    if (have >= 8) { have -= 8; out[n++] = (bits >> have) & 255; }
  }
  return out.subarray(0, n);
}
/** Every piece, made by some threads. What a thread leaves undone is made here. */
async function pieces(module, n, step) {
  const made = new Array(n).fill(null), todo = [...made.keys()];
  const threads = Math.max(1, Math.min(4, (globalThis.navigator?.hardwareConcurrency || 4) - 1));
  let trouble = "", done = 0;
  await Promise.all(Array.from({ length: threads }, () => new Promise((over) => {
    let w = null, i, timer = 0;
    const leave = (why) => { if (why) { trouble = why; if (i !== undefined) todo.push(i); } clearTimeout(timer); w?.terminate(); over(); };
    try { w = new Worker("baker.js", { type: "module" }); } catch (e) { return leave(String(e)); }
    const next = () => { i = todo.shift(); if (i === undefined) return leave(); clearTimeout(timer); timer = setTimeout(() => leave("a thread fell silent"), 30000); w.postMessage({ i }); };
    w.onerror = (e) => leave(e.message || "a thread did not start");
    w.onmessage = ({ data }) => { if (data.failed) return leave(data.failed); if (data.bytes) { made[data.i] = data.bytes; step(++done / n); } next(); };
    timer = setTimeout(() => leave("a thread did not answer"), 25000);
    w.postMessage({ module });
  })));
  const left = made.filter((m) => !m).length;
  for (let i = 0; i < n; i++) if (!made[i]) { made[i] = bake(i, 1); await new Promise((go) => setTimeout(go)); }
  say(`${n} pieces made at ${ms()} ms, ${n - left} of them by ${threads} threads${trouble ? " (" + trouble + ")" : ""}`);
  return made;
}
async function start(progress) {
  progress(0.02);
  const text = await files.bytes("otherwake.wasm.gz.base64.txt");
  if (!text) throw new Error("the code did not arrive");
  const packed = plain(text);
  const code = await unzip(packed);
  const module = await WebAssembly.compile(code);
  initSync({ module });
  say(`code: ${(packed.length / 1e6).toFixed(2)} MB packed, ${(code.length / 1e6).toFixed(2)} MB unpacked, ready at ${ms()} ms`);
  progress(0.08);
  const n = parts(), made = await pieces(module, n, (f) => progress(0.08 + 0.6 * f));
  const loader = await Loader.start(glass(1280, 720), 1280, 720, 2, 1);
  for (let i = 0; i < n; i++) { loader.part(i, made[i]); made[i] = null; }
  loader.paint();
  while (loader.chore());
  const g = loader.finish();
  say(`world built at ${ms()} ms: ${told.shaders} shaders, ${told.pipelines} pipelines, ${told.textures} textures, ${told.buffers} buffers`);
  fill(await unzip(plain(await files.bytes("otherwake.pics.gz.base64.txt"))));
  const paces = g.scale.bind(g); g.scale = (s) => { link.ease = s; paces(s); };
  // An upload while somebody plays wakes a new world, which stands at the title. A page from before must not keep that as its story.
  const life = ++link.life, says = g.command.bind(g); let titled = true;
  g.command = (line) => { if (line === "store" && (life !== link.life || titled)) return '""'; if (/^title\b/.test(line)) titled = line !== "title 0"; else if (/^(load|new|past)\b/.test(line)) titled = false; return says(line); };
  const paints = g.draw.bind(g);
  g.draw = (dt) => {
    paints(dt); look(); grow(); tell(); frames++;
    dark.forEach((d, c) => { for (const n in d) many(d[n][1], d[n][0], cast[c][n]); }); meadow.forEach((t, r) => many(t, r === 3 ? "owflower" : "owgrass", grown[r] * PIECES[r]));
    many(things.props, "owprops", drawn.props); many(things.far, "owfar", drawn.far); many(things.folk, "owfolk", drawn.folk);
    many(things.land, "owland", drawn.land); many(things.parts, "owparts", drawn.parts); many(things.trails, "owtrails", Math.ceil(drawn.trails / 384)); many(things.marks, "owmarks", drawn.marks); many(things.shapes, "owshapes", drawn.shapes); many(things.water, "owwater", drawn.land ? 1 : 0);
  };
  progress(1);
  return { game: game = g, buttons: (link.names = buttons().split(" ")) };
}
link.raise = start;
heard.by = (t) => { if (lines.length < 30) say("! " + t); };
// ------------------------------------------------------------ The page
sheet(styles + "\nhtml,body,#view{background:none !important}\n@media (max-width: 560px) and (orientation: portrait) { .touch .pausebox, .touch .system, .touch .chart { width: calc(100vw - 58px); margin-right: 50px; } }\n@media (orientation: landscape) { .touch .chart { height: calc(100vh - 0.8rem); grid-template: minmax(0, 1fr) / calc(100vh - 0.8rem) 20rem; } .touch .paper { width: 100%; height: 100%; } }");
web.document.body.innerHTML = body;
web.document.addEventListener("fullscreenchange", () => {});
/** The thing of whoever plays here. It comes a moment after the room. */
let mine = null, begun = false, turned = 0, tilted = 0;
const own = () => { if (!me) return null; for (const t of having("owkeys", "owsave")) if (t.player === me) return t; return null; };
const again = new Map();
/** What a pixel of the mouse turns an aim by: lib/input's 0.0006, times our sensitivity of 3. */
const TURN = 0.0018;
function hands(now) {
  const k = mine.owkeys;
  for (const c of codes) { const b = k[c]; if (b.pressed) { again.set(c, now + 0.45); web.key(c, true); } else if (b.held && again.has(c) && now >= again.get(c)) { again.set(c, now + 0.04); web.key(c, true, true); } if (b.released) { again.delete(c); web.key(c, false); } }
  // Spawn turns an aim with the mouse it holds: how far, back in pixels.
  const a = k.aim, dx = -(a.turn - turned) / TURN, dy = -(a.tilt - tilted) / TURN; a.turn = turned = 0; a.tilt = tilted = 0;
  const want = !!web.mouse.wants; if (a.locked !== want && (want || web.mouse.is)) a.locked = want; web.grips(want && a.locked && !pointer.touch);
  web.point(pointer, pointers, dx || pointer.dx || 0, dy || pointer.dy || 0);
}
let slow = 0;
/** The others in this room: the number the game knows them by, and their last word. */
const others = new Map();
let told_at = 0, met = 0;
function neighbours(now) {
  if (!game || now - told_at < 0.1) return;
  told_at = now;
  const word = game.command("who");
  if (mine.owseen && mine.owseen.word !== word) mine.owseen.word = word;
  for (const o of others.values()) o.here = false;
  for (const t of having("owseen")) {
    const p = t.player, word = p && p !== me && t.owseen.word;
    if (!word) continue;
    let o = others.get(p); if (!o) others.set(p, (o = { n: ++met, word: "" }));
    o.here = true;
    if (o.word !== word || o.game !== game) { o.word = word; o.game = game; game.command(`guest ${o.n} ${word} ${p.name || "Traveller"}`); }
  }
  for (const [p, o] of others) if (!o.here) { others.delete(p); game.command(`guest ${o.n}`); }
}
on("frame", (now, dt) => {
  // Spawn may lead the player into another room while the page wakes, and then their thing is another one.
  if (!mine?.owkeys?.aim || !mine.owsave || mine.player !== me) { mine = own(); if (!mine?.owkeys?.aim || !mine.owsave) { mine = null; return; } web.keeps((t) => { if (mine?.owsave) mine.owsave.data = t; }, mine.owsave.data); mine.owkeys.aim.locked = false; }
  web.performance.t = now * 1000;
  const s = canvas.safeArea, r = Math.min(globalThis.devicePixelRatio || 1, 2);
  web.measure(Math.round(canvas.width), Math.round(canvas.height), r, s ? [s[0], s[1], s[2], s[3]] : [0, 0, canvas.width, canvas.height], !!pointer.touch);
  if (!begun) { begun = true; say(`page asked for at ${ms()} ms`); import("./page/main.js").then(() => say(`page came at ${ms()} ms`), (e) => say("PAGE: " + (e?.stack || e))); }
  const t = performance.now(); hands(now); web.turn(); neighbours(now); const o = things.over.owover; if (o) { if (o.x !== over.x) o.x = over.x; if (o.y !== over.y) o.y = over.y; } tour?.(game, frames, web);
  const took = performance.now() - t; spent += took; calls++; worst = Math.max(worst, took); slow = Math.max(slow, web.told.ms);
  if (now - shown < 1) return;
  shown = now; if (!CHATTY) { const t = wrong().join("\n"); if (board.text !== t) board.text = t; } else board.text = [...lines.slice(-4), `${calls} frames, ${(spent / calls).toFixed(1)} ms on average, ${worst.toFixed(0)} at worst, the page ${slow.toFixed(0)} at worst; ${web.told.boxes} boxes, ${web.told.made} made, ${web.told.rounds} rounds; pointer ${Math.round(pointer.x)} ${Math.round(pointer.y)}, held ${web.mouse.is}`, `${drawn.props} props, ${drawn.far} far, ${drawn.folk} folk, ${drawn.land} land, ${drawn.lost} lost, ${drawn.parts} sparks, ${drawn.trails} trails, ${drawn.marks} marks, ${drawn.shapes} shapes; shade ${cast.map((c) => `${c.props}/${c.folk}/${c.land}/${c.far}`).join(" ")}; grass ${grown.join(" ")}`, ...web.trace, web.document.querySelectorAll("button").slice(0, 6).map((b) => { const r = b.getBoundingClientRect(); return `${b.textContent.trim().slice(0, 9)} ${Math.round(r.left)} ${Math.round(r.top)} ${Math.round(r.width)}x${Math.round(r.height)}`; }).join("; ")].join("\n");
  worst = slow = spent = calls = 0;
});
