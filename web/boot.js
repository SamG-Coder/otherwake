// Loads the game. Workers make the land, the leaves and the characters, the
// graphics card compiles its programs side by side, and this thread mostly
// waits, so that the page never freezes.
import init, * as core from './otherwake.js';
import { handheld } from './keys.js';

/** Lets the page paint and stay responsive between two long steps. */
const breath = () =>
  new Promise((go) => {
    // A page nobody looks at gets no animation frames, so a clock runs along.
    requestAnimationFrame(() => setTimeout(go));
    setTimeout(go, 60);
  });

/**
 * The Rust side creates its pipelines one after another and the first frame
 * would wait for all of them: many seconds of a frozen page. So each creation
 * hands back a stand-in at once, the browser compiles all of them side by side,
 * and the passes get the real thing.
 */
let jobs = null;
function hurry() {
  const first = !jobs;
  jobs = [];
  jobs.open = true;
  if (!first) return jobs;
  for (const kind of ['Render', 'Compute']) {
    const make = `create${kind}Pipeline`;
    const now = GPUDevice.prototype[make];
    GPUDevice.prototype[make] = function (d) {
      if (!jobs.open) return now.call(this, d);
      // `now` is for whoever cannot wait, or for when the quick way failed.
      const it = { real: null, now: () => (it.real ??= now.call(this, d)) };
      jobs.push(this[make + 'Async'](d).then((p) => (it.real ??= p), (e) => console.error(`Pipeline ${d.label}:`, e.message)));
      return it;
    };
  }
  for (const pass of [GPURenderPassEncoder, GPUComputePassEncoder, GPURenderBundleEncoder]) {
    const set = pass.prototype.setPipeline;
    pass.prototype.setPipeline = function (p) {
      set.call(this, p.real ?? p.now?.() ?? p);
    };
  }
  return jobs;
}

/** On a small screen nobody can tell bigger triangles from small ones, and there are far fewer of them to make, keep and draw. */
const rough = handheld ? 1.35 : 1;

/** Bakes all the pieces in workers and puts them into `made`. Whoever fails leaves the piece to the others. */
function bakery(module, made, step) {
  // Every worker needs memory of its own, and phones close pages that take too much.
  const crew = Math.max(1, Math.min(handheld ? 3 : 6, (navigator.hardwareConcurrency || 4) - 1));
  const todo = [...made.keys()];
  const team = new Map();
  let left = made.length;
  return new Promise((finish, fail) => {
    const feed = (w) => {
      const i = todo.shift();
      team.set(w, i);
      if (i !== undefined) w.postMessage({ i, rough });
    };
    const lose = (w, why) => {
      if (!team.has(w)) return;
      const i = team.get(w);
      team.delete(w);
      w.terminate();
      if (i !== undefined) todo.unshift(i);
      if (!team.size) return fail(why);
      for (const [other, job] of team) if (other.ready && job === undefined && todo.length) feed(other);
    };
    for (let k = 0; k < crew; k++) {
      try {
        const w = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
        team.set(w, undefined);
        w.onerror = (e) => lose(w, e.message || 'the workers did not start');
        // Some never say a word, not even an error. The game must not wait for those.
        setTimeout(() => w.ready || lose(w, 'the workers do not answer'), 6000);
        w.onmessage = ({ data }) => {
          w.ready = true;
          if (data.bytes) {
            made[data.i] = data.bytes;
            step(1 - --left / made.length);
            if (!left) {
              for (const one of team.keys()) one.terminate();
              return finish();
            }
          }
          feed(w);
        };
        w.postMessage({ module });
      } catch (e) {
        if (k === crew - 1 && !team.size) fail(e);
      }
    }
  });
}

export class NoWebGPU extends Error {}

let module = null;
/**
 * @param {HTMLCanvasElement} canvas
 * @param {number} quality 0 to 3
 * @param {number} scale How much of the canvas's resolution to begin with.
 * @param {(fraction: number) => void} progress
 * @param {core.Game} [game] One that is running already and only gets a new picture.
 */
export async function boot(canvas, quality, scale, progress, game) {
  if (!navigator.gpu) throw new NoWebGPU('This browser has no WebGPU.');
  const t0 = performance.now();
  const log = [];
  const mark = (name) => log.push(`${name} ${Math.round(performance.now() - t0)}`);
  progress(0.02);

  const file = () => fetch(new URL('./otherwake_bg.wasm', import.meta.url));
  // Some servers do not know what a .wasm file is; then it is read first and compiled afterwards.
  module ??= await WebAssembly.compileStreaming(file()).catch(async () => WebAssembly.compile(await (await file()).arrayBuffer()));
  await init({ module_or_path: module });
  mark('code');
  progress(0.06);

  const total = core.parts();
  const made = new Array(total).fill(null);
  const baked = bakery(module, made, (f) => progress(0.08 + 0.6 * f)).catch(async (e) => {
    console.warn('No workers, so the rest is made right here:', e);
    for (let i = 0; i < total; i++) {
      if (made[i]) continue;
      await breath();
      made[i] = core.bake(i, rough);
      progress(0.08 + (0.6 * (i + 1)) / total);
    }
  });

  let loader;
  game?.rest();
  try {
    loader = await core.Loader.start(canvas, canvas.width, canvas.height, quality, scale);
  } catch (e) {
    throw new NoWebGPU(String(e));
  }
  mark('card');
  await baked;
  mark('parts');
  for (let i = 0; i < total; i++) {
    loader.part(i, made[i]);
    made[i] = null;
  }
  mark('world');
  progress(0.72);
  await breath();
  hurry();
  loader.paint();
  mark('paint');
  let ready = 0;
  jobs.forEach((j) => j.then(() => progress(0.74 + 0.22 * (++ready / jobs.length))));
  await Promise.all(jobs);
  jobs.open = false;
  mark(`${jobs.length} pipelines`);
  while (loader.chore()) await breath();
  mark('chores');
  progress(1);
  if (game) game.renew(loader);
  else game = loader.finish();
  console.log('Loaded in ms:', log.join(', '));
  return { game, buttons: core.buttons().split(' ') };
}
