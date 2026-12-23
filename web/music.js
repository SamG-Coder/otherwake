// Music made up while it plays: one theme in fourteen different clothes.
//
// The theme is a question: it climbs a fifth, looks around and comes back down.
// In minor it belongs to the clock that stopped; in major, to the morning.

const MINOR = [0, 2, 3, 5, 7, 8, 10];
const MAJOR = [0, 2, 4, 5, 7, 9, 11];
const DORIAN = [0, 2, 3, 5, 7, 9, 10];

/** Sixteen bars of three: [step of the scale above the key note, beats, sharper]. */
const THEME = [
  [[-3, 1], [0, 1], [1, 1]],
  [[2, 1.5], [1, 0.5], [-1, 1]],
  [[0, 2], [-1, 0.5], [-2, 0.5]],
  [[-3, 3]],
  [[-2, 1], [0, 1], [3, 1]],
  [[2, 1.5], [1, 0.5], [0, 1]],
  [[1, 2], [0, 0.5], [-1, 0.5, 1]],
  [[1, 3]],
  [[-3, 1], [0, 1], [1, 1]],
  [[2, 1.5], [3, 0.5], [1, 1]],
  [[4, 1.5], [3, 0.5], [2, 1]],
  [[2, 2], [-1, 1]],
  [[0, 1], [-2, 1], [3, 1]],
  [[2, 0.5], [1, 1.5], [-1, 1, 1]],
  [[0, 3]],
  [],
];
const DARK = [0, 6, 5, 2, 3, 0, 4, 4, 0, 6, 5, 2, 3, 4, 0, 0];
const BRIGHT = [0, 4, 3, 0, 3, 0, 1, 4, 0, 4, 5, 2, 3, 4, 0, 0];
/** Both share a bass that walks down the stairs. */
const STAIRS = [0, -1, -2, -3, -4, -5, -6, -3, 0, -1, -2, -5, -4, -3, 0, 0];

const chance = (p) => Math.random() < p;
const one = (list) => list[Math.floor(Math.random() * list.length)];

/** How each player begins and ends a note, and where it sits. */
const SEATS = {
  harp: { pan: -0.25, off: 0.5 },
  pizz: { pan: 0.2, off: 0.12 },
  piano: { pan: 0.08, off: 0.6 },
  bell: { pan: 0.3, off: 1.2 },
  flute: { pan: -0.12, on: 0.05, off: 0.14 },
  strings: { pan: 0, on: 0.45, off: 0.7 },
  choir: { pan: 0, on: 0.6, off: 0.9 },
  horn: { pan: 0.22, on: 0.07, off: 0.2 },
  bass: { pan: 0, off: 0.25 },
};

/** One bar being written down. */
class Bar {
  constructor(deck, n, at) {
    Object.assign(this, { deck, n, at, beat: 60 / deck.m.bpm, beats: deck.m.beats, key: deck.m.key, scale: deck.m.scale });
    this.chord = deck.m.chords[n % deck.m.chords.length];
  }
  /** Step of the scale to a midi number. */
  step(d, up = 0, raise = 0) {
    const o = Math.floor(d / 7);
    return this.key + 12 * o + this.scale[d - 7 * o] + 12 * up + (raise && this.scale === MINOR ? 1 : 0);
  }
  /** The notes of this bar's chord between `lo` and an octave above. */
  notes(lo, extra) {
    const c = this.chord;
    const out = [0, 2, 4, ...(extra ? [extra] : [])].map((k) => {
      // The fifth step in minor borrows its third from major, to lead home.
      let m = this.step(c + k, 0, c === 4 && k === 2);
      while (m < lo) m += 12;
      while (m >= lo + 12) m -= 12;
      return m;
    });
    return out.sort((a, b) => a - b);
  }
  note(who, m, beat, len, gain = 1, o) {
    this.deck.note(who, m, this.at + beat * this.beat, len * this.beat, gain, o);
  }
  hit(who, beat, gain = 1, m = 50) {
    this.deck.note(who, m, this.at + beat * this.beat, 0, gain);
  }
  /** A chord held through the bar. */
  hold(who, lo, gain, extra, len = this.beats) {
    const all = this.notes(lo, extra);
    all.forEach((m, k) => this.note(who, m, 0, len, gain, { pan: (k / (all.length - 1) - 0.5) * 0.7 }));
  }
  root(who, lo, beat, len, gain, d = this.chord) {
    let m = this.step(d);
    while (m >= lo + 12) m -= 12;
    while (m < lo) m += 12;
    this.note(who, m, beat, len, gain);
  }
  /** The chord in broken pieces; `shape` picks notes, climbing by octaves. */
  roll(who, lo, shape, gain, each = 0.5, extra) {
    const all = this.notes(lo, extra);
    shape.forEach((k, i) => {
      if (k === null) return;
      this.note(who, all[k % all.length] + 12 * Math.floor(k / all.length), i * each, each * 2, gain * (i ? 0.7 + 0.2 * Math.random() : 1));
    });
  }
  /** Bar `b` of the theme. In four, its last note lasts longer. */
  sing(who, b, up, gain, o) {
    let t = 0;
    const bar = THEME[b % 16];
    bar.forEach(([d, len, raise], i) => {
      const long = i === bar.length - 1 ? this.beats - t : len;
      this.note(who, this.step(d, up, raise), t, long * 0.97, gain * (i ? 0.9 : 1), o);
      t += len;
    });
  }
}

