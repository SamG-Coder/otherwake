// Every sound of the game, worked out sample by sample. Nothing is recorded.
// Plain arithmetic, so it runs in a worker (choir.js) as well as in Node.

export const RATE = 44100;
const TAU = Math.PI * 2;

// ------------------------------------------------------------ Small tools

let state = 1;
const rnd = () => ((state = (Math.imul(state, 1664525) + 1013904223) | 0) >>> 0) / 4294967296;
const white = () => rnd() * 2 - 1;
const between = (a, b) => a + (b - a) * rnd();
const any = (list) => list[Math.floor(rnd() * list.length)];

const NAMES = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
export const midi = (n) => {
  const m = /^([A-G])([#b]?)(\d)$/.exec(n);
  return 12 * (+m[3] + 1) + NAMES[m[1]] + (m[2] === '#' ? 1 : m[2] === 'b' ? -1 : 0);
};
const hz = (n) => 440 * 2 ** (((typeof n === 'string' ? midi(n) : n) - 69) / 12);
/** Notes that fit whatever music is playing. */
const CLEAR = ['D', 'E', 'G', 'A'];
const chimes = (lo, hi) => {
  const all = [];
  for (let o = lo; o <= hi; o++) for (const n of CLEAR) all.push(hz(n + o));
  return all;
};

/** A value that travels through points [time, value], evenly in ratio. */
const path = (...p) => (t) => {
  if (t <= p[0][0]) return p[0][1];
  for (let i = 1; i < p.length; i++) {
    if (t < p[i][0]) {
      const k = (t - p[i - 1][0]) / (p[i][0] - p[i - 1][0]);
      return p[i - 1][1] * (p[i][1] / p[i - 1][1]) ** k;
    }
  }
  return p[p.length - 1][1];
};
const fn = (v) => (typeof v === 'function' ? v : () => v);
/** Struck: quick to come, slow to go. */
const hit = (tau, a = 0.002) => (t) => (t < a ? t / a : Math.exp((a - t) / tau));
/** Swells to `peak` (a part of `dur`) and dies away. */
const swell = (dur, peak = 0.4, p = 1) => (t) => {
  const x = t / dur;
  if (x <= 0 || x >= 1) return 0;
  return (0.5 - 0.5 * Math.cos(Math.PI * (x < peak ? x / peak : (1 - x) / (1 - peak)))) ** p;
};
/** Comes in, stays, goes. */
const stay = (dur, a, r) => (t) => Math.max(0, Math.min(1, t / a, (dur - t) / r));

const buffer = (sec) => new Float32Array(Math.ceil(sec * RATE));
const STEP = 16;

/** Calls `go(i, t)` for each stretch of STEP samples, and stops at the end of `b`. */
const run = (b, at, dur, go) => {
  const from = Math.round(at * RATE);
  const n = Math.min(b.length - from, Math.round(dur * RATE));
  for (let i = 0; i < n; i += STEP) go(from + i, i / RATE, Math.min(STEP, n - i));
};

/** Takes the edge off a jump in a wave. */
const blep = (p, d) => {
  if (p < d) {
    p /= d;
    return p + p - p * p - 1;
  }
  if (p > 1 - d) {
    p = (p - 1) / d;
    return p * p + p + p + 1;
  }
  return 0;
};

/** One oscillator. Pitch, loudness and modulation may change over time. */
function tone(b, { at = 0, dur, f, env, gain = 1, shape = 'sine', ratio = 0, depth = 0 }) {
  [f, depth] = [fn(f), fn(depth)];
  let p = 0;
  let q = 0;
  let last = 0;
  run(b, at, dur, (i, t, n) => {
    const d = f(t) / RATE;
    const to = env(t + STEP / RATE) * gain;
    const k = depth(t);
    for (let j = 0; j < n; j++) {
      const a = last + ((to - last) * j) / STEP;
      p += d;
      p -= Math.floor(p);
      let y;
      if (shape === 'sine') {
        if (ratio) {
          q += d * ratio;
          q -= Math.floor(q);
          y = Math.sin(TAU * p + k * Math.sin(TAU * q));
        } else y = Math.sin(TAU * p);
      } else if (shape === 'saw') y = 2 * p - 1 - blep(p, d);
      else if (shape === 'tri') y = 4 * Math.abs(p - 0.5) - 1;
      else y = (p < 0.5 ? 1 : -1) + blep(p, d) - blep((p + 0.5) % 1, d);
      b[i + j] += y * a;
    }
    last = to;
  });
}

/** A filter that may be moved while it works. */
class Filter {
  constructor() {
    this.a = this.b = 0;
  }
  set(f, q) {
    const g = Math.tan(Math.PI * Math.min(0.45, Math.max(8, f) / RATE));
    this.k = 1 / q;
    this.a1 = 1 / (1 + g * (g + this.k));
    this.a2 = g * this.a1;
    this.a3 = g * this.a2;
  }
  run(x) {
    const v3 = x - this.b;
    this.band = this.a1 * this.a + this.a2 * v3;
    this.low = this.b + this.a2 * this.a + this.a3 * v3;
    this.a = 2 * this.band - this.a;
    this.b = 2 * this.low - this.b;
    this.high = x - this.k * this.band - this.low;
  }
}

/** Filtered noise: 'band', 'low' or 'high'. */
function noise(b, { at = 0, dur, f = 1000, q = 0.8, env, gain = 1, kind = 'band' }) {
  f = fn(f);
  const s = new Filter();
  let last = 0;
  run(b, at, dur, (i, t, n) => {
    s.set(f(t), q);
    const to = env(t + STEP / RATE) * gain;
    const w = kind === 'band' ? s.k : 1;
    for (let j = 0; j < n; j++) {
      s.run(white());
      b[i + j] += s[kind] * w * (last + ((to - last) * j) / STEP);
    }
    last = to;
  });
}

/** Things that ring: a sum of fading partials. */
function ring(b, { at = 0, f, on = [1], amps, tau, gain = 1, soft = 0.0006, bend = 0.5 }) {
  const from = Math.round(at * RATE);
  on.forEach((r, k) => {
    const w = (TAU * f * r) / RATE;
    if (w > 2.9) return;
    const life = Array.isArray(tau) ? tau[k] : tau / r ** bend;
    const g = Math.exp(-1 / (life * RATE));
    const [c, s] = [Math.cos(w) * g, Math.sin(w) * g];
    let x = (amps ? amps[k] : 1 / (1 + k)) * gain;
    let y = 0;
    const n = Math.min(b.length - from, Math.round(life * 7 * RATE));
    const up = Math.exp(-1 / (soft * RATE));
    let u = 1;
    for (let i = 0; i < n; i++) {
      const nx = x * c - y * s;
      y = x * s + y * c;
      x = nx;
      u *= up;
      b[from + i] += y * (1 - u);
    }
  });
}
const GLASS = [1, 2.32, 4.25, 6.63, 9.38];
const BAR = [1, 2.756, 5.404, 8.933];
const STEEL = [1, 1.483, 1.932, 2.546, 3.13, 3.91, 4.77, 6.02, 7.41, 9.03];
const ROCK = [1, 1.71, 2.42, 3.18];
const chime = (b, at, f, gain = 1, tau = 0.7) => ring(b, { at, f, on: [1, 2.005, 3.93, 6.27], amps: [1, 0.28, 0.16, 0.05], tau: [tau, tau * 0.5, tau * 0.22, tau * 0.09], gain, soft: 0.0015 });

/** A handful of small high notes. */
function sparkle(b, { at = 0, dur, n, notes = chimes(6, 7), tau = 0.16, gain = 1, dense = 1, up = 0 }) {
  for (let k = 0; k < n; k++) {
    const x = rnd() ** dense;
    const i = up ? Math.min(notes.length - 1, Math.max(0, Math.floor((up > 0 ? x : 1 - x) * notes.length + between(-1.5, 1.5)))) : Math.floor(rnd() * notes.length);
    chime(b, at + x * dur, notes[i] * between(0.997, 1.003), gain * between(0.25, 1) * (1 - 0.6 * x), tau * between(0.6, 1.5));
  }
}
/** Falling bits of whatever `on` rings like. */
function debris(b, { at = 0, dur, n, lo, hi, tau = 0.02, gain = 1, on = ROCK, dense = 1.6 }) {
  for (let k = 0; k < n; k++) {
    const x = rnd() ** dense;
    const f = lo * (hi / lo) ** rnd();
    const g = gain * rnd() ** 1.5 * (1 - 0.75 * x);
    ring(b, { at: at + x * dur, f, on, tau: tau * between(0.5, 1.6) * Math.sqrt(lo / f) * 1.5, gain: g, soft: 0.0003 });
    noise(b, { at: at + x * dur, dur: 0.03, f: f * 1.7, q: 0.9, env: hit(0.006, 0.0006), gain: g * 0.7 });
  }
}
/** Bubbles: each a little tone that rises. */
function bubbles(b, { at = 0, dur, n, lo = 300, hi = 1300, gain = 1 }) {
  for (let k = 0; k < n; k++) {
    const f = lo * (hi / lo) ** rnd();
    const tau = between(8, 16) / f;
    tone(b, { at: at + rnd() * dur, dur: tau * 6, f: (t) => f * (1 + t * between(3, 3.4) * 1.6), env: hit(tau, 0.002), gain: gain * rnd() ** 1.4 });
  }
}

/**
 * Throats. `form`: resonances as [hertz, q, gain]. `rough` shakes the voice at
 * half its pitch, `breath` mixes in air.
 */
function voice(b, { at = 0, dur, f, env, gain = 1, form, rough = 0, breath = 0.05, tilt = 1800, wobble = 0.012 }) {
  f = fn(f);
  const set = form.map(([h, q, g]) => ({ h: fn(h), q, g, s: new Filter() }));
  let p = 0;
  let half = 0;
  let drift = 0;
  let last = 0;
  let lp = 0;
  let luck = 1;
  const k = 1 - Math.exp((-TAU * tilt) / RATE);
  run(b, at, dur, (i, t, n) => {
    drift += (white() - drift) * 0.09;
    const d = (f(t) * (1 + drift * wobble * 6)) / RATE;
    const to = env(t + STEP / RATE) * gain;
    for (const r of set) r.s.set(r.h(t), r.q);
    for (let j = 0; j < n; j++) {
      p += d;
      if (p >= 1) {
        p -= 1;
        half ^= 1;
        luck = 1 - rough * 0.45 * rnd();
      }
      const w = 2 * p - 1 - blep(p, d);
      const x = w * luck * (half ? 1 - rough * 0.7 : 1) + white() * breath * (0.4 + p);
      lp += (x - lp) * k;
      let y = 0;
      for (const r of set) {
        r.s.run(lp);
        y += r.s.band * r.s.k * r.g;
      }
      b[i + j] += y * (last + ((to - last) * j) / STEP);
    }
    last = to;
  });
}

// ------------------------------------------------------------ Finishing touches

const drive = (b, k) => {
  const n = 1 / Math.tanh(k);
  for (let i = 0; i < b.length; i++) b[i] = Math.tanh(b[i] * k) * n;
};
const peak = (b) => {
  let m = 0;
  for (let i = 0; i < b.length; i++) m = Math.max(m, Math.abs(b[i]));
  return m;
};
const full = (b) => {
  const g = 1 / (peak(b) || 1);
  for (let i = 0; i < b.length; i++) b[i] *= g;
};
const pass = (b, kind, f, q = 0.7) => {
  const s = new Filter();
  s.set(f, q);
  for (let i = 0; i < b.length; i++) {
    s.run(b[i]);
    b[i] = s[kind];
  }
};
const echo = (b, time, back, wet) => {
  const d = Math.round(time * RATE);
  const line = new Float32Array(d);
  let lp = 0;
  for (let i = 0; i < b.length; i++) {
    const k = i % d;
    const y = line[k];
    lp += (y - lp) * 0.45;
    line[k] = b[i] + lp * back;
    b[i] += y * wet;
  }
};
const flip = (b) => b.reverse();
/** Loudest twelfth of a second, roughly as an ear weighs it, in decibels. */
export function loudness(chans) {
  const n = Math.round(RATE / 12);
  let most = 0;
  let sum = 0;
  const parts = chans.map((b) => {
    const [h, s] = [new Filter(), new Filter()];
    h.set(62, 0.6);
    s.set(1500, 0.7);
    const out = new Float32Array(b.length);
    for (let i = 0; i < b.length; i++) {
      h.run(b[i]);
      s.run(h.high);
      out[i] = h.high + s.high * 0.55;
    }
    return out;
  });
  const len = parts[0].length;
  for (let i = 0; i < len; i++) {
    for (const p of parts) {
      sum += p[i] * p[i];
      if (i >= n) sum -= p[i - n] * p[i - n];
    }
    most = Math.max(most, sum);
  }
  return 10 * Math.log10(most / (n * parts.length) + 1e-12);
}
function level(chans, db, ends = true) {
  const g = 10 ** ((db - loudness(chans)) / 20);
  const top = Math.max(...chans.map(peak)) * g;
  // Whatever would be cut off is bent instead.
  for (const b of chans) for (let i = 0; i < b.length; i++) b[i] = top > 0.92 ? Math.tanh((b[i] * g) / 0.92) * 0.92 : b[i] * g;
  if (!ends) return;
  // No clicks at the end.
  for (const b of chans) {
    const n = Math.min(b.length, 400);
    for (let i = 0; i < n; i++) b[b.length - 1 - i] *= i / n;
  }
}

// ------------------------------------------------------------ Building blocks

const whoosh = (b, { at = 0, dur, lo, hi, to = lo, peak: p = 0.42, q = 1.1, gain = 1 }) => {
  noise(b, { at, dur, f: path([0, lo], [dur * p, hi], [dur, to]), q, env: swell(dur, p, 1.4), gain });
  noise(b, { at, dur, f: path([0, lo * 0.4], [dur * p, hi * 0.45], [dur, to * 0.4]), q: 0.8, env: swell(dur, p, 1.2), gain: gain * 0.5 });
};
const thump = (b, { at = 0, f = 110, to = 45, tau = 0.09, gain = 1, dirt = 500 }) => {
  tone(b, { at, dur: tau * 7, f: (t) => to + (f - to) * Math.exp(-t / (tau * 0.35)), env: hit(tau, 0.002), gain });
  noise(b, { at, dur: tau * 4, f: dirt, env: hit(tau * 0.5, 0.001), gain: gain * 0.55, kind: 'low' });
};
const metal = (b, { at = 0, f, tau, gain = 1, bite = 0.5 }) => {
  ring(b, { at, f, on: STEEL.map((r) => r * between(0.985, 1.015)), amps: STEEL.map((_, k) => between(0.55, 1) / (1 + 0.32 * k)), tau, gain: gain * 0.4, bend: 0.75, soft: 0.0003 });
  noise(b, { at, dur: 0.05, f: 4200, q: 0.7, env: hit(0.007, 0.0004), gain: gain * bite });
};
/** Many voices far away: a chord out of breath and harmonics. */
const hall = (b, { at = 0, dur, notes, env, gain = 1, dark = 900 }) => {
  for (const n of notes) for (const d of [0.996, 1, 1.0043]) voice(b, { at, dur, f: hz(n) * d, env, gain: gain / notes.length, breath: 0.1, tilt: dark, wobble: 0.004, form: [[620, 5, 1], [1080, 7, 0.55], [2600, 9, 0.12], [hz(n), 2, 0.8]] });
};
/** A short murmur instead of words. */
const murmur = (b, base, syllables, wide = 1) => {
  let t = 0.01;
  for (let k = 0; k < syllables; k++) {
    const d = between(0.075, 0.12);
    const [a, z] = [any([330, 460, 600, 700]), any([330, 460, 600, 700])];
    const [c, e] = [any([1000, 1250, 1700]), any([950, 1200, 1500])];
    const f0 = base * between(0.92, 1.12) * (1 - (0.1 * k) / syllables);
    voice(b, { at: t, dur: d, f: path([0, f0], [d, f0 * between(0.9, 1.03)]), env: swell(d, 0.35, 0.7), form: [[path([0, a * wide], [d, z * wide]), 5, 1], [path([0, c * wide], [d, e * wide]), 7, 0.35]], breath: 0.06, tilt: 1300 });
    t += d * between(0.86, 1.2);
  }
};

/** Something with a treatment of its own, laid over the rest from `at` on. */
const lay = (b, at, sec, go) => {
  const w = buffer(sec);
  go(w);
  const from = Math.round(at * RATE);
  for (let i = 0; i < w.length && from + i < b.length; i++) b[from + i] += w[i];
};

// ------------------------------------------------------------ The list: seconds, loudness in dB, recipe

const S = {
  // Blades and blows
  swing: [0.34, -23, (b) => {
    whoosh(b, { dur: between(0.25, 0.3), lo: 420, hi: between(1700, 2300), to: 500 });
    noise(b, { at: 0.03, dur: 0.2, f: 6200, q: 1.4, env: swell(0.2, 0.4, 2), gain: 0.16 });
  }],
  charge: [0.95, -25, (b) => {
    noise(b, { dur: 0.95, f: path([0, 260], [0.95, 2600]), q: 2, env: (t) => (t / 0.95) ** 1.6 * Math.min(1, (0.95 - t) * 30), gain: 0.9 });
    tone(b, { dur: 0.95, f: path([0, 73], [0.95, 147]), shape: 'saw', env: (t) => (t / 0.95) ** 2 * (0.75 + 0.25 * Math.sin(t * 70)) * Math.min(1, (0.95 - t) * 30), gain: 0.22 });
  }],
  ready: [0.6, -25, (b) => {
    chime(b, 0, hz('A6'), 0.8, 0.22);
    chime(b, 0.012, hz('D7'), 0.4, 0.16);
    noise(b, { dur: 0.05, f: 7000, env: hit(0.012), gain: 0.2 });
  }],
  impact: [0.34, -16, (b) => {
    thump(b, { f: between(170, 215), to: 58, tau: 0.055, gain: 1, dirt: 1500 });
    noise(b, { dur: 0.12, f: path([0, 3400], [0.1, 900]), q: 0.7, env: hit(0.022, 0.0005), gain: 0.95 });
    noise(b, { at: 0.012, dur: 0.12, f: 700, q: 1.4, env: hit(0.04), gain: 0.5 });
    drive(b, 1.7);
  }],
  cut: [0.3, -19, (b) => {
    noise(b, { dur: 0.16, f: path([0, 5200], [0.13, 1500]), q: 1, env: hit(0.035, 0.002), gain: 1 });
    thump(b, { at: 0.006, f: 150, to: 60, tau: 0.04, gain: 0.7, dirt: 1100 });
    drive(b, 1.4);
  }],
  weakpoint: [1.1, -15, (b) => {
    thump(b, { f: 190, to: 48, tau: 0.09, gain: 1.1, dirt: 1800 });
    ring(b, { f: 1480, on: GLASS, tau: 0.3, gain: 0.45 });
    chime(b, 0.03, hz('D6'), 0.5, 0.4);
    chime(b, 0.05, hz('A6'), 0.4, 0.4);
    debris(b, { at: 0.02, dur: 0.5, n: 16, lo: 2400, hi: 7600, tau: 0.03, gain: 0.35, on: GLASS });
  }],
  stagger: [0.9, -15, (b) => {
    thump(b, { f: 130, to: 38, tau: 0.16, gain: 1.2, dirt: 900 });
    metal(b, { f: 212, tau: 0.35, gain: 0.55, bite: 0.7 });
    tone(b, { dur: 0.7, f: path([0, 420], [0.6, 105]), shape: 'tri', env: hit(0.2, 0.01), gain: 0.25 });
    drive(b, 1.6);
  }],
  parry: [1.5, -13.5, (b) => {
    metal(b, { f: between(985, 1060), tau: 0.5, gain: 1.25, bite: 1.2 });
    metal(b, { at: 0.004, f: 1590, tau: 0.34, gain: 0.6, bite: 0.4 });
    chime(b, 0.01, hz('A6'), 0.35, 0.8);
    chime(b, 0.01, hz('D7'), 0.22, 0.7);
    thump(b, { f: 200, to: 80, tau: 0.04, gain: 0.8, dirt: 2200 });
  }],
  block: [0.5, -17, (b) => {
    metal(b, { f: between(430, 480), tau: 0.09, gain: 0.9, bite: 0.9 });
    thump(b, { f: 160, to: 62, tau: 0.06, gain: 1, dirt: 1300 });
  }],
  clank: [0.4, -21, (b) => {
    metal(b, { f: 640, tau: 0.06, gain: 0.8 });
    metal(b, { at: 0.055, f: 890, tau: 0.05, gain: 0.5 });
  }],
  armour: [0.36, -27, (b) => {
    for (let k = 0; k < 4; k++) metal(b, { at: k * between(0.035, 0.06), f: between(700, 1500), tau: 0.025, gain: between(0.25, 0.7), bite: 0.4 });
    thump(b, { f: 95, to: 55, tau: 0.05, gain: 0.7, dirt: 500 });
  }],
  draw: [0.95, -20, (b) => {
    noise(b, { dur: 0.36, f: path([0, 1900], [0.34, 7600]), q: 2.4, env: (t) => (t / 0.36) ** 0.7 * Math.min(1, (0.36 - t) * 40), gain: 0.8 });
    metal(b, { at: 0.3, f: 1720, tau: 0.32, gain: 0.5, bite: 0.25 });
  }],
  sheathe: [0.55, -23, (b) => {
    noise(b, { dur: 0.3, f: path([0, 6400], [0.3, 1500]), q: 2.2, env: stay(0.3, 0.03, 0.05), gain: 0.6 });
    metal(b, { at: 0.29, f: 520, tau: 0.04, gain: 0.7 });
    thump(b, { at: 0.29, f: 190, to: 90, tau: 0.03, gain: 0.7, dirt: 1000 });
  }],
  catch: [0.6, -19, (b) => {
    noise(b, { dur: 0.05, f: 1700, env: hit(0.014, 0.0008), gain: 1 });
    thump(b, { f: 200, to: 95, tau: 0.035, gain: 0.8, dirt: 1400 });
    metal(b, { at: 0.012, f: 1310, tau: 0.16, gain: 0.35, bite: 0.1 });
  }],
  counter: [0.75, -16.5, (b) => {
    whoosh(b, { dur: 0.2, lo: 900, hi: 5200, to: 1500, peak: 0.55, gain: 0.8 });
    metal(b, { at: 0.1, f: 1480, tau: 0.22, gain: 0.7, bite: 0.7 });
    thump(b, { at: 0.1, f: 210, to: 60, tau: 0.06, gain: 1, dirt: 1700 });
    chime(b, 0.11, hz('A6'), 0.3, 0.3);
  }],
  // Two in one body
  in_tune: [1.5, -22, (b) => {
    // Two notes that waver against each other until they are one.
    const d = hz('D5');
    for (const s of [-1, 1]) tone(b, { dur: 1.35, f: path([0, d * (1 + 0.05 * s)], [0.5, d * (1 + 0.007 * s)], [0.7, d]), shape: 'tri', env: swell(1.35, 0.45, 0.8), gain: 0.4 });
    chime(b, 0.64, hz('D6'), 0.7, 0.6);
    chime(b, 0.68, hz('A6'), 0.4, 0.5);
  }],
  resonate: [2.1, -13.5, (b) => {
    // A breath, and then both eyes open.
    noise(b, { dur: 0.3, f: path([0, 500], [0.3, 4200]), q: 1.4, env: (t) => (t / 0.3) ** 2 * Math.min(1, (0.3 - t) * 60), gain: 0.9 });
    thump(b, { at: 0.3, f: 96, to: 32, tau: 0.3, gain: 1.5, dirt: 320 });
    metal(b, { at: 0.3, f: 392, tau: 0.42, gain: 0.45, bite: 0.7 });
    for (const n of ['D3', 'A3', 'D4', 'A4']) tone(b, { at: 0.3, dur: 1.7, f: hz(n), shape: 'saw', env: hit(0.5, 0.01), gain: 0.11 });
    ring(b, { at: 0.32, f: hz('A5'), on: GLASS, tau: 0.5, gain: 0.3 });
    hall(b, { at: 0.3, dur: 1.7, notes: ['D4', 'A4'], env: swell(1.7, 0.12), gain: 0.5 });
    drive(b, 1.4);
  }],
  unleash: [1.9, -12, (b) => {
    thump(b, { f: 130, to: 28, tau: 0.36, gain: 1.5, dirt: 420 });
    whoosh(b, { dur: 0.9, lo: 300, hi: 3600, to: 240, peak: 0.12, gain: 0.9 });
    noise(b, { dur: 1.5, f: path([0, 2200], [1.4, 260]), q: 0.6, env: hit(0.34, 0.01), gain: 0.8 });
    for (const [n, g] of [['D2', 0.2], ['A2', 0.16], ['D3', 0.13], ['A3', 0.1]]) tone(b, { dur: 1.8, f: path([0, hz(n) * 0.94], [0.08, hz(n)]), shape: 'saw', env: hit(0.5, 0.01), gain: g });
    debris(b, { at: 0.05, dur: 0.8, n: 22, lo: 900, hi: 5200, gain: 0.3 });
    sparkle(b, { at: 0.1, dur: 1, n: 16, gain: 0.16, up: 1 });
    drive(b, 1.6);
  }],
  apart: [1.3, -23, (b) => {
    const d = hz('D5');
    for (const k of [1.06, 0.84]) tone(b, { dur: 1.1, f: path([0, d], [0.15, d], [1, d * k]), shape: 'tri', env: hit(0.34, 0.01), gain: 0.45 });
    noise(b, { at: 0.2, dur: 0.9, f: path([0, 1200], [0.9, 380]), q: 1.5, env: swell(0.9, 0.2), gain: 0.8 });
  }],
  sever_in: [0.46, -20, (b) => {
    // The air goes into the blade, not away from it.
    metal(b, { f: 1180, tau: 0.16, gain: 0.7, bite: 0.5 });
    noise(b, { dur: 0.42, f: path([0, 5200], [0.4, 500]), q: 1.2, env: hit(0.12, 0.002), gain: 0.9 });
    flip(b);
  }],
  sever: [1.1, -15, (b) => {
    noise(b, { dur: 0.16, f: path([0, 9000], [0.14, 2600]), q: 1.6, env: hit(0.04, 0.001), gain: 1.1 });
    metal(b, { f: 2140, tau: 0.42, gain: 0.5, bite: 0.6 });
    tone(b, { dur: 0.5, f: path([0, 96], [0.4, 30]), env: hit(0.16, 0.002), gain: 0.8 });
    // The other cuts, one after the other.
    for (let k = 1; k < 7; k++) {
      noise(b, { at: k * 0.027, dur: 0.1, f: path([0, between(6000, 9000)], [0.08, 2400]), q: 1.3, env: hit(0.018, 0.0006), gain: between(0.4, 0.75) });
      metal(b, { at: k * 0.027, f: between(1300, 2900), tau: 0.1, gain: 0.2, bite: 0.2 });
    }
  }],
  sever_hit: [2.4, -10.5, (b) => {
    thump(b, { f: 150, to: 26, tau: 0.42, gain: 1.8, dirt: 520 });
    noise(b, { dur: 1.7, f: path([0, 2800], [1.5, 170]), q: 0.55, env: hit(0.32, 0.003), gain: 1.2 });
    ring(b, { f: 1240, on: GLASS, tau: 0.34, gain: 0.3 });
    debris(b, { at: 0.03, dur: 1.4, n: 30, lo: 700, hi: 6400, gain: 0.35, on: GLASS });
    for (const n of ['D2', 'A2', 'D3']) tone(b, { dur: 2.1, f: hz(n), shape: 'saw', env: hit(0.55, 0.005), gain: 0.14 });
    drive(b, 1.7);
  }],
  // The world stops for a pair of eyes
  glare: [1.5, -14.5, (b) => {
    thump(b, { f: 84, to: 34, tau: 0.3, gain: 1.5, dirt: 240 });
    noise(b, { dur: 0.3, f: 900, env: hit(0.05), gain: 0.4, kind: 'low' });
    for (const n of ['D2', 'D#2', 'A2']) tone(b, { dur: 1.4, f: hz(n), shape: 'saw', env: hit(0.42, 0.006), gain: 0.17 });
    tone(b, { at: 0.05, dur: 1.3, f: hz('D#6'), shape: 'tri', env: (t) => swell(1.3, 0.25)(t) * (0.65 + 0.35 * Math.sin(t * 88)), gain: 0.07 });
    drive(b, 1.5);
  }],
  // A hand on the measuring stone: one reading, and then a second one.
  assay: [4.3, -20, (b) => {
    for (const n of ['D3', 'A3', 'D4']) tone(b, { at: 0.8, dur: 3.4, f: hz(n), shape: 'tri', env: (t) => Math.min(1, t / 0.7) * (0.5 + 0.5 * t / 3.4) * Math.min(1, (3.4 - t) * 60), gain: 0.16 });
    chime(b, 0.88, hz('A5'), 0.35, 0.5);
    ring(b, { at: 1.34, f: 2100, on: BAR, tau: 0.02, gain: 0.7 });
    ring(b, { at: 1.52, f: 1750, on: BAR, tau: 0.02, gain: 0.45 });
    for (let i = 0; i < 38; i++) ring(b, { at: 2.65 + 1.5 * Math.sqrt(i / 38), f: 1650 + 22 * i, on: BAR, tau: 0.012, gain: 0.3 + 0.012 * i });
    tone(b, { at: 2.58, dur: 1.62, f: path([0, 220], [1.62, 1480]), shape: 'saw', env: (t) => (t / 1.62) ** 1.7 * Math.min(1, (1.62 - t) * 80), gain: 0.16 });
    noise(b, { at: 2.58, dur: 1.62, f: path([0, 500], [1.62, 5200]), q: 2.4, env: (t) => (t / 1.62) ** 2 * Math.min(1, (1.62 - t) * 80), gain: 0.3 });
  }],
  alarm: [0.62, -25, (b) => {
    for (const at of [0, 0.27]) tone(b, { at, dur: 0.22, f: path([0, 830], [0.2, 660]), shape: 'square', env: stay(0.22, 0.006, 0.07), gain: 0.3 });
    pass(b, 'low', 2400);
  }],
  // Bodies
  thud: [0.4, -20, (b) => thump(b, { f: 118, to: 44, tau: 0.085, gain: 1, dirt: 520 })],
  jump: [0.26, -30, (b) => {
    whoosh(b, { dur: 0.2, lo: 300, hi: 1000, to: 600, peak: 0.3, gain: 0.8 });
    thump(b, { f: 120, to: 70, tau: 0.025, gain: 0.5, dirt: 800 });
  }],
  dodge: [0.36, -24, (b) => {
    whoosh(b, { dur: 0.3, lo: 500, hi: 2100, to: 380, peak: 0.28 });
    noise(b, { dur: 0.34, f: 240, q: 1, env: swell(0.34, 0.3), gain: 0.8 });
  }],
  hurt: [0.42, -16, (b) => {
    thump(b, { f: 165, to: 52, tau: 0.075, gain: 1.1, dirt: 900 });
    voice(b, { at: 0.02, dur: 0.2, f: path([0, 232], [0.2, 158]), env: swell(0.2, 0.18), gain: 1.1, form: [[640, 5, 1], [1180, 7, 0.5], [2500, 8, 0.15]], breath: 0.35, rough: 0.2 });
  }],
  death: [3.2, -16, (b) => {
    thump(b, { f: 105, to: 30, tau: 0.5, gain: 1.2, dirt: 260 });
    for (const n of ['D2', 'A2', 'D3', 'F3']) tone(b, { dur: 3.1, f: (t) => hz(n) * (1 - 0.03 * t), shape: 'saw', env: hit(0.9, 0.05), gain: 0.16 });
    pass(b, 'low', 700);
    chime(b, 0.1, hz('A4'), 0.16, 1.4);
    chime(b, 0.8, hz('D4'), 0.16, 1.4);
  }],
  drink: [0.95, -24, (b) => {
    tone(b, { dur: 0.09, f: path([0, 380], [0.05, 900]), env: hit(0.016, 0.001), gain: 0.9 });
    [0.17, 0.4, 0.62].forEach((at, k) => {
      tone(b, { at, dur: 0.16, f: path([0, 190], [0.06, 330 + 30 * k], [0.16, 210]), env: swell(0.16, 0.35), gain: 0.8 });
      noise(b, { at, dur: 0.13, f: path([0, 500], [0.1, 900]), q: 3, env: swell(0.13, 0.4), gain: 0.4 });
    });
  }],
  breath: [1.3, -29, (b) => {
    noise(b, { dur: 0.55, f: path([0, 700], [0.5, 1300]), q: 1.6, env: swell(0.55, 0.6), gain: 0.6 });
    noise(b, { at: 0.6, dur: 0.7, f: path([0, 900], [0.6, 420]), q: 1.6, env: swell(0.7, 0.25), gain: 1 });
  }],
  stomp: [0.9, -13, (b) => {
    thump(b, { f: 88, to: 30, tau: 0.2, gain: 1.4, dirt: 230 });
    noise(b, { dur: 0.2, f: 650, env: hit(0.045), gain: 0.55, kind: 'low' });
    debris(b, { at: 0.05, dur: 0.5, n: 12, lo: 350, hi: 1600, gain: 0.25 });
    drive(b, 1.5);
  }],
  hop: [0.2, -28, (b) => {
    tone(b, { dur: 0.13, f: path([0, 170], [0.11, 340]), env: swell(0.13, 0.25), gain: 0.8 });
    noise(b, { dur: 0.07, f: 900, q: 2, env: hit(0.015), gain: 0.35 });
  }],
  leap: [0.5, -23, (b) => whoosh(b, { dur: 0.44, lo: 240, hi: 1100, to: 300, peak: 0.35 })],
  // The warning on a blade, a quarter of a second before it lands.
  glint: [0.5, -24, (b) => {
    chime(b, 0, hz('E7'), 0.5, 0.10);
    chime(b, 0.018, hz('B7'), 0.35, 0.16);
    noise(b, { dur: 0.05, f: 8200, q: 2, env: hit(0.010, 0.0006), gain: 0.35 });
  }],
  // Magic
  cast: [0.7, -21, (b) => {
    whoosh(b, { dur: 0.42, lo: 500, hi: 2700, to: 1000, peak: 0.6, gain: 0.6 });
    chime(b, 0.05, hz('A5'), 0.35, 0.3);
    chime(b, 0.1, hz('E6'), 0.3, 0.3);
  }],
  cast_fire: [1.05, -18, (b) => {
    noise(b, { dur: 1, f: path([0, 300], [0.12, 2300], [1, 380]), q: 0.6, env: (t) => swell(1, 0.14)(t) * (0.72 + 0.28 * Math.sin(t * 115 + 3 * Math.sin(t * 31))), gain: 1.1, kind: 'low' });
    noise(b, { dur: 0.4, f: path([0, 900], [0.1, 3500], [0.4, 1500]), env: swell(0.4, 0.25), gain: 0.5 });
    for (let k = 0; k < 26; k++) noise(b, { at: 0.08 + 0.8 * rnd(), dur: 0.02, f: between(1800, 6000), q: 2, env: hit(0.003, 0.0004), gain: rnd() ** 2 });
  }],
  cast_ice: [1.05, -19, (b) => {
    noise(b, { dur: 0.5, f: path([0, 2200], [0.2, 7800], [0.5, 5000]), q: 1.2, env: swell(0.5, 0.25), gain: 0.4 });
    debris(b, { dur: 0.55, n: 26, lo: 1900, hi: 7800, tau: 0.05, gain: 0.5, on: GLASS, dense: 1.2 });
    ring(b, { f: 920, on: GLASS, tau: 0.22, gain: 0.4 });
    noise(b, { dur: 0.06, f: 1300, env: hit(0.01, 0.0005), gain: 0.7 });
  }],
  cast_storm: [1.1, -17, (b) => {
    let on = 1;
    noise(b, { dur: 0.34, f: 3300, q: 0.5, env: (t) => { if (rnd() < 0.09) on = rnd() < 0.55 ? 1 : 0.12; return on * hit(0.13, 0.001)(t); }, gain: 1.1 });
    tone(b, { dur: 0.3, f: () => between(90, 210), shape: 'pulse', env: hit(0.1, 0.001), gain: 0.4 });
    noise(b, { at: 0.02, dur: 1, f: path([0, 900], [0.9, 120]), env: hit(0.26, 0.02), gain: 0.9, kind: 'low' });
    drive(b, 1.6);
  }],
  cast_wind: [0.95, -20, (b) => {
    whoosh(b, { dur: 0.9, lo: 260, hi: 1500, to: 320, peak: 0.35, q: 1.6 });
    noise(b, { dur: 0.8, f: (t) => 820 + 260 * Math.sin(t * 17), q: 9, env: swell(0.8, 0.35), gain: 0.35 });
  }],
  cast_earth: [1.05, -16, (b) => {
    thump(b, { f: 96, to: 36, tau: 0.2, gain: 1.2, dirt: 420 });
    noise(b, { dur: 0.9, f: 210, env: (t) => swell(0.9, 0.2)(t) * (0.6 + 0.4 * Math.sin(t * 62)), gain: 1, kind: 'low' });
    debris(b, { at: 0.02, dur: 0.65, n: 22, lo: 260, hi: 1700, tau: 0.03, gain: 0.55 });
    drive(b, 1.3);
  }],
  cast_water: [1.0, -19, (b) => {
    noise(b, { dur: 0.8, f: path([0, 500], [0.18, 1900], [0.8, 420]), q: 0.8, env: swell(0.8, 0.22), gain: 0.8 });
    bubbles(b, { at: 0.04, dur: 0.62, n: 30, lo: 260, hi: 1500, gain: 0.55 });
  }],
  cast_light: [1.5, -20, (b) => {
    for (const [n, g] of [['D5', 1], ['A5', 0.8], ['E6', 0.5], ['A6', 0.3]]) for (const d of [0.998, 1.0025]) tone(b, { dur: 1.45, f: hz(n) * d, env: (t) => hit(0.38, 0.05)(t), gain: 0.2 * g });
    sparkle(b, { at: 0.03, dur: 0.6, n: 14, gain: 0.18, tau: 0.25, up: 1 });
    noise(b, { dur: 0.5, f: 8200, q: 1, env: swell(0.5, 0.2), gain: 0.12 });
  }],
  cast_shade: [1.1, -18, (b) => {
    for (const f of [58, 61.7, 87, 116.5]) tone(b, { dur: 0.95, f: (t) => f * (1.25 - 0.3 * t), shape: 'saw', env: swell(0.95, 0.45, 1.3), gain: 0.3 });
    pass(b, 'low', 620);
    noise(b, { dur: 0.9, f: path([0, 3600], [0.45, 900], [0.9, 2600]), q: 4, env: swell(0.9, 0.45), gain: 0.45 });
    thump(b, { at: 0.4, f: 80, to: 34, tau: 0.16, gain: 0.6, dirt: 260 });
  }],
  ward: [1.15, -20, (b) => {
    for (const [n, at] of [['D5', 0], ['A5', 0.05], ['E6', 0.1]]) {
      ring(b, { at, f: hz(n), on: [1, 2.01, 3.4], tau: 0.36, gain: 0.35, soft: 0.02 });
      tone(b, { at, dur: 1, f: hz(n), env: swell(1, 0.12), gain: 0.12 });
    }
    noise(b, { dur: 0.7, f: path([0, 900], [0.2, 3600], [0.7, 2200]), q: 2, env: swell(0.7, 0.25), gain: 0.25 });
  }],
  ward_hit: [0.5, -18, (b) => {
    ring(b, { f: between(820, 900), on: GLASS, tau: 0.13, gain: 0.8 });
    thump(b, { f: 180, to: 80, tau: 0.045, gain: 0.8, dirt: 1700 });
  }],
  ward_break: [1.3, -15, (b) => {
    noise(b, { dur: 0.16, f: 3200, q: 0.5, env: hit(0.04, 0.0006), gain: 1 });
    debris(b, { dur: 0.85, n: 46, lo: 1500, hi: 8800, tau: 0.045, gain: 0.7, on: GLASS });
    thump(b, { f: 150, to: 46, tau: 0.12, gain: 1, dirt: 900 });
  }],
  heal: [1.9, -22, (b) => {
    ['D5', 'G5', 'A5', 'D6', 'E6'].forEach((n, k) => chime(b, 0.075 * k, hz(n), 0.5 - 0.05 * k, 0.6));
    for (const n of ['D4', 'A4', 'D5']) tone(b, { dur: 1.5, f: hz(n), shape: 'tri', env: swell(1.5, 0.25), gain: 0.14 });
    noise(b, { dur: 1, f: 5200, q: 1.4, env: swell(1, 0.35), gain: 0.05 });
  }],
  bind: [4.2, -14.5, (b) => {
    noise(b, { dur: 1.15, f: path([0, 160], [1.15, 1900]), q: 1.2, env: (t) => (t / 1.15) ** 2.4 * Math.min(1, (1.15 - t) * 50), gain: 0.9 });
    tone(b, { dur: 1.15, f: path([0, 41], [1.15, 82]), shape: 'saw', env: (t) => (t / 1.15) ** 2 * Math.min(1, (1.15 - t) * 50), gain: 0.35 });
    thump(b, { at: 1.16, f: 105, to: 28, tau: 0.42, gain: 1.7, dirt: 420 });
    hall(b, { at: 1.16, dur: 2.9, notes: ['D3', 'A3', 'D4', 'F4'], env: (t) => Math.min(1, t / 0.12) * Math.exp(-t / 1.05), gain: 1.6 });
    sparkle(b, { at: 1.25, dur: 1.6, n: 18, notes: chimes(5, 6), gain: 0.12, tau: 0.5 });
  }],
  summon: [1.8, -17, (b) => {
    whoosh(b, { dur: 0.75, lo: 140, hi: 1500, to: 240, peak: 0.6, q: 1.4 });
    thump(b, { at: 0.42, f: 98, to: 34, tau: 0.22, gain: 1.1, dirt: 360 });
    hall(b, { at: 0.38, dur: 1.4, notes: ['D3', 'A3', 'E4'], env: hit(0.42, 0.06), gain: 0.9 });
  }],
  dismiss: [1.3, -22, (b) => {
    hall(b, { dur: 1.1, notes: ['D3', 'A3', 'E4'], env: hit(0.35, 0.04), gain: 0.8 });
    noise(b, { dur: 1.1, f: path([0, 1500], [1, 220]), q: 1.5, env: swell(1.1, 0.16), gain: 0.6 });
  }],
  dissolve: [1.7, -25, (b) => {
    noise(b, { dur: 1.5, f: path([0, 900], [1.5, 6200]), q: 1.2, env: swell(1.5, 0.12), gain: 0.35 });
    sparkle(b, { dur: 1.2, n: 22, notes: chimes(5, 7), gain: 0.25, tau: 0.2, up: 1, dense: 1.3 });
    thump(b, { f: 90, to: 40, tau: 0.12, gain: 0.5, dirt: 300 });
  }],
  blink: [0.42, -21, (b) => {
    tone(b, { dur: 0.16, f: path([0, 2400], [0.13, 160]), env: swell(0.16, 0.2), gain: 0.5, ratio: 1.41, depth: 2 });
    whoosh(b, { at: 0.02, dur: 0.34, lo: 2600, hi: 700, to: 2800, peak: 0.4, gain: 0.7 });
  }],
  boom: [2.2, -13.5, (b) => {
    noise(b, { dur: 2.1, f: path([0, 2600], [0.12, 700], [2, 70]), q: 0.6, env: hit(0.36, 0.002), gain: 1.4, kind: 'low' });
    thump(b, { f: 92, to: 27, tau: 0.45, gain: 1.5, dirt: 300 });
    debris(b, { at: 0.12, dur: 1.2, n: 24, lo: 240, hi: 1500, gain: 0.22 });
    drive(b, 2.2);
  }],
  slowmo: [1.4, -18, (b) => {
    tone(b, { dur: 1.3, f: path([0, 640], [0.9, 46]), shape: 'tri', env: hit(0.42, 0.01), gain: 0.5 });
    noise(b, { dur: 1.3, f: path([0, 6000], [0.8, 130]), q: 1.6, env: hit(0.36, 0.005), gain: 0.8, kind: 'low' });
    chime(b, 0, hz('D7'), 0.35, 0.4);
  }],
  focus_on: [1.5, -18, (b) => {
    noise(b, { dur: 0.6, f: path([0, 3500], [0.6, 160]), q: 2, env: swell(0.6, 0.75), gain: 0.7, kind: 'low' });
    thump(b, { at: 0.42, f: 82, to: 41, tau: 0.32, gain: 1.1, dirt: 180 });
    for (const [n, g] of [['D4', 1], ['A4', 0.7], ['E5', 0.45]]) tone(b, { at: 0.35, dur: 1.1, f: hz(n), shape: 'tri', env: hit(0.35, 0.08), gain: 0.16 * g });
    [0.4, 0.85].forEach((at, k) => ring(b, { at, f: k ? 1750 : 2100, on: BAR, tau: 0.014, gain: 0.5 }));
  }],
  focus_off: [0.8, -22, (b) => {
    noise(b, { dur: 0.6, f: path([0, 180], [0.55, 5200]), q: 1.6, env: swell(0.6, 0.7), gain: 0.7, kind: 'low' });
    chime(b, 0.42, hz('A5'), 0.35, 0.25);
  }],
  spell_learned: [2.1, -20, (b) => {
    ['D5', 'A5', 'E5', 'A5', 'D6', 'E6', 'A6'].forEach((n, k) => chime(b, 0.07 * k, hz(n), 0.5, 0.45 + 0.05 * k));
    for (const n of ['D3', 'A3', 'E4']) tone(b, { at: 0.3, dur: 1.7, f: hz(n), shape: 'tri', env: swell(1.7, 0.15), gain: 0.16 });
    sparkle(b, { at: 0.4, dur: 0.9, n: 12, gain: 0.12 });
  }],
  // The System and Aldovic
  system: [0.75, -23, (b) => {
    for (const [n, at] of [['A5', 0], ['E6', 0.085]]) {
      tone(b, { at, dur: 0.5, f: hz(n), env: hit(0.13, 0.003), gain: 0.4, ratio: 2, depth: (t) => 1.4 * Math.exp(-t / 0.05) });
      tone(b, { at, dur: 0.5, f: hz(n) * 2.003, env: hit(0.07, 0.003), gain: 0.12 });
    }
    noise(b, { dur: 0.12, f: 5200, q: 2, env: swell(0.12, 0.2), gain: 0.12 });
  }],
  level: [2.6, -16.5, (b) => {
    ['D5', 'A5', 'D6', 'E6', 'A6'].forEach((n, k) => {
      const at = [0, 0.1, 0.2, 0.33, 0.46][k];
      chime(b, at, hz(n), 0.6, 0.75);
      tone(b, { at, dur: 1.3, f: hz(n), env: hit(0.3, 0.004), gain: 0.2, ratio: 2, depth: (t) => 1.6 * Math.exp(-t / 0.08) });
    });
    for (const n of ['D3', 'A3', 'D4', 'E4', 'A4']) for (const d of [0.997, 1.003]) tone(b, { at: 0.42, dur: 2.1, f: hz(n) * d, shape: 'saw', env: swell(2.1, 0.1), gain: 0.05 });
    whoosh(b, { dur: 0.62, lo: 400, hi: 5200, to: 5000, peak: 0.85, gain: 0.35 });
    thump(b, { at: 0.44, f: 100, to: 44, tau: 0.22, gain: 0.7, dirt: 400 });
    sparkle(b, { at: 0.5, dur: 1.3, n: 20, gain: 0.12, tau: 0.3 });
  }],
  callout: [0.5, -18, (b) => {
    chime(b, 0, hz('E6'), 0.7, 0.14);
    chime(b, 0.075, hz('A6'), 0.9, 0.2);
    tone(b, { at: 0.075, dur: 0.3, f: hz('A5'), shape: 'tri', env: hit(0.07), gain: 0.3 });
  }],
  talk_aldovic: [0.6, -28, (b) => {
    chime(b, 0, hz('D5'), 0.5, 0.2);
    chime(b, 0.07, hz('A5'), 0.45, 0.24);
  }],
  talk_high: [0.62, -31, (b) => murmur(b, 285, 4, 1.15)],
  talk_mid: [0.66, -31, (b) => murmur(b, 196, 4, 1.02)],
  talk_low: [0.7, -31, (b) => murmur(b, 112, 4, 0.92)],
  talk_king: [1.15, -26, (b) => {
    murmur(b, 62, 5, 0.8);
    hall(b, { dur: 1, notes: ['D2', 'A2'], env: swell(1, 0.3), gain: 0.35, dark: 500 });
  }],
  pick: [0.16, -29, (b) => {
    ring(b, { f: 1050, on: BAR, tau: 0.03, gain: 0.7 });
    noise(b, { dur: 0.03, f: 2600, env: hit(0.004, 0.0005), gain: 0.35 });
  }],
  next: [0.12, -31, (b) => ring(b, { f: 760, on: BAR, tau: 0.02, gain: 0.7 })],
  point: [0.14, -30, (b) => ring(b, { f: 2350, on: [1, 2.4], tau: 0.022, gain: 0.7 })],
  deny: [0.3, -25, (b) => {
    for (const at of [0, 0.12]) tone(b, { at, dur: 0.1, f: 147, shape: 'pulse', env: stay(0.1, 0.004, 0.03), gain: 0.4 });
    pass(b, 'low', 900);
  }],
  lock: [0.24, -25, (b) => {
    ring(b, { f: 1900, on: BAR, tau: 0.02, gain: 0.5 });
    tone(b, { at: 0.03, dur: 0.16, f: path([0, 780], [0.1, 1170]), env: hit(0.04), gain: 0.35 });
  }],
  quest: [1.5, -22, (b) => {
    noise(b, { dur: 0.22, f: path([0, 2600], [0.2, 5200]), q: 1, env: (t) => swell(0.22, 0.5)(t) * (0.6 + 0.4 * Math.sin(t * 190)), gain: 0.22 });
    [['G5', 0.1], ['A5', 0.24], ['D6', 0.38]].forEach(([n, at]) => chime(b, at, hz(n), 0.6, 0.5));
  }],
  scan: [1.7, -23, (b) => {
    tone(b, { dur: 0.5, f: path([0, 880], [0.2, 1760], [0.5, 1318]), env: hit(0.16, 0.02), gain: 0.6 });
    noise(b, { dur: 0.9, f: path([0, 700], [0.8, 5600]), q: 5, env: swell(0.9, 0.2), gain: 0.25 });
    echo(b, 0.23, 0.45, 0.5);
  }],
  // Moments
  boss: [3.6, -12.5, (b) => {
    thump(b, { f: 100, to: 27, tau: 0.5, gain: 1.6, dirt: 300 });
    for (const n of ['D2', 'A2', 'Eb3', 'D3']) for (const d of [0.994, 1.006]) tone(b, { dur: 3.4, f: hz(n) * d, shape: 'saw', env: (t) => Math.min(1, t / 0.04) * Math.exp(-t / 1.1), gain: 0.2 });
    pass(b, 'low', 1400);
    hall(b, { at: 0.05, dur: 3.3, notes: ['D3', 'Ab3', 'D4'], env: hit(1, 0.15), gain: 0.9 });
    metal(b, { f: 178, tau: 1.1, gain: 0.35, bite: 0.6 });
    drive(b, 1.4);
  }],
  boss_down: [5, -13, (b) => {
    noise(b, { dur: 3, f: path([0, 3000], [0.2, 700], [3, 60]), q: 0.6, env: hit(0.6, 0.004), gain: 1.1, kind: 'low' });
    thump(b, { f: 96, to: 25, tau: 0.6, gain: 1.5, dirt: 300 });
    hall(b, { at: 0.3, dur: 4.4, notes: ['D3', 'A3', 'D4', 'E4', 'A4'], env: swell(4.4, 0.2), gain: 1.1 });
    ['A5', 'E5', 'D5', 'A4', 'D4'].forEach((n, k) => chime(b, 0.6 + 0.26 * k, hz(n), 0.35, 1.2));
    sparkle(b, { at: 0.8, dur: 3, n: 40, gain: 0.12, tau: 0.4 });
  }],
  gate: [4.2, -14, (b) => {
    noise(b, { dur: 3.3, f: (t) => 170 + 50 * Math.sin(t * 9), env: (t) => stay(3.3, 0.5, 0.3)(t) * (0.6 + 0.4 * Math.sin(t * 83)), gain: 1.3, kind: 'low' });
    noise(b, { dur: 3.2, f: (t) => 900 + 300 * Math.sin(t * 23), q: 1.6, env: (t) => stay(3.2, 0.5, 0.3)(t) * (0.35 + 0.3 * Math.sin(t * 47)), gain: 0.4 });
    debris(b, { at: 0.3, dur: 2.8, n: 30, lo: 300, hi: 1500, gain: 0.3, dense: 1 });
    thump(b, { at: 3.25, f: 98, to: 29, tau: 0.35, gain: 1.8, dirt: 400 });
    metal(b, { at: 3.25, f: 131, tau: 0.6, gain: 0.35 });
  }],
  door: [1.4, -21, (b) => {
    voice(b, { dur: 0.85, f: path([0, 62], [0.3, 118], [0.6, 84], [0.85, 140]), env: stay(0.85, 0.08, 0.2), gain: 0.8, form: [[720, 9, 1], [1450, 12, 0.7], [2600, 12, 0.3]], rough: 0.7, breath: 0.05, wobble: 0.05 });
    thump(b, { at: 0.92, f: 120, to: 56, tau: 0.1, gain: 1.2, dirt: 700 });
    ring(b, { at: 0.92, f: 210, on: ROCK, tau: 0.05, gain: 0.5 });
  }],
  chest: [1.9, -20, (b) => {
    ring(b, { f: 900, on: STEEL, tau: 0.03, gain: 0.5 });
    voice(b, { at: 0.1, dur: 0.4, f: path([0, 90], [0.4, 170]), env: stay(0.4, 0.05, 0.1), gain: 0.6, form: [[820, 10, 1], [1700, 12, 0.6]], rough: 0.6, wobble: 0.05 });
    thump(b, { at: 0.5, f: 150, to: 80, tau: 0.05, gain: 0.7, dirt: 800 });
    ['A5', 'D6', 'E6', 'A6'].forEach((n, k) => chime(b, 0.55 + 0.08 * k, hz(n), 0.4, 0.45));
  }],
  rift: [2.4, -15, (b) => {
    noise(b, { dur: 1.5, f: (t) => 900 + 700 * Math.sin(t * 40 + 5 * Math.sin(t * 13)) * Math.exp(-t), q: 3, env: swell(1.5, 0.2), gain: 1 });
    for (const f of [55, 58.3, 82.4]) tone(b, { dur: 2.3, f: (t) => f * (1 + 0.35 * Math.exp(-t * 2)), shape: 'saw', env: swell(2.3, 0.2), gain: 0.25 });
    thump(b, { at: 0.12, f: 100, to: 31, tau: 0.35, gain: 1.1, dirt: 300 });
    drive(b, 1.5);
  }],
  waystone: [3.2, -18, (b) => {
    noise(b, { dur: 0.7, f: 260, env: swell(0.7, 0.3), gain: 0.7, kind: 'low' });
    for (const [n, at] of [['D3', 0], ['A3', 0.18], ['D4', 0.36], ['A4', 0.54], ['E5', 0.72]]) ring(b, { at, f: hz(n), on: [1, 2, 3.01, 4.03], amps: [1, 0.4, 0.2, 0.1], tau: [1, 0.7, 0.4, 0.25], gain: 0.4, soft: 0.05 });
    sparkle(b, { at: 0.7, dur: 1.4, n: 16, gain: 0.12, tau: 0.35 });
  }],
  travel: [2.3, -17, (b) => {
    whoosh(b, { dur: 1.25, lo: 180, hi: 4200, to: 700, peak: 0.62, gain: 0.9 });
    sparkle(b, { dur: 1.1, n: 26, notes: chimes(4, 7), gain: 0.25, up: 1, tau: 0.3 });
    for (const n of ['D4', 'A4', 'E5']) tone(b, { at: 0.7, dur: 1.5, f: hz(n), shape: 'tri', env: hit(0.45, 0.06), gain: 0.15 });
  }],
  nightfall: [4.6, -17, (b) => {
    noise(b, { dur: 4.4, f: (t) => 420 + 160 * Math.sin(t * 2.1), q: 5, env: swell(4.4, 0.4), gain: 0.6 });
    hall(b, { at: 0.2, dur: 4.2, notes: ['D3', 'A3', 'F4'], env: swell(4.2, 0.3), gain: 0.9, dark: 700 });
    for (const n of ['D2', 'A2']) tone(b, { dur: 4.3, f: hz(n), shape: 'tri', env: swell(4.3, 0.3), gain: 0.22 });
    chime(b, 1.1, hz('A5'), 0.16, 1.2);
    chime(b, 1.9, hz('F5'), 0.14, 1.2);
  }],
  dawn: [6, -16, (b) => {
    for (const [n, at] of [['D3', 0], ['A3', 0.3], ['D4', 0.7], ['F#4', 1.2], ['A4', 1.7], ['D5', 2.2]]) for (const d of [0.997, 1.003]) tone(b, { at, dur: 5.8 - at, f: hz(n) * d, shape: 'saw', env: swell(5.8 - at, 0.4), gain: 0.07 });
    pass(b, 'low', 2100);
    hall(b, { at: 1.4, dur: 4.4, notes: ['D4', 'F#4', 'A4'], env: swell(4.4, 0.4), gain: 0.6, dark: 1500 });
    ['D5', 'F#5', 'A5', 'D6', 'F#6', 'A6'].forEach((n, k) => chime(b, 2.1 + 0.16 * k, hz(n), 0.3, 1.1));
    sparkle(b, { at: 2.5, dur: 2.6, n: 26, notes: ['D6', 'F#6', 'A6', 'D7', 'E7'].map(hz), gain: 0.1, tau: 0.4 });
  }],
  bell: [7, -16, (b) => ring(b, { f: 147, on: [0.5, 1, 1.19, 1.5, 2, 2.52, 3.01, 4.08, 5.4, 6.8], amps: [0.6, 1, 0.75, 0.45, 0.9, 0.35, 0.3, 0.22, 0.14, 0.09], tau: [3, 2, 1.7, 1.2, 1.1, 0.8, 0.6, 0.4, 0.25, 0.15], gain: 0.5, soft: 0.001 })],
  rune_bad: [1.3, -18, (b) => {
    for (const f of [98, 103.8, 138.6]) ring(b, { f, on: ROCK, tau: 0.35, gain: 0.5, soft: 0.002 });
    thump(b, { f: 90, to: 40, tau: 0.16, gain: 0.8, dirt: 350 });
  }],
  // Village
  anvil: [1.7, -16, (b) => {
    [0, 0.42].forEach((at, k) => {
      metal(b, { at, f: 1130 * (k ? 1.012 : 1), tau: 0.4, gain: 1 - 0.25 * k, bite: 1 });
      thump(b, { at, f: 210, to: 90, tau: 0.04, gain: 0.8, dirt: 2000 });
    });
  }],
  brew: [1.7, -23, (b) => {
    bubbles(b, { dur: 1.3, n: 44, lo: 240, hi: 1100, gain: 0.6 });
    ring(b, { at: 0.08, f: 2350, on: GLASS, tau: 0.09, gain: 0.35 });
    ring(b, { at: 1.15, f: 1980, on: GLASS, tau: 0.16, gain: 0.45 });
  }],
  coin: [0.6, -23, (b) => {
    [[0, 3130], [0.065, 3890], [0.11, 3400]].forEach(([at, f], k) => ring(b, { at, f, on: [1, 1.71, 2.58], tau: 0.1, gain: 0.5 - 0.1 * k }));
  }],
  // Beasts
  howl: [2.7, -17, (b) => {
    const f = path([0, 250], [0.35, 470], [1.4, 520], [2.5, 330]);
    voice(b, { dur: 2.6, f: (t) => f(t) * (1 + 0.012 * Math.sin(t * 33)), env: stay(2.6, 0.25, 0.8), form: [[(t) => f(t) * 1.02, 4, 1], [(t) => 700 + 120 * Math.sin(t * 2), 6, 0.5], [1500, 8, 0.12]], breath: 0.12, tilt: 1300, wobble: 0.006 });
    echo(b, 0.31, 0.35, 0.3);
  }],
  growl: [1.15, -19, (b) => {
    voice(b, { dur: 1.1, f: path([0, 62], [0.5, 80], [1.1, 58]), env: swell(1.1, 0.3, 0.7), rough: 0.9, breath: 0.4, wobble: 0.05, form: [[330, 3, 1], [820, 4, 0.8], [1900, 5, 0.35]], tilt: 2600 });
    drive(b, 2.4);
  }],
  snarl: [0.7, -17, (b) => {
    voice(b, { dur: 0.66, f: path([0, 90], [0.3, 172], [0.66, 105]), env: swell(0.66, 0.35, 0.7), rough: 0.9, breath: 0.6, wobble: 0.06, form: [[520, 3, 1], [1350, 4, 1], [2700, 5, 0.6]], tilt: 4000 });
    drive(b, 3);
  }],
  yelp: [0.32, -20, (b) => voice(b, { dur: 0.28, f: path([0, 520], [0.06, 1010], [0.28, 430]), env: swell(0.28, 0.2), form: [[1000, 4, 1], [2100, 6, 0.5]], breath: 0.12, tilt: 3000 })],
  whine: [0.75, -27, (b) => voice(b, { dur: 0.7, f: path([0, 520], [0.25, 780], [0.7, 560]), env: swell(0.7, 0.35), form: [[900, 4, 1], [1900, 6, 0.3]], breath: 0.1, tilt: 1600 })],
  snap: [0.2, -18, (b) => {
    ring(b, { f: 1250, on: ROCK, tau: 0.014, gain: 0.9 });
    noise(b, { dur: 0.05, f: 2400, env: hit(0.008, 0.0005), gain: 0.9 });
    thump(b, { f: 200, to: 110, tau: 0.02, gain: 0.6, dirt: 1200 });
  }],
  splat: [0.5, -19, (b) => {
    noise(b, { dur: 0.22, f: path([0, 2400], [0.16, 420]), q: 1.6, env: hit(0.045, 0.002), gain: 1 });
    tone(b, { dur: 0.16, f: path([0, 260], [0.12, 90]), env: hit(0.045), gain: 0.9 });
    bubbles(b, { at: 0.04, dur: 0.22, n: 9, lo: 380, hi: 1500, gain: 0.5 });
  }],
  squish: [0.3, -27, (b) => {
    noise(b, { dur: 0.2, f: path([0, 500], [0.08, 1500], [0.2, 600]), q: 4, env: swell(0.2, 0.3), gain: 1 });
    bubbles(b, { dur: 0.14, n: 5, lo: 350, hi: 1000, gain: 0.45 });
  }],
  blip: [0.16, -26, (b) => tone(b, { dur: 0.13, f: path([0, 390], [0.1, 860]), env: swell(0.13, 0.25), gain: 0.8 })],
  pop: [0.12, -22, (b) => {
    tone(b, { dur: 0.07, f: path([0, 420], [0.045, 1500]), env: hit(0.014, 0.001), gain: 1 });
    noise(b, { dur: 0.02, f: 3000, env: hit(0.003, 0.0004), gain: 0.4 });
  }],
  cackle: [1.0, -20, (b) => {
    let at = 0;
    for (let k = 0; k < 6; k++) {
      const f = 430 * between(0.92, 1.12) * (1 - 0.05 * k);
      voice(b, { at, dur: 0.1, f: path([0, f * 1.15], [0.1, f * 0.82]), env: swell(0.1, 0.2), rough: 0.5, breath: 0.35, form: [[780, 5, 1], [1900, 6, 0.8], [3300, 7, 0.4]], tilt: 4000 });
      at += between(0.1, 0.145);
    }
  }],
  grunt: [0.42, -20, (b) => voice(b, { dur: 0.36, f: path([0, 142], [0.36, 84]), env: swell(0.36, 0.2), rough: 0.6, breath: 0.35, form: [[420, 4, 1], [980, 6, 0.6], [2300, 7, 0.2]], tilt: 2400 })],
  yap: [0.26, -20, (b) => voice(b, { dur: 0.2, f: path([0, between(320, 390)], [0.05, 460], [0.2, 250]), env: swell(0.2, 0.2), rough: 0.55, breath: 0.35, form: [[820, 5, 1], [1700, 6, 0.8], [3100, 7, 0.3]], tilt: 3600 })],
  croak: [0.5, -21, (b) => voice(b, { dur: 0.44, f: path([0, 52], [0.2, 74], [0.44, 48]), env: swell(0.44, 0.3), rough: 0.8, breath: 0.2, form: [[path([0, 420], [0.44, 700]), 6, 1], [1500, 7, 0.5]], tilt: 2600 })],
  // Stone
  rumble: [2, -17, (b) => {
    noise(b, { dur: 1.95, f: 130, env: (t) => swell(1.95, 0.35)(t) * (0.65 + 0.35 * Math.sin(t * 51 + 2 * Math.sin(t * 17))), gain: 1.4, kind: 'low' });
    debris(b, { at: 0.2, dur: 1.4, n: 14, lo: 240, hi: 900, gain: 0.25, dense: 1 });
  }],
  stone: [0.6, -19, (b) => {
    ring(b, { f: between(300, 380), on: ROCK, tau: 0.045, gain: 1 });
    noise(b, { dur: 0.4, f: path([0, 1500], [0.4, 600]), q: 1.4, env: (t) => hit(0.11)(t) * (0.6 + 0.4 * Math.sin(t * 170)), gain: 0.55 });
    thump(b, { f: 120, to: 60, tau: 0.05, gain: 0.8, dirt: 500 });
  }],
  crumble: [1.7, -18, (b) => {
    debris(b, { dur: 1.25, n: 54, lo: 220, hi: 2200, tau: 0.028, gain: 0.8 });
    noise(b, { dur: 1.3, f: path([0, 900], [1.2, 260]), env: hit(0.35, 0.02), gain: 0.55, kind: 'low' });
  }],
  collapse: [3, -12, (b) => {
    debris(b, { dur: 2.3, n: 90, lo: 150, hi: 1900, tau: 0.04, gain: 0.8 });
    noise(b, { dur: 2.8, f: path([0, 1400], [0.4, 420], [2.8, 90]), env: hit(0.7, 0.03), gain: 1.1, kind: 'low' });
    thump(b, { f: 90, to: 26, tau: 0.4, gain: 1.5, dirt: 300 });
    thump(b, { at: 0.52, f: 80, to: 30, tau: 0.3, gain: 1, dirt: 260 });
    drive(b, 1.6);
  }],
  // Feet
  step_grass: [0.22, -36, (b) => {
    noise(b, { dur: 0.13, f: between(2600, 3800), q: 0.8, env: swell(0.13, 0.2, 1.4), gain: 0.6 });
    noise(b, { at: between(0.03, 0.06), dur: 0.1, f: between(3600, 5200), q: 1, env: swell(0.1, 0.25), gain: 0.35 });
    thump(b, { f: 105, to: 66, tau: 0.024, gain: 0.7, dirt: 420 });
  }],
  step_dirt: [0.2, -34, (b) => {
    thump(b, { f: between(115, 135), to: 70, tau: 0.028, gain: 0.9, dirt: 800 });
    for (let k = 0; k < 7; k++) noise(b, { at: 0.004 + 0.07 * rnd(), dur: 0.015, f: between(1500, 4200), q: 1.6, env: hit(0.003, 0.0004), gain: 0.5 * rnd() });
  }],
  step_stone: [0.18, -33, (b) => {
    ring(b, { f: between(620, 760), on: ROCK, tau: 0.011, gain: 0.8 });
    noise(b, { dur: 0.05, f: 2300, env: hit(0.007, 0.0005), gain: 0.5 });
    thump(b, { f: 140, to: 85, tau: 0.02, gain: 0.7, dirt: 900 });
  }],
  step_wood: [0.24, -32, (b) => {
    ring(b, { f: between(180, 215), on: [1, 2.3, 3.9], tau: 0.035, gain: 0.9 });
    noise(b, { dur: 0.05, f: 1200, env: hit(0.009, 0.0008), gain: 0.4 });
  }],
  step_water: [0.42, -31, (b) => {
    noise(b, { dur: 0.3, f: path([0, 800], [0.08, 2300], [0.3, 1100]), q: 0.9, env: swell(0.3, 0.2), gain: 0.7 });
    bubbles(b, { at: 0.05, dur: 0.22, n: 9, lo: 500, hi: 1900, gain: 0.35 });
  }],
  // The first night
  buzz: [0.55, -30, (b) => {
    for (const at of [0, 0.24]) tone(b, { at, dur: 0.17, f: 168, shape: 'pulse', env: stay(0.17, 0.01, 0.03), gain: 0.5 });
    pass(b, 'low', 700);
  }],
  // The evening before all this
  sent: [0.24, -30, (b) => {
    tone(b, { dur: 0.2, f: path([0, 520], [0.12, 1180]), env: swell(0.2, 0.3), gain: 0.6 });
    noise(b, { dur: 0.18, f: path([0, 900], [0.16, 3600]), q: 1.2, env: swell(0.18, 0.6), gain: 0.25 });
  }],
  // The green light, for those who listen for it.
  signal: [1.5, -29, (b) => {
    for (let k = 0; k < 3; k++) {
      const at = 0.02 + k * 0.42;
      tone(b, { at, dur: 0.11, f: path([0, 2350], [0.1, 1760]), env: hit(0.05, 0.004), gain: 0.5 });
      tone(b, { at: at + 0.13, dur: 0.09, f: path([0, 2090], [0.08, 1570]), env: hit(0.04, 0.004), gain: 0.4 });
    }
    echo(b, 0.11, 0.3, 0.3);
  }],
  brolly: [0.75, -24, (b) => {
    noise(b, { dur: 0.2, f: path([0, 500], [0.12, 1900], [0.2, 700]), q: 0.8, env: swell(0.2, 0.55), gain: 1 });
    thump(b, { at: 0.13, f: 150, to: 70, tau: 0.05, gain: 0.7, dirt: 900 });
    ring(b, { at: 0.14, f: 1850, on: BAR, tau: 0.02, gain: 0.35 });
    for (let k = 0; k < 9; k++) noise(b, { at: 0.2 + rnd() * 0.45, dur: 0.02, f: between(1100, 2600), q: 3, env: hit(0.004, 0.0006), gain: between(0.1, 0.4) });
  }],
  meow: [0.72, -24, (b) => {
    const mouth = [[path([0, 320], [0.16, 860], [0.42, 780], [0.64, 420]), 5, 1], [path([0, 2300], [0.16, 1900], [0.42, 1300], [0.64, 900]), 6, 0.7], [3400, 7, 0.18]];
    voice(b, { dur: 0.66, f: path([0, 560], [0.14, 780], [0.36, 700], [0.64, 470]), env: swell(0.66, 0.35, 0.8), form: mouth, breath: 0.09, tilt: 3200, wobble: 0.01 });
  }],
  horn: [1.7, -13, (b) => {
    // Three trumpets on a roof, coming closer.
    const env = (t) => stay(1.6, 0.03, 0.1)(t) * (0.35 + 0.65 * Math.min(1, t / 1.1));
    for (const f of [311, 370, 466]) for (const d of [0.997, 1.004]) tone(b, { dur: 1.6, f: path([0, f * d * 1.045], [1.6, f * d * 1.06]), shape: 'saw', env, gain: 0.32 });
    pass(b, 'low', 2600);
    noise(b, { dur: 1.6, f: path([0, 160], [1.6, 460]), q: 0.6, env: (t) => (t / 1.6) ** 1.5 * Math.min(1, (1.6 - t) * 12), gain: 0.9, kind: 'low' });
    drive(b, 1.6);
    echo(b, 0.19, 0.4, 0.28);
  }],
  skid: [2.3, -13, (b) => {
    const env = stay(1.55, 0.05, 0.25);
    const shiver = (f, k) => (t) => f * (1 - 0.16 * (t / 1.55)) + 90 * k * Math.sin(t * 27 * k) + 50 * Math.sin(t * 71);
    noise(b, { dur: 1.55, f: shiver(1180, 1), q: 16, env, gain: 2.1 });
    noise(b, { dur: 1.55, f: shiver(2140, 1.3), q: 18, env, gain: 1.3 });
    noise(b, { dur: 1.55, f: 5200, q: 0.8, env, gain: 0.3 });
    noise(b, { dur: 1.7, f: path([0, 240], [1.7, 70]), q: 0.7, env: stay(1.7, 0.05, 0.4), gain: 1.4, kind: 'low' });
    // Four tonnes lean forward and sit down again.
    thump(b, { at: 1.52, f: 84, to: 38, tau: 0.16, gain: 1.3, dirt: 300 });
    voice(b, { at: 1.6, dur: 0.5, f: path([0, 180], [0.2, 260], [0.5, 150]), env: swell(0.5, 0.3), gain: 0.3, form: [[900, 9, 1], [2100, 12, 0.5]], rough: 0.6, wobble: 0.05 });
    drive(b, 1.3);
  }],
  hiss: [1.3, -22, (b) => {
    noise(b, { dur: 0.95, f: path([0, 5200], [0.2, 6800], [0.9, 3600]), q: 0.7, env: (t) => Math.min(1, t / 0.012) * Math.exp(-t / 0.26), gain: 1, kind: 'high' });
    noise(b, { at: 0.02, dur: 0.25, f: 1500, q: 0.8, env: hit(0.05), gain: 0.5 });
    noise(b, { at: 0.98, dur: 0.24, f: 5600, q: 0.8, env: hit(0.06, 0.004), gain: 0.4, kind: 'high' });
  }],
  sign: [1.0, -28, (b) => {
    for (const [at, d, f] of [[0, 0.12, 3200], [0.14, 0.07, 4100], [0.23, 0.16, 3000], [0.42, 0.06, 4300], [0.5, 0.09, 3500], [0.64, 0.28, 2700]]) {
      noise(b, { at, dur: d, f: (t) => f * (1 + 0.3 * Math.sin((t / d) * 5)), q: 2.2, env: (t) => swell(d, 0.4, 0.7)(t) * (0.6 + 0.4 * rnd()), gain: 0.8 });
    }
    ring(b, { at: 0.93, f: 1500, on: BAR, tau: 0.015, gain: 0.3 });
  }],
  portal: [2.6, -17, (b) => {
    for (const [n, at] of [['D4', 0], ['A4', 0.12], ['D5', 0.26], ['E5', 0.42], ['A5', 0.6]]) {
      for (const d of [0.996, 1.005]) tone(b, { at, dur: 2.5 - at, f: hz(n) * d, shape: 'tri', env: swell(2.5 - at, 0.35), gain: 0.16 });
    }
    noise(b, { dur: 2.4, f: path([0, 400], [1.2, 3400], [2.4, 5200]), q: 2.2, env: swell(2.4, 0.5), gain: 0.5 });
    thump(b, { f: 98, to: 41, tau: 0.3, gain: 1, dirt: 260 });
    sparkle(b, { at: 0.2, dur: 1.9, n: 34, gain: 0.16, tau: 0.25, up: 1 });
  }],
  vortex: [2.6, -14, (b) => {
    noise(b, { dur: 2.5, f: (t) => 260 * (9 ** (t / 2.5)) * (1 + 0.32 * Math.sin(t * t * 11)), q: 1.7, env: (t) => (0.15 + 0.85 * (t / 2.4) ** 1.6) * Math.min(1, (2.5 - t) * 9), gain: 1.3 });
    noise(b, { dur: 2.5, f: path([0, 90], [2.5, 420]), q: 0.8, env: (t) => (t / 2.5) * Math.min(1, (2.5 - t) * 9), gain: 1.1, kind: 'low' });
    tone(b, { dur: 2.4, f: path([0, 73], [2.4, 294]), shape: 'saw', env: (t) => (t / 2.4) ** 2 * (0.7 + 0.3 * Math.sin(t * t * 17)) * Math.min(1, (2.4 - t) * 9), gain: 0.2 });
    // Gone.
    thump(b, { at: 2.36, f: 150, to: 34, tau: 0.05, gain: 0.8, dirt: 700 });
  }],
  hum: [5, -31, (b) => {
    for (const [f, g] of [[100, 1], [200, 0.55], [300, 0.22], [600, 0.08]]) tone(b, { dur: 4.9, f, env: (t) => stay(4.9, 0.9, 1.6)(t) * (0.92 + 0.08 * Math.sin(t * 13)), gain: g * 0.5 });
    noise(b, { dur: 4.9, f: 260, q: 0.6, env: stay(4.9, 1.2, 1.8), gain: 0.3, kind: 'low' });
  }],
  ding: [2.4, -21, (b) => {
    ring(b, { f: 520, on: BAR, tau: 0.012, gain: 0.5 });
    ring(b, { at: 0.012, f: hz('D7'), on: [1, 1.004, 2.74, 5.38], amps: [1, 0.7, 0.4, 0.12], tau: [0.85, 0.8, 0.3, 0.09], gain: 0.8, soft: 0.0008 });
  }],
  jar: [1.7, -22, (b) => {
    thump(b, { f: 170, to: 95, tau: 0.045, gain: 0.8, dirt: 700 });
    ring(b, { at: 0.004, f: 1240, on: GLASS, tau: 0.22, gain: 0.8 });
    [['D5', 0.22], ['A5', 0.34], ['E6', 0.46]].forEach(([n, at]) => chime(b, at, hz(n), 0.35, 0.45));
  }],
  stamp: [0.55, -16, (b) => {
    thump(b, { f: 165, to: 52, tau: 0.075, gain: 1.4, dirt: 900 });
    ring(b, { f: 285, on: ROCK, tau: 0.05, gain: 0.5 });
    noise(b, { dur: 0.06, f: 2600, env: hit(0.012, 0.0006), gain: 0.6 });
    ring(b, { at: 0.26, f: 640, on: BAR, tau: 0.02, gain: 0.25 });
    drive(b, 1.5);
  }],
  lever: [0.9, -18, (b) => {
    for (let k = 0; k < 6; k++) metal(b, { at: 0.02 + 0.06 * k, f: 820 + 40 * k, tau: 0.02, gain: 0.35 + 0.05 * k, bite: 0.5 });
    thump(b, { at: 0.42, f: 140, to: 52, tau: 0.1, gain: 1.3, dirt: 800 });
    metal(b, { at: 0.42, f: 330, tau: 0.12, gain: 0.7 });
  }],
  trapdoor: [1.3, -14, (b) => {
    for (const at of [0, 0.075]) {
      thump(b, { at, f: 150, to: 44, tau: 0.14, gain: 1.4, dirt: 800 });
      ring(b, { at, f: 190, on: ROCK, tau: 0.09, gain: 0.6 });
    }
    voice(b, { at: 0.08, dur: 0.7, f: path([0, 210], [0.25, 120], [0.45, 190], [0.7, 90]), env: stay(0.7, 0.03, 0.4), gain: 0.4, form: [[760, 9, 1], [1500, 12, 0.6], [2700, 12, 0.3]], rough: 0.6, wobble: 0.05 });
    drive(b, 1.4);
  }],
  fall: [1.9, -19, (b) => {
    whoosh(b, { dur: 1.7, lo: 2600, hi: 1500, to: 180, peak: 0.12, q: 1.4 });
    tone(b, { dur: 1.7, f: path([0, 1250], [1.7, 170]), env: swell(1.7, 0.08), gain: 0.28, shape: 'tri' });
  }],
  leaf: [0.7, -23, (b) => {
    noise(b, { dur: 0.55, f: path([0, 1600], [0.3, 4200], [0.55, 2400]), q: 0.8, env: (t) => swell(0.55, 0.6)(t) * (0.55 + 0.45 * Math.sin(t * 160 + 3 * Math.sin(t * 37))), gain: 1 });
    noise(b, { at: 0.46, dur: 0.14, f: 900, q: 0.7, env: hit(0.03, 0.004), gain: 0.8 });
  }],
  // Nothing between a pair of ears and the wind.
  rush: [6.5, -19, (b) => {
    const air = (t) => stay(6.4, 0.35, 2.4)(t) * (0.75 + 0.25 * Math.sin(t * 2.3 + Math.sin(t * 5.1)));
    noise(b, { dur: 6.4, f: (t) => 620 + 260 * Math.sin(t * 1.7) + 140 * Math.sin(t * 6.3), q: 0.7, env: air, gain: 1 });
    noise(b, { dur: 6.4, f: (t) => 2300 + 700 * Math.sin(t * 2.9), q: 1, env: air, gain: 0.35 });
    noise(b, { dur: 6.4, f: 150, q: 0.7, env: air, gain: 0.9, kind: 'low' });
  }],
  whoosh: [0.6, -21, (b) => whoosh(b, { dur: 0.56, lo: 380, hi: 1900, to: 420, peak: 0.4 })],

  // Parcels. Cardboard is mostly low knocks and a dry rustle.
  incoming: [2.1, -21, (b) => {
    tone(b, { dur: 1.7, f: (t) => 1500 * 0.36 ** (t / 1.7) * (1 + 0.012 * Math.sin(t * 38)), env: swell(1.7, 0.25), gain: 0.4, shape: 'tri' });
    whoosh(b, { dur: 1.7, lo: 2400, hi: 1700, to: 500, peak: 0.3, gain: 0.5 });
    ['E6', 'A5'].forEach((n, k) => chime(b, 1.35 + 0.2 * k, hz(n), 0.4, 0.5));
  }],
  parcel: [1.7, -20, (b) => {
    // Somebody at the door, in the middle of a meadow.
    [['A5', 0], ['E5', 0.3]].forEach(([n, at]) => {
      ring(b, { at, f: hz(n), on: [1, 2.76, 5.4], amps: [1, 0.35, 0.12], tau: [0.6, 0.2, 0.06], gain: 0.8, soft: 0.001 });
      ring(b, { at, f: hz(n) / 2, on: BAR, tau: 0.03, gain: 0.3 });
    });
  }],
  parcel_open: [2.2, -17, (b) => {
    // The tape, then the flaps, then whatever was waiting in there.
    noise(b, { dur: 0.42, f: path([0, 1500], [0.4, 5200]), q: 0.9, env: (t) => stay(0.42, 0.02, 0.06)(t) * (0.35 + 0.65 * rnd()), gain: 1 });
    for (const [at, f] of [[0.46, 150], [0.55, 128], [0.66, 164], [0.74, 140]]) {
      thump(b, { at, f, to: f * 0.6, tau: 0.04, gain: 0.8, dirt: 1100 });
      noise(b, { at, dur: 0.12, f: 1900, q: 0.8, env: hit(0.03, 0.002), gain: 0.4 });
    }
    for (const [n, at] of [['A4', 0.7], ['E5', 0.84], ['A5', 0.98], ['D6', 1.12]]) tone(b, { at, dur: 2.1 - at, f: hz(n), shape: 'tri', env: swell(2.1 - at, 0.3), gain: 0.2 });
    sparkle(b, { at: 0.75, dur: 1.2, n: 20, gain: 0.16, tau: 0.2, up: 1 });
  }],
  parcel_growl: [1.3, -17, (b) => {
    voice(b, { dur: 1.15, f: path([0, 48], [0.45, 70], [1.15, 44]), env: swell(1.15, 0.35, 0.7), rough: 0.9, breath: 0.3, wobble: 0.06, form: [[260, 3, 1], [610, 4, 0.7], [1300, 6, 0.2]], tilt: 1100 });
    pass(b, 'low', 900);
    for (const at of [0.08, 0.22, 0.31, 0.52, 0.6, 0.85]) thump(b, { at, f: 135, to: 78, tau: 0.03, gain: 0.55, dirt: 700 });
    drive(b, 1.8);
  }],
  parcel_hum: [1.7, -21, (b) => {
    [['A3', 0, 0.55], ['D4', 0.42, 0.5], ['E4', 0.8, 0.8]].forEach(([n, at, d]) => {
      voice(b, { at, dur: d, f: (t) => hz(n) * (1 + 0.008 * Math.sin(t * 34)), env: swell(d, 0.4), gain: 0.8, form: [[310, 5, 1], [900, 8, 0.12]], breath: 0.04, tilt: 700 });
    });
    chime(b, 1.0, hz('E6'), 0.14, 0.4);
  }],
  parcel_rattle: [0.95, -18, (b) => {
    for (let k = 0; k < 9; k++) {
      const at = 0.02 + 0.085 * k + between(-0.015, 0.015);
      thump(b, { at, f: between(150, 230), to: 95, tau: 0.022, gain: between(0.5, 1), dirt: 1400 });
      ring(b, { at: at + 0.01, f: between(700, 1500), on: k % 3 ? ROCK : BAR, tau: 0.02, gain: 0.35 });
    }
  }],
  cursed: [2.6, -16, (b) => {
    thump(b, { f: 92, to: 32, tau: 0.32, gain: 1.3, dirt: 260 });
    for (const n of ['D3', 'Eb3', 'Ab3']) tone(b, { dur: 2.4, f: (t) => hz(n) * (1 - 0.018 * t), shape: 'saw', env: swell(2.4, 0.12), gain: 0.16 });
    pass(b, 'low', 1500);
    for (let k = 0; k < 7; k++) noise(b, { at: 0.12 + 0.22 * k, dur: 0.3, f: between(2200, 5200), q: 3, env: swell(0.3, 0.4), gain: 0.22 });
    [['Ab5', 0.05], ['Eb5', 0.24], ['D5', 0.43]].forEach(([n, at]) => chime(b, at, hz(n), 0.32, 0.6));
  }],
  gifted: [2.3, -18, (b) => {
    ['D5', 'E5', 'A5', 'D6', 'E6', 'A6'].forEach((n, k) => chime(b, 0.075 * k, hz(n), 0.6, 0.65));
    for (const n of ['D4', 'A4', 'E5']) tone(b, { dur: 2.1, f: hz(n), shape: 'tri', env: swell(2.1, 0.2), gain: 0.14 });
    sparkle(b, { at: 0.4, dur: 1.5, n: 26, gain: 0.15, tau: 0.2, up: 1 });
  }],
  eventful: [1.9, -17, (b) => {
    for (const [at, d, notes] of [[0, 0.13, ['D4', 'A4']], [0.17, 0.13, ['D4', 'A4']], [0.34, 1.2, ['E4', 'A4', 'D5']]]) {
      for (const n of notes) for (const k of [0.997, 1.004]) tone(b, { at, dur: d, f: hz(n) * k, shape: 'saw', env: stay(d, 0.014, d > 0.5 ? 0.7 : 0.05), gain: 0.15 });
      thump(b, { at, f: 120, to: 54, tau: 0.09, gain: 0.8, dirt: 600 });
    }
    pass(b, 'low', 3200);
    noise(b, { at: 0.34, dur: 1.4, f: 7200, q: 0.7, env: hit(0.35, 0.003), gain: 0.28, kind: 'high' });
  }],
  uncursed: [2.6, -16, (b) => {
    // It cracks, and lets go.
    for (let k = 0; k < 11; k++) ring(b, { at: 0.05 * rnd() + 0.011 * k, f: between(1500, 5200), on: GLASS, tau: between(0.04, 0.2), gain: 0.32 });
    thump(b, { f: 170, to: 52, tau: 0.08, gain: 1, dirt: 1200 });
    ['A4', 'D5', 'E5', 'A5', 'D6'].forEach((n, k) => chime(b, 0.3 + 0.085 * k, hz(n), 0.55, 0.9));
    for (const n of ['D4', 'A4', 'D5']) tone(b, { at: 0.25, dur: 2.2, f: hz(n), shape: 'tri', env: swell(2.2, 0.25), gain: 0.15 });
  }],
  expired: [1.2, -23, (b) => {
    ['A4', 'E4'].forEach((n, k) => ring(b, { at: 0.2 * k, f: hz(n), on: BAR, tau: 0.16, gain: 0.7 }));
    noise(b, { at: 0.42, dur: 0.55, f: path([0, 1900], [0.55, 700]), q: 0.8, env: (t) => swell(0.55, 0.2)(t) * (0.4 + 0.6 * rnd()), gain: 0.5 });
  }],
  night: [3.4, -17, (b) => {
    for (const n of ['D2', 'A2', 'D3', 'E3']) tone(b, { dur: 3.3, f: hz(n), shape: 'saw', env: swell(3.3, 0.35), gain: 0.16 });
    pass(b, 'low', 620);
    whoosh(b, { dur: 2.2, lo: 300, hi: 900, to: 120, peak: 0.4, gain: 0.7 });
    // Something with large eyes.
    [[1.5, 0.22], [1.86, 0.5]].forEach(([at, d]) => voice(b, { at, dur: d, f: path([0, 330], [d * 0.3, 352], [d, 318]), env: swell(d, 0.3), gain: 0.5, form: [[350, 4, 1], [720, 7, 0.1]], breath: 0.14, tilt: 700 }));
  }],
  shout: [0.55, -18, (b) => {
    const f = between(0.92, 1.1);
    voice(b, { dur: 0.36, f: path([0, 180 * f], [0.05, 262 * f], [0.36, 168 * f]), env: swell(0.36, 0.14, 0.6), rough: 0.35, breath: 0.25, form: [[path([0, 640], [0.1, 840], [0.36, 700]), 4, 1], [1320, 6, 0.75], [2650, 8, 0.3]], tilt: 3400 });
    drive(b, 1.6);
    echo(b, 0.11, 0.25, 0.22);
  }],
  hic: [0.3, -19, (b) => {
    voice(b, { dur: 0.13, f: path([0, 210], [0.09, 470], [0.13, 520]), env: (t) => Math.min(1, t / 0.008) * (t < 0.115 ? 1 : 0), form: [[path([0, 420], [0.12, 760]), 5, 1], [2100, 7, 0.4]], breath: 0.1, tilt: 2600 });
    thump(b, { at: 0.115, f: 240, to: 120, tau: 0.016, gain: 0.5, dirt: 1500 });
  }],
  // The other customers
  talk_sword: [0.95, -27, (b) => {
    // Steel that has learned to speak, but not how to whisper.
    metal(b, { f: between(540, 600), tau: 0.3, gain: 0.5, bite: 0.35 });
    let t = 0.02;
    for (let k = 0; k < 4; k++) {
      const d = between(0.1, 0.15);
      const f = 118 * between(0.94, 1.06) * (1 - 0.05 * k);
      voice(b, { at: t, dur: d, f, env: swell(d, 0.2, 0.5), form: [[any([480, 620, 760]), 6, 1], [any([1250, 1500]), 8, 0.6], [2700, 9, 0.3]], rough: 0.5, breath: 0.03, tilt: 3200, gain: 1.2 });
      ring(b, { at: t, f: f * 4, on: STEEL, tau: 0.12, gain: 0.22 });
      t += d * 1.08;
    }
    drive(b, 1.7);
  }],
  talk_mask: [0.95, -30, (b) => {
    // Read out from behind paper, after the beep.
    lay(b, 0.12, 0.8, (w) => {
      murmur(w, 132, 5, 0.86);
      pass(w, 'low', 1000);
    });
    tone(b, { dur: 0.075, f: 1980, env: stay(0.075, 0.003, 0.02), gain: 0.1, shape: 'pulse' });
  }],
  intro: [2.3, -17, (b) => {
    whoosh(b, { dur: 0.3, lo: 500, hi: 4200, to: 2600, peak: 0.85, gain: 0.5 });
    for (const n of ['D4', 'A4', 'E5']) for (const d of [0.996, 1.004]) tone(b, { at: 0.24, dur: 2, f: hz(n) * d, shape: 'saw', env: hit(0.42, 0.01), gain: 0.12 });
    pass(b, 'low', 4200);
    thump(b, { at: 0.24, f: 130, to: 46, tau: 0.16, gain: 1.1, dirt: 700 });
    metal(b, { at: 0.24, f: 620, tau: 0.25, gain: 0.3 });
    [['A5', 0.3], ['E6', 0.4], ['D6', 0.52]].forEach(([n, at]) => chime(b, at, hz(n), 0.4, 0.8));
  }],
  stab: [1.5, -15, (b) => {
    thump(b, { f: 150, to: 48, tau: 0.09, gain: 1.4, dirt: 1100 });
    noise(b, { dur: 0.16, f: path([0, 3800], [0.16, 900]), q: 0.8, env: hit(0.04, 0.001), gain: 0.9 });
    debris(b, { at: 0.03, dur: 0.5, n: 14, lo: 400, hi: 1900, gain: 0.3 });
    // And it goes on humming about it.
    ring(b, { at: 0.02, f: 466, on: STEEL, tau: 0.5, gain: 0.34 });
    tone(b, { at: 0.02, dur: 1.4, f: (t) => 466 * (1 + 0.01 * Math.sin(t * 62)), env: hit(0.4, 0.01), gain: 0.2 });
  }],
  mask_break: [2, -14, (b) => {
    ring(b, { f: 1240, on: ROCK, tau: 0.03, gain: 0.7 });
    thump(b, { at: 0.04, f: 210, to: 70, tau: 0.06, gain: 1.2, dirt: 1800 });
    for (const at of [0, 0.04, 0.11]) noise(b, { at, dur: 0.07, f: 3400, env: hit(0.012, 0.0005), gain: 0.7 });
    debris(b, { at: 0.05, dur: 1.4, n: 42, lo: 1500, hi: 6800, tau: 0.05, gain: 0.5, on: GLASS, dense: 2 });
    chime(b, 0.6, hz('A5'), 0.14, 1.1);
  }],
  tally: [0.6, -21, (b) => {
    ring(b, { f: 2350, on: [1, 2.4], tau: 0.02, gain: 0.3 });
    chime(b, 0, hz('A5'), 0.5, 0.14);
    chime(b, 0.07, hz('E6'), 0.6, 0.24);
  }],
  rewind: [2.3, -16, (b) => {
    // Everything backwards, and then one tick in the usual direction.
    lay(b, 0, 1.5, (w) => {
      thump(w, { at: 0.03, f: 120, to: 40, tau: 0.25, gain: 1, dirt: 600 });
      ['D6', 'A5', 'E5', 'D5', 'A4'].forEach((n, k) => chime(w, 0.1 + 0.12 * k, hz(n), 0.5, 0.5));
      noise(w, { dur: 1.4, f: path([0, 4200], [1.4, 500]), q: 1, env: hit(0.4, 0.004), gain: 0.5 });
      flip(w);
    });
    for (let k = 0; k < 9; k++) ring(b, { at: 1.42 * (k / 9) ** 1.6, f: 1700 + 60 * k, on: BAR, tau: 0.012, gain: 0.35 });
    ring(b, { at: 1.52, f: 2150, on: BAR, tau: 0.02, gain: 1 });
    ring(b, { at: 1.53, f: hz('A5'), on: [1, 2.004, 3.01], tau: 0.4, gain: 0.5, soft: 0.001 });
  }],
  taken: [3, -14, (b) => {
    // Aldovic, going out.
    lay(b, 0.5, 2.4, (w) => {
      thump(w, { f: 88, to: 26, tau: 0.5, gain: 1.6, dirt: 240 });
      for (const n of ['D2', 'A2', 'Eb3']) tone(w, { dur: 2.3, f: hz(n), shape: 'saw', env: swell(2.3, 0.1), gain: 0.2 });
      pass(w, 'low', 900);
    });
    ['A6', 'E6', 'D6', 'A5', 'E5', 'D5'].forEach((n, k) => chime(b, 0.085 * k, hz(n) * (1 - 0.012 * k), 0.6 - 0.07 * k, 0.45));
    tone(b, { at: 0.3, dur: 1.6, f: path([0, 587], [1.5, 92]), shape: 'tri', env: swell(1.6, 0.15), gain: 0.3 });
  }],
  freed: [3, -14, (b) => {
    whoosh(b, { dur: 0.4, lo: 500, hi: 6000, to: 5200, peak: 0.9, gain: 0.4 });
    for (const n of ['D3', 'A3', 'D4', 'E4', 'A4']) for (const d of [0.996, 1.004]) tone(b, { at: 0.32, dur: 2.5, f: hz(n) * d, shape: 'saw', env: hit(0.7, 0.02), gain: 0.09 });
    pass(b, 'low', 5200);
    thump(b, { at: 0.32, f: 110, to: 40, tau: 0.3, gain: 1.4, dirt: 500 });
    ['D5', 'A5', 'D6', 'E6', 'A6'].forEach((n, k) => chime(b, 0.32 + 0.07 * k, hz(n), 0.7, 1));
    sparkle(b, { at: 0.4, dur: 1.8, n: 30, gain: 0.14, tau: 0.3, up: 1 });
  }],
  light: [1.3, -23, (b) => {
    ring(b, { f: hz('A5'), on: [1, 2.004, 3.01, 5.4], amps: [1, 0.4, 0.2, 0.1], tau: [0.5, 0.3, 0.16, 0.06], gain: 0.9, soft: 0.001 });
    chime(b, 0.06, hz('E6'), 0.4, 0.5);
  }],
  mimic: [1.1, -15, (b) => {
    for (const at of [0, 0.07, 0.13]) thump(b, { at, f: 190, to: 90, tau: 0.035, gain: 0.9, dirt: 1500 });
    voice(b, { at: 0.12, dur: 0.85, f: path([0, 88], [0.2, 142], [0.85, 70]), env: swell(0.85, 0.2, 0.7), rough: 0.95, breath: 0.5, wobble: 0.07, form: [[520, 3, 1], [1250, 4, 0.9], [2700, 6, 0.4]], tilt: 3200 });
    drive(b, 2.6);
  }],
  crunch: [0.36, -18, (b) => {
    thump(b, { f: 175, to: 92, tau: 0.035, gain: 1.1, dirt: 1300 });
    noise(b, { dur: 0.22, f: path([0, 2300], [0.22, 900]), q: 0.8, env: (t) => hit(0.06, 0.001)(t) * (0.35 + 0.65 * rnd()), gain: 0.9 });
  }],
  crumple: [1.0, -17, (b) => {
    for (const [at, g] of [[0, 1], [0.09, 0.8], [0.2, 0.9], [0.34, 0.6], [0.5, 0.45]]) {
      thump(b, { at, f: between(130, 190), to: 80, tau: 0.04, gain: g, dirt: 1000 });
      noise(b, { at, dur: 0.24, f: between(1300, 3200), q: 0.8, env: (t) => hit(0.07, 0.002)(t) * (0.3 + 0.7 * rnd()), gain: g * 0.8 });
    }
    voice(b, { at: 0.05, dur: 0.6, f: path([0, 170], [0.6, 62]), env: swell(0.6, 0.15), rough: 0.8, breath: 0.4, gain: 0.35, form: [[600, 4, 1], [1400, 6, 0.5]], tilt: 2000 });
  }],
  // Two bars on a whistle that is too small for it, and somebody beats time on a pot.
  parade: [2, -21, (b) => {
    const tune = any([['D6', 'D6', 'E6', 'A5', 'D6', 'E6', 'G6', 'E6'], ['A5', 'D6', 'D6', 'E6', 'G6', 'E6', 'D6', 'A5'], ['G6', 'E6', 'D6', 'E6', 'A5', 'A5', 'D6', 'D6']]);
    tune.forEach((n, k) => voice(b, { at: 0.02 + 0.24 * k, dur: 0.17, f: (t) => hz(n) * 0.5 * (1 + 0.012 * Math.sin(t * 60)), env: swell(0.17, 0.25, 0.6), gain: 0.55, form: [[1150, 4, 1], [2300, 7, 0.3]], breath: 0.16, tilt: 2600 }));
    for (let k = 0; k < 8; k++) {
      if (k % 2 === 0) thump(b, { at: 0.24 * k, f: 150, to: 84, tau: 0.05, gain: 0.7, dirt: 500 });
      if (k % 4 !== 0) ring(b, { at: 0.24 * k, f: 1750, on: STEEL, tau: 0.022, gain: 0.3 });
    }
  }],
};
['D4', 'G4', 'A4', 'D5'].forEach((n, k) => {
  S[`rune${k + 1}`] = [2.2, -19, (b) => {
    ring(b, { f: hz(n), on: [1, 2.01, 3.02, 4.18, 5.6], amps: [1, 0.45, 0.3, 0.16, 0.1], tau: [0.75, 0.5, 0.3, 0.16, 0.08], gain: 0.7, soft: 0.003 });
    ring(b, { f: 210, on: ROCK, tau: 0.03, gain: 0.5 });
    noise(b, { dur: 0.05, f: 1500, env: hit(0.007), gain: 0.4 });
  }];
});

// ------------------------------------------------------------ Surroundings, in stereo and without a seam

const place = ([l, r], mono, at, gain, pan) => {
  const from = Math.round(at * RATE);
  const [gl, gr] = [gain * Math.cos(((pan + 1) * Math.PI) / 4), gain * Math.sin(((pan + 1) * Math.PI) / 4)];
  const lag = Math.round(pan * 24);
  for (let i = 0; i < mono.length; i++) {
    l[(from + i + Math.max(0, lag)) % l.length] += mono[i] * gl;
    r[(from + i + Math.max(0, -lag)) % r.length] += mono[i] * gr;
  }
};
/** Slow, irregular breathing between 0 and 1 that ends as it began. */
const mood = (sec, ...parts) => {
  const w = parts.map(([n, a]) => [(TAU * n) / sec, a, rnd() * TAU]);
  const sum = parts.reduce((s, p) => s + p[1], 0);
  return (t) => 0.5 + (0.5 * w.reduce((s, [k, a, p]) => s + a * Math.sin(k * t + p), 0)) / sum;
};
/** Noise all around: made a little too long, then its end is laid over its start. */
const around = (pair, sec, layers) => {
  const x = 0.8;
  for (const b of pair) {
    const long = buffer(sec + x);
    for (const l of layers) noise(long, { dur: sec + x, ...l });
    const n = Math.round(x * RATE);
    for (let i = 0; i < b.length; i++) b[i] += i < n ? long[i] * Math.sqrt(i / n) + long[b.length + i] * Math.sqrt(1 - i / n) : long[i];
  }
};
const LOOPS = {
  wind: [10, -27, (p, s) => {
    const m = mood(s, [2, 1], [3, 0.8], [7, 0.5]);
    around(p, s, [
      { f: (t) => 170 + 420 * m(t), q: 0.7, kind: 'low', env: (t) => 0.35 + 0.65 * m(t), gain: 1 },
      { f: (t) => 480 + 420 * m(t), q: 7, env: (t) => m(t) ** 2, gain: 0.35 },
    ]);
  }],
  leaves: [11, -30, (p, s) => {
    const m = mood(s, [2, 1], [5, 0.9], [11, 0.6]);
    around(p, s, [
      { f: 3600, q: 0.6, env: (t) => 0.1 + m(t) ** 2.5, gain: 0.8 },
      { f: 6800, q: 0.8, env: (t) => m(t) ** 3 * (0.7 + 0.3 * rnd()), gain: 0.5 },
    ]);
  }],
  water: [9, -27, (p, s) => {
    const m = mood(s, [3, 1], [7, 0.6]);
    around(p, s, [
      { f: (t) => 620 + 200 * m(t), q: 0.7, env: () => 1, gain: 0.5 },
      { f: 2300, q: 0.7, env: (t) => 0.5 + 0.5 * m(t), gain: 0.22 },
    ]);
    for (let k = 0; k < 330; k++) {
      const b = buffer(0.12);
      bubbles(b, { dur: 0.02, n: 1, lo: 420, hi: 2100, gain: 1 });
      place(p, b, rnd() * s, 0.35 * rnd(), between(-0.8, 0.8));
    }
  }],
  fire: [9, -28, (p, s) => {
    const m = mood(s, [5, 1], [13, 0.8], [29, 0.5]);
    around(p, s, [{ f: (t) => 160 + 160 * m(t), q: 0.7, kind: 'low', env: (t) => 0.4 + 0.6 * m(t), gain: 1 }]);
    for (let k = 0; k < 120; k++) {
      const b = buffer(0.03);
      noise(b, { dur: 0.03, f: between(900, 5200), q: 1.8, env: hit(between(0.0015, 0.006), 0.0003), gain: 1 });
      place(p, b, rnd() * s, 1.3 * rnd() ** 4, between(-0.6, 0.6));
    }
  }],
  crickets: [8, -33, (p, s) => {
    [[4150, 2.0, -0.6, 1], [4720, 2.5, 0.55, 0.7], [3820, 1.375, 0.1, 0.5], [5250, 3.0, 0.85, 0.35]].forEach(([f, rate, pan, g]) => {
      const n = Math.round(rate * s);
      for (let k = 0; k < n; k++) {
        if (rnd() < 0.12) continue;
        const b = buffer(0.13);
        for (let j = 0; j < 4; j++) tone(b, { at: j * 0.026, dur: 0.022, f: f * (1 + 0.004 * j), env: swell(0.022, 0.4), gain: 0.5 + 0.17 * j });
        place(p, b, k / rate + between(0, 0.03), g * between(0.7, 1), pan);
      }
    });
  }],
  crypt: [12, -27, (p, s) => {
    const m = mood(s, [1, 1], [3, 0.7]);
    around(p, s, [
      { f: (t) => 90 + 60 * m(t), q: 0.8, kind: 'low', env: () => 1, gain: 0.9 },
      { f: (t) => 300 + 120 * m(t), q: 10, env: (t) => m(t) ** 3, gain: 0.5 },
    ]);
    for (const [k, g] of [[440, 0.07], [441, 0.06], [880, 0.075], [882, 0.07], [1320, 0.04], [1323, 0.035]]) p.forEach((b, side) => { for (let i = 0; i < b.length; i++) b[i] += g * Math.sin((TAU * k * i) / b.length + side * 1.3 * k); });
    for (let k = 0; k < 5; k++) {
      const b = buffer(1.4);
      tone(b, { dur: 0.08, f: path([0, between(700, 1100)], [0.05, between(1500, 2100)]), env: hit(0.016, 0.001), gain: 1 });
      echo(b, between(0.19, 0.27), 0.5, 0.6);
      place(p, b, (k + rnd() * 0.8) * (s / 5), between(0.12, 0.4), between(-0.9, 0.9));
    }
  }],
  birds: [22, -29, (p, s) => {
    for (let k = 0; k < 15; k++) {
      const b = buffer(1.7);
      const f = between(2300, 4300);
      const kind = Math.floor(rnd() * 5);
      if (kind === 0) for (let j = 0; j < 5 + rnd() * 6; j++) tone(b, { at: j * 0.105, dur: 0.08, f: path([0, f * 1.25], [0.07, f * 0.9]), env: swell(0.08, 0.3), gain: 1 - 0.05 * j });
      if (kind === 1) [1, 0.79].forEach((r, j) => tone(b, { at: j * 0.24, dur: 0.22, f: f * 0.8 * r, env: swell(0.22, 0.25), gain: 1 }));
      if (kind === 2) tone(b, { dur: 0.9, f: (t) => f * (1 + 0.13 * Math.sin(t * TAU * 21)) * (1.06 - 0.1 * t), env: swell(0.9, 0.3), gain: 1 });
      if (kind === 3) for (let j = 0; j < 3; j++) tone(b, { at: j * 0.3, dur: 0.2, f: path([0, f], [0.08, f * 1.4], [0.2, f * 1.05]), env: swell(0.2, 0.4), gain: 1 });
      if (kind === 4) for (let j = 0; j < 7; j++) tone(b, { at: j * 0.13 + rnd() * 0.02, dur: 0.11, f: path([0, f * between(0.8, 1.3)], [0.1, f * between(0.8, 1.3)]), env: swell(0.11, 0.35), gain: between(0.5, 1) });
      place(p, b, (k + rnd() * 0.9) * (s / 15), rnd() ** 1.6 + 0.1, between(-0.95, 0.95));
    }
  }],
  rain: [9, -25, (p, s) => {
    around(p, s, [
      { f: 1900, q: 0.4, env: () => 1, gain: 0.7 },
      { f: 7000, q: 0.6, env: () => 1, gain: 0.3 },
      { f: 160, q: 0.7, kind: 'low', env: () => 1, gain: 0.5 },
    ]);
    for (let k = 0; k < 160; k++) {
      const b = buffer(0.05);
      noise(b, { dur: 0.04, f: between(1200, 5000), q: 2, env: hit(0.005, 0.0005), gain: 1 });
      place(p, b, rnd() * s, 0.9 * rnd() ** 2, between(-1, 1));
    }
  }],
};

// ------------------------------------------------------------ Instruments

/** A string, after Karplus and Strong. */
function string(f, sec, { soft, life, dark }) {
  const b = buffer(sec);
  const period = RATE / f - 0.5;
  const n = Math.floor(period - 0.2);
  const frac = period - n;
  const ap = (1 - frac) / (1 + frac);
  const line = new Float32Array(n);
  let lp = 0;
  for (let i = 0; i < n; i++) line[i] = lp += (white() - lp) * soft;
  const pick = Math.max(1, Math.round(n * 0.18));
  const plucked = line.map((v, i) => v - line[(i + n - pick) % n]);
  let mean = 0;
  for (const v of plucked) mean += v / n;
  for (let i = 0; i < n; i++) line[i] = plucked[i] - mean;
  const g = 10 ** ((-3 * n) / RATE / life);
  let [x1, ax, ay] = [0, 0, 0];
  for (let i = 0; i < b.length; i++) {
    const k = i % n;
    const x = line[k];
    b[i] = x;
    const y = g * ((1 - dark) * x + dark * x1);
    x1 = x;
    ay = ap * (y - ay) + ax;
    ax = y;
    line[k] = ay;
  }
  return b;
}
/** Loops without a seam: all that sounds fits a whole number of times. */
const CIRCLE = 3;
function choirOf(f, { harmonics, spectrum, voices, spread, vibrato = 0, rate = 5, air = 0, airAt = 2 }) {
  const size = 2048;
  const table = new Float32Array(size + 1);
  for (let h = 1; h <= harmonics && h * f < 15000; h++) {
    const a = spectrum(h * f, h);
    if (a < 1e-4) continue;
    const ph = rnd() * TAU;
    for (let i = 0; i < size; i++) table[i] += a * Math.sin((TAU * h * i) / size + ph);
  }
  table[size] = table[0];
  const n = CIRCLE * RATE;
  return [0, 1].map(() => {
    const b = new Float32Array(n);
    for (let v = 0; v < voices; v++) {
      const cents = voices === 1 ? 0 : spread * ((2 * v) / (voices - 1) - 1) + between(-1, 1);
      const turns = Math.round(f * 2 ** (cents / 1200) * CIRCLE);
      const vib = Math.round((rate + between(-0.5, 0.5)) * CIRCLE);
      const deep = (f * vibrato * CIRCLE) / (TAU * vib);
      const [p0, p1] = [rnd(), rnd() * TAU];
      for (let i = 0; i < n; i++) {
        let p = p0 + (turns * i) / n + deep * Math.sin((TAU * vib * i) / n + p1);
        p = (p - Math.floor(p)) * size;
        const k = p | 0;
        b[i] += table[k] + (table[k + 1] - table[k]) * (p - k);
      }
    }
    if (air) {
      const w = new Float32Array(n).map(white);
      const s = new Filter();
      s.set(f * airAt, 1.5);
      // Twice around: by the second time the filter has forgotten where it began.
      for (let i = 0; i < 2 * n; i++) {
        s.run(w[i % n]);
        if (i >= n) b[i - n] += s.band * s.k * air;
      }
    }
    return b;
  });
}
const near = (f, at, w) => Math.exp(-(((f - at) / w) ** 2));
const drum = (sec, make) => (f) => {
  const b = buffer(sec);
  make(b, f);
  return [b];
};
/** Base notes to be recorded, loudness, whether it goes round, recipe. */
const PLAYERS = {
  harp: [['D3', 'A3', 'E4', 'B4', 'F#5'], -20, false, (f) => [string(f, 3.2, { soft: 0.42, life: 4.2 * (220 / f) ** 0.35, dark: 0.24 })]],
  pizz: [['D3', 'A3', 'E4', 'B4'], -20, false, (f) => [string(f, 0.9, { soft: 0.3, life: 0.75, dark: 0.42 })]],
  piano: [['D2', 'D3', 'A3', 'E4', 'B4', 'F#5'], -20, false, (f) => {
    const b = buffer(4);
    for (let h = 1; h < 14 && h * f < 9000; h++) {
      const r = h * Math.sqrt(1 + 0.00035 * h * h);
      const a = Math.exp(-h * 0.42) * (h % 7 ? 1 : 0.3);
      const life = (2.4 * (220 / f) ** 0.4) / (1 + 0.32 * h);
      ring(b, { f: f * r, gain: a, tau: [life * 0.35], soft: 0.004 });
      ring(b, { f: f * r * 1.0007, gain: a * 0.6, tau: [life], soft: 0.004 });
    }
    noise(b, { dur: 0.08, f: 420, env: hit(0.018, 0.002), gain: 0.12, kind: 'low' });
    return [b];
  }],
  bell: [['A4', 'E5', 'B5', 'F#6'], -21, false, (f) => {
    const b = buffer(3);
    chime(b, 0, f, 1, 0.95 * (880 / f) ** 0.3);
    return [b];
  }],
  flute: [['A4', 'E5', 'B5'], -21, true, (f) => choirOf(f, { harmonics: 7, spectrum: (_, h) => [0, 1, 0.42, 0.16, 0.07, 0.035, 0.015, 0.008][h], voices: 1, spread: 0, vibrato: 0.006, rate: 5, air: 0.16 })],
  strings: [['D2', 'A2', 'E3', 'B3', 'F#4', 'C#5'], -22, true, (f) => choirOf(f, { harmonics: 40, spectrum: (x, h) => (1 / h) * (1 / (1 + (x / 2100) ** 2)) * (1 + 0.8 * near(x, 480, 140) + 0.6 * near(x, 1150, 260)), voices: 6, spread: 9, vibrato: 0.004, rate: 5.4, air: 0.01 })],
  choir: [['D3', 'A3', 'E4', 'B4'], -22, true, (f) => choirOf(f, { harmonics: 40, spectrum: (x, h) => (1 / h ** 0.8) * (0.12 / (1 + (x / 1800) ** 2) + near(x, 680, 190) + 0.6 * near(x, 1080, 200) + 0.14 * near(x, 2700, 380)), voices: 6, spread: 13, vibrato: 0.005, rate: 5, air: 0.05, airAt: 3 })],
  horn: [['D2', 'A2', 'E3', 'B3', 'F#4'], -21, true, (f) => choirOf(f, { harmonics: 24, spectrum: (x, h) => (1 / h ** 0.55) / (1 + (x / 620) ** 3.2), voices: 3, spread: 5, vibrato: 0.002, rate: 4.6 })],
  bass: [['D1', 'A1', 'D2'], -18, false, (f) => {
    const b = buffer(2.4);
    for (const [r, a] of [[1, 1], [2, 0.55], [3, 0.26], [4, 0.12], [5, 0.06]]) ring(b, { f: f * r, gain: a, tau: [0.75 / r ** 0.7], soft: 0.006 });
    noise(b, { dur: 0.05, f: 900, env: hit(0.01, 0.001), gain: 0.1 });
    return [b];
  }],
  taiko: [['D2'], -10.5, false, drum(1.5, (b) => {
    tone(b, { dur: 1.4, f: (t) => 62 + 38 * Math.exp(-t / 0.035), env: hit(0.26, 0.002), gain: 1.2 });
    ring(b, { f: 98, on: [1.59, 2.14, 2.65, 3.16], tau: 0.09, gain: 0.35 });
    noise(b, { dur: 0.12, f: 900, env: hit(0.02, 0.0008), gain: 0.8, kind: 'low' });
    drive(b, 1.5);
  })],
  skin: [['D3'], -20, false, drum(0.5, (b) => {
    tone(b, { dur: 0.45, f: (t) => 128 + 42 * Math.exp(-t / 0.02), env: hit(0.1, 0.0015), gain: 1 });
    noise(b, { dur: 0.06, f: 1100, env: hit(0.012, 0.0008), gain: 0.45 });
  })],
  rim: [['D3'], -23, false, drum(0.16, (b) => {
    ring(b, { f: 720, on: [1, 2.2, 3.7], tau: 0.016, gain: 0.8 });
    noise(b, { dur: 0.03, f: 3000, env: hit(0.004, 0.0004), gain: 0.5 });
  })],
  shaker: [['D3'], -27, false, drum(0.14, (b) => noise(b, { dur: 0.12, f: 7200, q: 1, env: swell(0.12, 0.3), gain: 1 }))],
  tick: [['D3'], -24, false, drum(0.12, (b) => ring(b, { f: 2150, on: BAR, tau: 0.012, gain: 1 }))],
  crash: [['D3'], -18, false, drum(3, (b) => {
    noise(b, { dur: 2.9, f: 6500, q: 0.4, env: hit(0.55, 0.003), gain: 0.8 });
    for (let k = 0; k < 22; k++) ring(b, { f: between(1800, 9500), tau: [between(0.3, 0.9)], gain: 0.05 });
  })],
  rise: [['D3'], -21, false, drum(2.6, (b) => noise(b, { dur: 2.55, f: path([0, 3200], [2.4, 7600]), q: 0.5, env: (t) => (t / 2.4) ** 2.5 * Math.min(1, Math.max(0, (2.55 - t) * 7)), gain: 1 }))],
};

// ------------------------------------------------------------ Out

const hash = (s) => [...s].reduce((h, c) => (Math.imul(h, 31) + c.charCodeAt(0)) | 0, 7);
/** Things heard all the time come in several versions. */
const MANY = { parade: 3, shout: 3, hic: 2, parcel_rattle: 2, crunch: 2, step_grass: 5, step_dirt: 4, step_stone: 4, step_wood: 4, step_water: 3, swing: 4, impact: 3, cut: 3, yap: 3, squish: 3, splat: 2, block: 2, armour: 3, stone: 2, talk_high: 4, talk_mid: 4, talk_low: 4, talk_king: 2, talk_sword: 3, talk_mask: 2, ward_hit: 2 };

/** All there is to make, the most urgent first. */
export function jobs() {
  const list = [];
  const late = [];
  const early = ['pick', 'point', 'next', 'system', 'deny', 'rumble', 'boss_down', 'charge', 'sent', 'buzz', 'signal', 'horn', 'skid', 'nightfall', 'boom'];
  for (const [n, p] of Object.entries(PLAYERS)) p[0].forEach((_, k) => list.push(['note', n, k]));
  for (const n of [...early, ...Object.keys(S).filter((n) => !early.includes(n))]) for (let k = 0; k < (MANY[n] ?? 1); k++) (k ? late : list).push(['sound', n, k]);
  const loops = Object.keys(LOOPS).map((n) => ['loop', n, 0]);
  return [...list, ...loops, ...late];
}

/** Makes one of them: `{ kind, name, k, loop, base, data: [Float32Array, ...] }`. */
export function make([kind, name, k]) {
  state = hash(name) + k * 7919;
  for (let i = 0; i < 8; i++) rnd();
  if (kind === 'note') {
    const [notes, db, loop, go] = PLAYERS[name];
    const base = midi(notes[k]);
    const data = go(hz(base));
    level(data, db, !loop);
    return { kind, name, k, loop, base, data };
  }
  if (kind === 'loop') {
    const [sec, db, go] = LOOPS[name];
    const data = [buffer(sec), buffer(sec)];
    go(data, sec);
    const g = 10 ** ((db - loudness(data)) / 20);
    for (const b of data) for (let i = 0; i < b.length; i++) b[i] = Math.tanh(b[i] * g);
    return { kind, name, k, loop: true, data };
  }
  const [sec, db, go] = S[name];
  const b = buffer(sec);
  go(b);
  level([b], db);
  return { kind, name, k, loop: false, data: [b] };
}
export const names = () => Object.keys(S);
