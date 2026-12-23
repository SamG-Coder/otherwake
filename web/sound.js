// The mixing desk: effects, surroundings and music, all of them made by synth.js.
import { RATE } from './synth.js';
import { Music } from './music.js';

/** The order in which the core reports how loud the world is. */
const HUM = ['wind', 'birds', 'crickets', 'water', 'fire', 'crypt', 'leaves', 'rain'];
/** Big moments ask the music to step back, for some seconds. */
const HUSH = { resonate: 1.1, sever: 1.3, glare: 0.9, boss: 1.6, boss_down: 3.2, gate: 3, bind: 3, bell: 3.5, death: 3, nightfall: 2.6, dawn: 2, taken: 2.6, freed: 1.8, mask_break: 2.2, rewind: 1.2, horn: 1.4, skid: 2, vortex: 2.4 };
const VOICES = 44;

export class Sound {
  constructor(settings) {
    this.settings = settings;
    this.sounds = new Map();
    this.loops = new Map();
    this.players = new Map();
    this.last = new Map();
    this.live = 0;
    this.ctx = null;
    this.quiet = false;
    this.beat = 0;
  }

  /**
   * Calls the workers for the sounds. They wait until [`prepare`] gives them something to do, but
   * their code has to be here before the first picture: with WebGPU running, Firefox can be
   * unable to look up where the page came from, and then nothing more arrives.
   */
  hire() {
    const crew = Math.max(1, Math.min(3, (navigator.hardwareConcurrency || 2) - 1));
    this.crew = Array.from({ length: crew }, () => {
      try {
        return this.helper();
      } catch {
        return null;
      }
    });
  }
  helper() {
    const w = new Worker(new URL('./choir.js', import.meta.url), { type: 'module' });
    w.onerror = (e) => (w.gone = e.message || 'it did not start');
    return w;
  }
  /** Starts working out the sounds. The most urgent come first. */
  prepare() {
    const crew = this.crew.length;
    // One share of the list, from sound number `at` on. A worker that fails is replaced twice.
    const share = (at, tries) =>
      new Promise((done) => {
        const again = (why) => {
          console.warn('A worker for the sounds is gone:', why);
          if (tries) setTimeout(() => done(share(at, tries - 1)), 300);
          else done();
        };
        try {
          const w = this.crew.pop() ?? this.helper();
          if (w.gone) return again(w.gone);
          // Whoever says nothing at all never will.
          const deaf = setTimeout(() => (w.terminate(), again('it does not answer')), 15000);
          w.onmessage = ({ data }) => {
            clearTimeout(deaf);
            if (data) {
              at += crew;
              return this.keep(data);
            }
            w.terminate();
            done();
          };
          w.onerror = (e) => {
            clearTimeout(deaf);
            w.terminate();
            again(e.message || 'it did not start');
          };
          w.postMessage([at, crew]);
        } catch (e) {
          again(e.message);
        }
      });
    return Promise.all(Array.from({ length: crew }, (_, k) => share(k, 2)));
  }
  keep({ kind, name, k, loop, base, data }) {
    const buffer = new AudioBuffer({ length: data[0].length, numberOfChannels: data.length, sampleRate: RATE });
    data.forEach((d, c) => buffer.copyToChannel(d, c));
    if (kind === 'loop') this.loops.set(name, { buffer });
    else {
      const where = kind === 'note' ? this.players : this.sounds;
      if (!where.has(name)) where.set(name, []);
      where.get(name).push(kind === 'note' ? { base, buffer, loop } : buffer);
    }
  }

  /** Browsers allow sound only after a key or a click. */
  wake() {
    if (this.ctx) {
      // 'interrupted' is what Safari says after a phone call.
      if (!['running', 'closed'].includes(this.ctx.state) && !this.quiet) this.ctx.resume().catch(() => {});
      return;
    }
    this.open(new AudioContext({ latencyHint: 'interactive' }));
  }
  open(ctx) {
    this.ctx = ctx;
    const gain = (v, to) => {
      const g = ctx.createGain();
      g.gain.value = v;
      if (to) g.connect(to);
      return g;
    };
    const filter = (to) => {
      const f = ctx.createBiquadFilter();
      f.type = 'lowpass';
      f.frequency.value = 20000;
      f.Q.value = 0.4;
      f.connect(to);
      return f;
    };
    const limit = ctx.createDynamicsCompressor();
    limit.threshold.value = -9;
    limit.knee.value = 9;
    limit.ratio.value = 9;
    limit.attack.value = 0.003;
    limit.release.value = 0.16;
    limit.connect(ctx.destination);
    this.master = gain(1, limit);
    this.veil = filter(this.master);
    this.effects = gain(1, this.veil);
    this.clear = gain(1, this.master);
    this.around = gain(1, this.effects);
    this.mist = filter(this.master);
    this.tune = gain(1, this.mist);
    this.duck = gain(1, this.tune);
    // Two rooms: out in the open, and deep under the ruins.
    this.rooms = [[1.5, 3400, 0.34], [4.2, 2300, 0]].map(([sec, dark, wet]) => {
      const room = ctx.createConvolver();
      room.normalize = false;
      room.buffer = echo(ctx, sec, dark);
      const out = gain(wet, this.master);
      room.connect(out);
      return { in: room, out };
    });
    this.wet = gain(0.24);
    for (const r of this.rooms) this.wet.connect(r.in);
    this.effects.connect(this.wet);
    // The orchestra has a hall of its own, wherever the game takes place.
    const hall = ctx.createConvolver();
    hall.normalize = false;
    hall.buffer = echo(ctx, 2.6, 3000);
    this.duck.connect(hall);
    hall.connect(gain(0.62, this.tune));
    this.music = new Music(ctx, this.duck, this.players);
    this.volumes();
  }
  volumes() {
    if (!this.ctx) return;
    const { master, music, effects } = this.settings;
    const t = this.ctx.currentTime;
    this.master.gain.setTargetAtTime(master ** 2 * 2, t, 0.03);
    this.tune.gain.setTargetAtTime(music ** 2 * 1.15, t, 0.03);
    this.effects.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
    this.clear.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
  }