const D4 = 62;
const F4 = 65;
const MOODS = {
  // A Tuesday, late: a piano somebody plays a few houses on, and not for anybody.
  rain: {
    bpm: 50, beats: 3, key: D4 - 2, scale: MAJOR, chords: [0, 4, 5, 3, 0, 2, 3, 4], gain: 1.25, fade: 3,
    play(b, n) {
      const i = n % 16;
      const all = b.notes(50, 6);
      all.forEach((m, k) => b.note('piano', m, 0.035 * k, 3, k ? 0.26 : 0.36));
      if (n % 2) b.note('piano', all[(n >> 1) % all.length] + 12, 2, 1.5, 0.2);
      b.root('bass', 33, 0, 2.6, 0.24);
      if (n > 1 && i % 8 < 6) b.sing('piano', i, 1, 0.34);
      if (n > 7 && i % 4 === 2) b.note('bell', b.step(one([7, 9, 11])), 1.5, 2, 0.12);
      if (n > 7) b.hold('strings', 57, 0.09, 8);
    },
  },
  // What a waiting room thinks people like.
  desk: {
    bpm: 104, beats: 4, key: F4, scale: MAJOR, chords: [0, 5, 1, 4, 2, 5, 1, 4], gain: 1.15, fade: 1,
    play(b, n) {
      const i = n % 16;
      const all = b.notes(57, 6);
      [0, 1, 2.5].forEach((t, k) => b.root('pizz', 41, t, 0.6, k ? 0.6 : 0.95, b.chord + (k === 1 ? 4 : 0)));
      [1.5, 3.5].forEach((t) => all.forEach((m, k) => b.note('piano', m, t + 0.012 * k, 0.35, 0.2)));
      for (let t = 0; t < 4; t += 0.5) b.hit('shaker', t, t % 1 ? 0.34 : 0.18);
      [1, 2.5].forEach((t) => b.hit('rim', t, 0.2));
      if (i < 8 || i > 11) b.sing('flute', i, 0, 0.3);
      else b.roll('bell', 77, i % 2 ? [null, 3, null, 2, null, 1, null, null] : [0, null, 1, null, 2, null, null, null], 0.16);
    },
  },
  title: {
    bpm: 88, beats: 3, key: D4, scale: MINOR, chords: DARK, gain: 1.2, fade: 2.5,
    play(b, n) {
      const turn = Math.floor(n / 16) % 3;
      const i = n % 16;
      b.roll('harp', 50, i === 15 ? [0, 1, 2, 3, 4, 5] : [0, 2, 3, 4, 3, 2], 0.62);
      b.root('bass', 33, 0, 3, turn ? 0.55 : 0.35, STAIRS[i]);
      b.hold('strings', 52, turn ? 0.38 : 0.26);
      if (turn === 0) b.sing('piano', i, 0, 0.75);
      if (turn === 1) {
        b.sing('flute', i, 0, 0.5);
        if (i % 4 === 3) b.roll('bell', 74, [null, 0, 1, 2, null, null], 0.2);
      }
      if (turn === 2) {
        b.sing('strings', i, 0, 0.5, { on: 0.09, off: 0.25 });
        b.sing('horn', i, -1, 0.34);
        b.hold('choir', 57, 0.24);
        if (i % 8 === 0) b.hit('taiko', 0, 0.4);
        if (i === 15) b.hit('rise', 0, 0.3);
      }
    },
  },
  wake: {
    bpm: 60, beats: 3, key: D4, scale: MAJOR, chords: BRIGHT, gain: 1.5, fade: 3,
    play(b, n) {
      const i = n % 16;
      b.hold('strings', 57, 0.2, 8);
      if (n % 32 < 16) {
        if (i < 4 || (i > 7 && i < 12)) b.sing('bell', i, 0, 0.55);
      } else b.roll('harp', 62, [0, null, 2, null, 4, null], 0.3);
      if (i % 4 === 0) b.root('piano', 38, 0, 3, 0.35, STAIRS[i]);
    },
  },
  village: {
    bpm: 112, beats: 3, key: F4, scale: MAJOR, chords: BRIGHT, gain: 1.35, fade: 2,
    play(b, n) {
      const i = n % 16;
      const turn = Math.floor(n / 16) % 4;
      b.root('pizz', 41, 0, 1, 1, STAIRS[i]);
      for (const t of [1, 2]) b.notes(57).forEach((m, k) => b.note('pizz', m, t + 0.02 * k, 0.5, 0.46));
      b.hit('skin', 0, 0.3);
      if (n % 2) b.hit('rim', 2, 0.18);
      b.hit('shaker', 1, 0.35);
      b.hit('shaker', 2, 0.28);
      if (turn === 0) b.sing('flute', i, 0, 0.36);
      if (turn === 1) {
        // Everybody hums it differently.
        b.roll('harp', 60, i % 2 ? [4, 3, 2, 3, 1, 0] : [0, 1, 2, 3, 4, 3], 0.62);
        if (i % 4 === 3) b.roll('bell', 77, [null, null, 0, 1, 2, null], 0.22);
      }
      if (turn === 2) {
        b.sing('harp', i, 0, 0.95);
        b.sing('flute', i, -1, 0.2);
        b.hold('strings', 57, 0.16);
      }
      if (turn === 3) {
        b.hold('strings', 57, 0.2);
        if (i % 2 === 0) b.roll('pizz', 65, [0, null, 2, 1, null, 3], 0.5);
      }
    },
  },
  wild: {
    bpm: 66, beats: 4, key: D4, scale: MAJOR, chords: [0, 0, 3, 3, 5, 5, 3, 4, 0, 0, 2, 2, 3, 3, 4, 4], gain: 1.4, fade: 4,
    play(b, n) {
      const i = n % 16;
      const rest = Math.floor(n / 8) % 3 === 2;
      if (i % 2 === 0) b.hold('strings', 54, 0.19, i % 4 ? 8 : 6, 8);
      if (i % 4 === 0) b.root('piano', 38, 0, 4, 0.4);
      if (rest) return;
      for (let t = 0; t < 4; t += 0.5) if (chance(0.24)) b.note('harp', b.step(one([0, 1, 2, 4, 5, 7, 8, 9])), t, 1, 0.34 + 0.28 * Math.random());
      const part = Math.floor(n / 24) % 3;
      if (n % 24 > 3 && n % 24 < 8) b.sing('flute', (n % 24) - 4 + [0, 4, 8][part], 0, 0.28);
      if (n % 24 > 11 && n % 24 < 14) b.sing('piano', (n % 24) - 12 + [4, 8, 0][part], 0, 0.42);
      if (i === 7 && chance(0.6)) b.roll('bell', 74, [0, 1, 2, 3], 0.16);
    },
  },
  wood: {
    bpm: 58, beats: 4, key: D4, scale: DORIAN, chords: [0, 0, 6, 6, 3, 3, 0, 0], gain: 1.3, fade: 4,
    play(b, n) {
      if (n % 2 === 0) {
        b.hold('choir', 50, 0.15, 0, 8);
        b.root('strings', 38, 0, 8, 0.3);
      }
      const shape = [[0, null, null, 2, null, 1, null, null], [0, null, 3, null, null, 2, null, 1], [null, null, 2, null, 0, null, null, null]][n % 3];
      b.roll('pizz', 50, shape, 0.6);
      if (n % 12 > 5 && n % 12 < 8) b.sing('flute', (n % 12) - 6 + (Math.floor(n / 12) % 2) * 4, -1, 0.26);
      if (chance(0.3)) b.note('bell', b.step(one([7, 8, 11, 13])), one([1, 2.5, 3]), 2, 0.17);
      if (chance(0.2)) b.hit('rim', one([1.5, 2, 3.5]), 0.12);
    },
  },
  night: {
    bpm: 54, beats: 3, key: D4 - 5, scale: MINOR, chords: DARK, gain: 1.4, fade: 4,
    play(b, n) {
      const i = n % 16;
      const turn = Math.floor(n / 16) % 2;
      b.hold('strings', 52, 0.13, 8);
      b.roll('harp', 45, [0, null, 2, null, 4, null], 0.42);
      if (!turn) b.sing('bell', i, 1, 0.4);
      else if (i % 4 === 1) b.roll('bell', 69, [null, 0, null, 2, null, 1], 0.2);
      if (turn && i % 8 < 2) b.sing('flute', i % 16, 0, 0.17);
    },
  },
  battle: {
    bpm: 138, beats: 4, key: D4, scale: MINOR, chords: [0, 0, 5, 6, 0, 0, 3, 4, ...DARK], gain: 1.02, fade: 0.35,
    play(b, n) {
      const i = n % 24;
      const r = b.notes(50);
      const run = [0, 0, 2, 0, 1, 0, 2, 1];
      run.forEach((k, j) => b.note('strings', r[k], j * 0.5, 0.36, j % 4 ? 0.62 : 0.88, { on: 0.012, off: 0.07, pan: -0.2 }));
      [0, 1.5, 3].forEach((t) => b.root('bass', 26, t, 1, t ? 0.3 : 0.4));
      b.hit('taiko', 0, 0.42);
      if (n % 2) [1.5, 2.5].forEach((t) => b.hit('taiko', t, 0.24));
      else b.hit('taiko', 2.5, 0.27);
      [1, 3].forEach((t) => b.hit('skin', t, 0.8));
      for (let t = 0; t < 4; t += 0.5) b.hit('shaker', t, t % 1 ? 0.3 : 0.45);
      if (i % 8 === 7) [3, 3.25, 3.5, 3.75].forEach((t, k) => b.hit('taiko', t, 0.2 + 0.07 * k));
      if (i % 8 === 0) b.hit('crash', 0, 0.42);
      if (i < 8) b.notes(62).forEach((m) => b.note('choir', m, 0, 1.4, 0.42, { on: 0.03, off: 0.3 }));
      else {
        b.sing('horn', i - 8, 0, 0.98);
        if (i > 15) b.sing('strings', i - 8, 1, 0.5, { on: 0.05, off: 0.12, pan: 0.2 });
        b.hold('strings', 57, 0.17);
      }
    },
  },
  boss: {
    bpm: 148, beats: 4, key: D4, scale: MINOR, chords: [0, 0, 5, 5, 3, 3, 4, 4, ...DARK], gain: 0.97, fade: 0.35,
    play(b, n) {
      const i = n % 24;
      const low = b.notes(38);
      for (let j = 0; j < 16; j++) if (j % 4 !== 1) b.note('strings', low[[0, 0, 0, 1, 0, 0, 2, 0, 0, 0, 0, 1, 2, 0, 1, 0][j]] + (j % 8 === 6 ? 12 : 0), j / 4, 0.2, j % 4 ? 0.52 : 0.9, { on: 0.008, off: 0.05, pan: 0.2 });
      [0, 0.75, 1.5, 2.5, 3].forEach((t) => b.root('bass', 26, t, 0.7, t ? 0.3 : 0.42));
      [0, 0.75, 1.5, 2, 2.75, 3.5].forEach((t, k) => b.hit('taiko', t, k % 3 ? 0.2 : 0.4));
      [1, 3].forEach((t) => b.hit('skin', t, 0.9));
      if (n % 4 === 3) for (let t = 2; t < 4; t += 0.25) b.hit('taiko', t, 0.06 + 0.08 * t);
      if (i % 4 === 0) b.hit('crash', 0, 0.45);
      if (i < 8) {
        b.hold('choir', 57, 0.5);
        // A half step where none belongs.
        if (n % 2) b.note('horn', b.key - 11, 2, 1.8, 0.95);
        else b.note('horn', b.key - 12, 0, 3.6, 0.95);
      } else {
        b.sing('choir', i - 8, 0, 1, { on: 0.05, off: 0.2 });
        b.sing('horn', i - 8, -1, 0.95);
        b.hold('strings', 62, 0.3);
      }
    },
  },
  king: {
    bpm: 126, beats: 3, key: D4, scale: MINOR, chords: DARK, gain: 1.12, fade: 0.6,
    play(b, n) {
      const i = n % 16;
      const turn = Math.floor(n / 16) % 3;
      // The clock insists.
      for (let t = 0; t < 3; t++) b.hit('tick', t, t ? 0.7 : 1.2, t ? 50 : 45);
      if (i % 8 === 0) b.note('bell', b.key - 5, 0, 3, 0.7);
      b.root('bass', 26, 0, 2, 0.46, STAIRS[i]);
      b.hit('taiko', 0, 0.44);
      if (turn) [1, 2].forEach((t) => b.hit('skin', t, 0.5));
      if (i % 4 === 3) [2, 2.33, 2.67].forEach((t, k) => b.hit('taiko', t, 0.2 + 0.08 * k));
      const r = b.notes(50);
      [0, 2, 1, 2, 0, 2].forEach((k, j) => b.note('strings', r[k], j * 0.5, 0.34, j % 2 ? 0.52 : 0.8, { on: 0.01, off: 0.06, pan: -0.25 }));
      if (i === 0) b.hit('crash', 0, 0.5);
      if (turn === 0) b.sing('strings', i, 0, 0.9, { on: 0.06, off: 0.18, pan: 0.15 });
      if (turn === 1) {
        b.sing('choir', i, 0, 0.85, { on: 0.06, off: 0.2 });
        b.hold('strings', 57, 0.2);
      }
      if (turn === 2) {
        b.sing('horn', i, 0, 0.95);
        b.sing('choir', i, 1, 0.5, { on: 0.06, off: 0.2 });
        b.sing('strings', i, 1, 0.36, { on: 0.05, off: 0.15 });
        b.hold('choir', 57, 0.24);
      }
    },
  },
  crypt: {
    bpm: 46, beats: 4, key: D4, scale: MINOR, chords: [0, 0, 5, 0], gain: 1.3, fade: 3,
    play(b, n) {
      if (n % 2 === 0) [38, 45].forEach((m) => b.note('strings', m, 0, 8, 0.24, { on: 2, off: 2 }));
      if (n % 4 === 2) b.hold('choir', 50, 0.13, 6, 5);
      b.hit('tick', 0, 0.42);
      if (n % 2) b.hit('tick', 2, 0.24, 45);
      if (chance(0.55)) b.note('piano', b.step(one([-7, -5, -3, 0, 2])) - 12, one([0.5, 1, 2.5]), 3, 0.4);
      if (chance(0.35)) b.note('piano', b.step(one([4, 5, 2, 7])), one([1.5, 3]), 2, 0.22);
      if (n % 12 === 9) b.sing('bell', 0, 0, 0.2);
    },
  },
  ask: {
    bpm: 56, beats: 3, key: D4, scale: MAJOR, chords: [0, 4, 3, 0, 3, 0, 1, 4], gain: 1.3, fade: 1.6,
    play(b, n) {
      const i = n % 8;
      b.hold('strings', 57, 0.16 + 0.05 * Math.min(3, Math.floor(n / 4)), 8);
      b.sing('piano', i, 0, 0.6);
      if (n > 3) b.sing('bell', i, 1, 0.26);
      if (n > 7) {
        b.hold('choir', 57, 0.24);
        b.root('bass', 33, 0, 3, 0.45, STAIRS[i]);
      }
    },
  },
  dawn: {
    bpm: 92, beats: 3, key: D4, scale: MAJOR, chords: BRIGHT, gain: 1.05, fade: 1.5,
    play(b, n) {
      const i = n % 16;
      const turn = Math.floor(n / 16) % 3;
      b.roll('harp', 50, i % 2 ? [5, 4, 3, 2, 1, 0] : [0, 2, 3, 4, 5, 6], 0.6);
      b.root('bass', 33, 0, 3, 0.65, STAIRS[i]);
      b.hold('strings', 54, 0.3);
      if (turn === 0) {
        b.sing('flute', i, 0, 0.46);
        b.sing('bell', i, 1, 0.34);
      }
      if (turn === 1) {
        b.sing('strings', i, 1, 0.42, { on: 0.1, off: 0.3 });
        b.sing('strings', i, 0, 0.42, { on: 0.1, off: 0.3 });
        b.sing('horn', i, -1, 0.5);
        b.hold('choir', 57, 0.36);
        b.hit('taiko', 0, i % 4 ? 0.16 : 0.32);
        if (i % 8 === 0) b.hit('crash', 0, 0.35);
        if (i === 15) b.hit('rise', 0.2, 0.25);
      }
      if (turn === 2) {
        b.sing('piano', i, 0, 0.6);
        if (i % 4 === 3) b.roll('bell', 74, [null, 0, 1, 2, 3, 4], 0.22);
      }
    },
  },
};

