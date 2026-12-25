// The mixing desk: effects, surroundings, music and voices. The recordings lie in web/audio, see tools/sound.
import { Music, Ring } from './music.js';
import { read } from './store.js';
import { Voice } from './voice.js';

/** The order in which the core reports how loud the world is. */
const HUM = ['wind', 'birds', 'crickets', 'water', 'fire', 'crypt', 'leaves', 'rain'];
/** Big moments ask the music to step back, for some seconds. */
const HUSH = { resonate: 1.1, sever: 1.3, glare: 0.9, boss: 1.6, boss_down: 3.2, gate: 3, bind: 3, bell: 3.5, death: 3, nightfall: 2.6, dawn: 2, taken: 2.6, freed: 1.8, mask_break: 2.2, rewind: 1.2, horn: 1.4, skid: 2, vortex: 2.4 };
const VOICES = 44;
/** These are unpacked before all others. */
const EARLY = ['pick', 'point', 'next', 'system', 'deny', 'rumble', 'sent', 'buzz', 'signal', 'horn', 'skid', 'boom'];

export class Sound {
  constructor(settings) {
    this.settings = settings;
    this.sounds = new Map();
    this.loops = new Map();
    /** Music that has arrived, still packed. */
    this.scores = new Map();
    this.voice = new Voice(this);
    this.read = read;
    this.last = new Map();
    this.takes = {};
    this.live = 0;
    this.ctx = null;
    this.quiet = false;
    this.beat = 0;
  }

  /** Fetches the effects and unpacks them, the most urgent first. Everything longer comes when it is needed. */
  async prepare() {
    try {
      const [text, all] = await Promise.all([read('index.json'), read('fx.bin')]);
      const index = JSON.parse(new TextDecoder().decode(text));
      this.voice.learn(index);
      for (const n of index.loop) this.loops.set(n, {});
      const names = Object.keys(index.fx).filter((n) => !EARLY.includes(n));
      const todo = [...EARLY.filter((n) => index.fx[n]), ...names].flatMap((n) => index.fx[n].map((at) => [n, at]));
      const crew = Array.from({ length: 4 }, async () => {
        for (let x; (x = todo.shift()); ) {
          const [name, [at, n]] = x;
          const buffer = await this.decode(all.slice(at, at + n));
          if (!this.sounds.has(name)) this.sounds.set(name, []);
          this.sounds.get(name).push({ buffer, skip: silence(buffer) });
        }
      });
      await Promise.all(crew);
      // A fight does not wait for its music.
      this.score('battle').catch(() => {});
    } catch (e) {
      console.warn('The sounds did not arrive:', e.message);
    }
  }
  /** Unpacks a recording. Where there is nothing that can do so before the browser allows sound, it waits until then. */
  async decode(bytes) {
    this.desk ??= typeof OfflineAudioContext === 'undefined' ? new Promise((ok) => (this.ctx ? ok(this.ctx) : (this.opened = ok))) : new OfflineAudioContext(2, 1, 44100);
    const desk = await this.desk;
    const b = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    return new Promise((ok, no) => desk.decodeAudioData(b, ok, (e) => no(e ?? new Error('not readable')))?.catch?.(() => {}));
  }
  score(name) {
    if (!this.scores.has(name)) {
      const p = read(`music-${name}.mp3`);
      p.catch(() => this.scores.delete(name));
      this.scores.set(name, p);
    }
    return this.scores.get(name);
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
    this.opened?.(ctx);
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
    this.under = gain(1, this.tune);
    this.duck = gain(1, this.under);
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
    // While somebody speaks, the music and the world lie lower.
    this.speech = gain(1, this.master);
    this.wetSpeech = gain(1);
    for (const r of this.rooms) this.wetSpeech.connect(r.in);
    this.music = new Music(ctx, this.duck, async (name) => this.decode(await this.score(name)));
    this.volumes();
  }
  volumes() {
    if (!this.ctx) return;
    const { master, music, effects, voices } = this.settings;
    const t = this.ctx.currentTime;
    this.master.gain.setTargetAtTime(master ** 2 * 2, t, 0.03);
    this.tune.gain.setTargetAtTime(music ** 2 * 1.15, t, 0.03);
    this.effects.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
    this.clear.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
    this.speech.gain.setTargetAtTime(voices ** 2 * 1.5, t, 0.03);
    this.wetSpeech.gain.setTargetAtTime(voices ** 2 * 1.5, t, 0.03);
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
    const { buffer, skip } = this.other(name, all);
    src.buffer = buffer;
    // Nothing sounds the same twice.
    src.playbackRate.value = over ? rate : rate * (0.96 + 0.08 * Math.random());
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
    src.start(0, skip);
    const hush = HUSH[name];
    if (hush && gain > 0.3) {
      const d = this.duck.gain;
      d.cancelScheduledValues(now);
      d.setTargetAtTime(0.35, now, 0.08);
      d.setTargetAtTime(1, now + hush, 0.8);
    }
  }
  /** One of the takes, but not the one from the last time. */
  other(name, all) {
    let k = Math.floor(Math.random() * all.length);
    if (all.length > 1 && this.takes[name] === k) k = (k + 1) % all.length;
    this.takes[name] = k;
    return all[k];
  }
  /** A sound of the world: { n, g, p, r }. */
  event(e) {
    // People have voices now, and whoever draws their words lets them speak.
    if (e.n.startsWith('talk_')) return;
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
      const come = async () => {
        const buffer = await this.decode(await read(`loop-${name}.mp3`));
        l.ring = new Ring(this.ctx, l.g, buffer, 3, Math.random() * buffer.duration * 0.6);
      };
      come().catch((e) => console.warn('Not to be heard:', e.message));
    }
    l.ring?.tick();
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
    if (mood === 'none') this.music.silence();
    else if (mood) this.music.mood(mood);
    this.music.tick();
    this.voice.name = h?.name ?? '';
    const spoken = this.voice.busy;
    if (spoken !== this.spoken) {
      this.spoken = spoken;
      this.under.gain.setTargetAtTime(spoken ? 0.5 : 1, t, spoken ? 0.12 : 0.5);
    }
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
  /** Nobody is looking. */
  sleep(on) {
    this.quiet = on;
    if (!this.ctx) return;
    if (on) this.ctx.suspend();
    else this.ctx.resume();
  }
}

/** Seconds of nothing at the beginning: packing adds a little, and a blow has to be heard at once. */
function silence(b) {
  const d = b.getChannelData(0);
  const end = Math.min(d.length, 0.12 * b.sampleRate);
  let i = 0;
  while (i < end && Math.abs(d[i]) < 0.002) i++;
  return i < end ? Math.max(0, i / b.sampleRate - 0.001) : 0;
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