  /** One sound. `over` keeps it out of the world, for windows and buttons. */
  play(name, gain = 1, pan = 0, rate = 1, over = true) {
    const { ctx } = this;
    const all = this.sounds.get(name);
    if (!ctx || !all || gain < 0.004) return;
    const now = ctx.currentTime;
    // Two of the same at once would only be louder.
    if (now - (this.last.get(name) ?? -1) < 0.028 || this.live > VOICES) return;
    this.last.set(name, now);
    const src = ctx.createBufferSource();
    src.buffer = all[Math.floor(Math.random() * all.length)];
    src.playbackRate.value = rate;
    const g = ctx.createGain();
    g.gain.value = gain;
    const p = ctx.createStereoPanner();
    p.pan.value = Math.max(-1, Math.min(1, pan));
    src.connect(g).connect(p).connect(over ? this.clear : this.effects);
    this.live++;
    src.onended = () => {
      this.live--;
      p.disconnect();
    };
    src.start();
    const hush = HUSH[name];
    if (hush && gain > 0.3) {
      const d = this.duck.gain;
      d.cancelScheduledValues(now);
      d.setTargetAtTime(0.35, now, 0.08);
      d.setTargetAtTime(1, now + hush, 0.8);
    }
  }
  /** A sound of the world: { n, g, p, r }. */
  event(e) {
    this.play(e.n, e.g, e.p, e.r, false);
  }
  hum(name, gain) {
    const l = this.loops.get(name);
    if (!l || !this.ctx) return;
    if (!l.g) {
      if (gain < 0.01) return;
      l.g = this.ctx.createGain();
      l.g.gain.value = 0;
      l.g.connect(this.around);
      l.src = this.ctx.createBufferSource();
      l.src.buffer = l.buffer;
      l.src.loop = true;
      l.src.connect(l.g);
      l.src.start(0, Math.random() * l.buffer.duration);
    }
    if (Math.abs((l.now ?? 0) - gain) < 0.004) return;
    l.now = gain;
    l.g.gain.setTargetAtTime(gain, this.ctx.currentTime, 0.35);
  }

  /** Follows the game: `h` is what the core says about this moment. */
  frame(h, dt, { paused = false, still = false } = {}) {
    if (!this.ctx || this.quiet) return;
    const t = this.ctx.currentTime;
    const hum = h?.hum ?? [];
    HUM.forEach((n, i) => this.hum(n, still ? 0 : (hum[i] ?? 0)));
    const mood = h?.mood;
    if (mood === 'none') this.fadeOut();
    else if (mood) this.music.mood(mood);
    this.music.tick();
    // Thinking, falling and pausing all put cotton wool in the ears, and so does missing somebody.
    const veil = paused ? 420 : h?.think ? 900 : h?.m === 'dead' ? 380 : h?.lost ? 2600 : 20000;
    if (veil !== this.veiled) {
      this.veiled = veil;
      this.veil.frequency.setTargetAtTime(veil, t, 0.12);
      this.mist.frequency.setTargetAtTime(paused ? 1100 : h?.think ? 1700 : h?.lost ? 700 : 20000, t, 0.2);
      this.around.gain.setTargetAtTime(paused ? 0.35 : 1, t, 0.2);
    }
    const deep = hum[5] > 0.35 ? 1 : 0;
    if (deep !== this.deep) {
      this.deep = deep;
      this.rooms[0].out.gain.setTargetAtTime(deep ? 0 : 0.34, t, 0.6);
      this.rooms[1].out.gain.setTargetAtTime(deep ? 0.55 : 0, t, 0.6);
    }
    // A heart that notices.
    if (h?.m === 'play' && h.hp > 0 && h.hp < h.hpm * 0.25 && !paused) {
      this.beat -= dt;
      if (this.beat < 0) {
        this.beat = 0.95;
        this.play('thud', 0.8, 0, 0.62);
        setTimeout(() => this.play('thud', 0.55, 0, 0.55), 190);
      }
    }
  }
  fadeOut() {
    const d = this.music.now;
    if (!d) return;
    const t = this.ctx.currentTime;
    d.g.gain.cancelScheduledValues(t);
    d.g.gain.setTargetAtTime(0, t, 0.5);
    d.end = t + 3;
    this.music.old.push(d);
    this.music.now = null;
  }
  /** Nobody is looking. */
  sleep(on) {
    this.quiet = on;
    if (!this.ctx) return;
    if (on) this.ctx.suspend();
    else this.ctx.resume();
  }
}

/** The answer of a room to a clap: noise that fades, high notes first. */
function echo(ctx, sec, dark) {
  const n = Math.round(sec * ctx.sampleRate);
  const b = ctx.createBuffer(2, n, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const d = b.getChannelData(c);
    let lp = 0;
    let sum = 0;
    for (let i = 0; i < n; i++) {
      const t = i / n;
      const k = 1 - Math.exp((-2 * Math.PI * (dark * (1 - 0.8 * t) + 200)) / ctx.sampleRate);
      lp += (Math.random() * 2 - 1 - lp) * k;
      d[i] = lp * Math.exp(-6.2 * t) * Math.min(1, i / (0.012 * ctx.sampleRate));
      sum += d[i] * d[i];
    }
    const g = 0.55 / Math.sqrt(sum);
    for (let i = 0; i < n; i++) d[i] *= g;
  }
  return b;
}