export class Music {
  /** `bank` maps a player's name to its recorded notes: [{ base, buffer, loop }]. */
  constructor(ctx, out, bank) {
    Object.assign(this, { ctx, out, bank, now: null, old: [] });
  }

  mood(name) {
    if (this.now?.name === name) return;
    const m = MOODS[name];
    if (!m || !this.bank.get('rise')) return;
    const t = this.ctx.currentTime;
    const g = this.ctx.createGain();
    g.connect(this.out);
    if (this.now) {
      // The old piece makes room.
      const last = this.now;
      const away = Math.max(0.5, m.fade * 0.8);
      last.g.gain.cancelScheduledValues(t);
      last.g.gain.setTargetAtTime(0, t, away / 3);
      last.end = t + away * 1.7;
      this.old.push(last);
      g.gain.setValueAtTime(0, t);
      g.gain.setTargetAtTime(m.gain, t + m.fade * 0.15, m.fade / 4);
    } else g.gain.setValueAtTime(m.gain, t);
    this.now = { name, m, g, bar: 0, next: t + 0.08 + m.fade * 0.25, live: new Set() };
  }

  tick() {
    const t = this.ctx.currentTime;
    this.old = this.old.filter((d) => {
      if (t < d.end) return true;
      for (const s of d.live) s.stop();
      d.g.disconnect();
      return false;
    });
    const d = this.now;
    if (!d) return;
    // After a pause there is nothing to catch up with.
    if (d.next < t - 0.3) d.next = t + 0.05;
    while (d.next < t + 0.35) {
      this.deck = d;
      const b = new Bar({ m: d.m, note: (...a) => this.note(d, ...a) }, d.bar, d.next);
      d.m.play(b, d.bar);
      d.next += (60 / d.m.bpm) * d.m.beats;
      d.bar++;
    }
  }

  note(d, who, m, at, len, gain, o = {}) {
    const notes = this.bank.get(who);
    if (!notes) return;
    const { ctx } = this;
    const seat = SEATS[who] ?? {};
    const near = notes.reduce((a, b) => (Math.abs(b.base - m) < Math.abs(a.base - m) ? b : a));
    const src = ctx.createBufferSource();
    src.buffer = near.buffer;
    src.playbackRate.value = 2 ** ((m - near.base) / 12);
    // Nobody plays like a machine.
    at = Math.max(ctx.currentTime, at + (Math.random() - 0.5) * 0.012);
    gain *= 0.93 + 0.14 * Math.random();
    const g = ctx.createGain();
    const pan = ctx.createStereoPanner();
    pan.pan.value = o.pan ?? seat.pan ?? 0;
    src.connect(g).connect(pan).connect(d.g);
    const on = o.on ?? seat.on ?? 0;
    const off = o.off ?? seat.off ?? 0;
    let end = at + near.buffer.duration / src.playbackRate.value;
    if (near.loop) {
      src.loop = true;
      g.gain.setValueAtTime(0, at);
      g.gain.linearRampToValueAtTime(gain, at + Math.min(on, len * 0.8));
      g.gain.setTargetAtTime(0, at + len, off / 3);
      end = at + len + off * 2;
      src.start(at, Math.random() * near.buffer.duration);
    } else {
      g.gain.setValueAtTime(gain, at);
      if (len && at + len + off * 2 < end) {
        g.gain.setTargetAtTime(0, at + len, off / 2);
        end = at + len + off * 3;
      }
      src.start(at);
    }
    src.stop(end);
    d.live.add(src);
    src.onended = () => {
      d.live.delete(src);
      pan.disconnect();
    };
  }
}
export const moods = Object.keys(MOODS);
