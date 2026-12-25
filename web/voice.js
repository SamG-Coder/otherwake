// Everybody's voices but Aldovic's: that one is read, with a soft chime. A line is found by its words, so the core never has to know that it is recorded.

/** How much of the room is heard with somebody. */
const ROOM = { king: 0.5, sword: 0.32, collector: 0.35, idris: 0.08 };
/** Packs of about half a megabyte that are kept. */
const KEPT = 14;
/** Whoever comes later than this with a line keeps it. */
const LATE = 5;

const letters = new TextEncoder();
function number(s) {
  let h = 0x811c9dc5;
  for (const c of letters.encode(s)) h = Math.imul(h ^ c, 0x01000193) >>> 0;
  return h.toString(36);
}

export class Voice {
  /** `load` brings a pack by its number, `decode` unpacks one line. */
  constructor(sound) {
    this.sound = sound;
    this.lines = {};
    this.packs = new Map();
    /** Who is speaking: one at a time in every lane. */
    this.lanes = new Map();
    this.name = '';
  }
  learn(index) {
    this.lines = index.voice;
    this.count = index.packs;
    for (const p of index.early) this.pack(p).catch(() => {});
  }
  pack(n) {
    let p = this.packs.get(n);
    if (!p) {
      p = this.sound.read(`v${n}.bin`);
      p.catch(() => this.packs.delete(n));
    }
    this.packs.delete(n);
    this.packs.set(n, p);
    if (this.packs.size > KEPT) this.packs.delete(this.packs.keys().next().value);
    return p;
  }

  /** Where a line lies, if somebody has recorded it. Names and numbers in it are left out. */
  find(text, who) {
    const ways = [text];
    if (this.name && text.includes(this.name)) ways.push(text.replaceAll(this.name, '{name}'));
    for (const w of [...ways]) ways.push(w.replace(/^Rank \S+\./, 'Rank #.').replace(/\d+/g, '#'));
    for (const w of ways) {
      const l = (who && this.lines[number(`${who}|${w}`)]) || this.lines[number(w)];
      if (l) return l;
    }
    return null;
  }

  /** Says it, and returns whether there is a recording. Whoever was speaking in this lane stops. */
  say(text, { who = null, lane = 'talk', pan = 0, gain = 1 } = {}) {
    const line = who === 'aldovic' ? null : this.find(text, who);
    this.hush(lane);
    if (!line || !this.sound.ctx) return !!line;
    const { ctx } = this.sound;
    const now = ctx.currentTime;
    const me = { end: now + LATE, dead: false };
    this.lanes.set(lane, me);
    this.speak(me, line, { who, pan, gain, now }).catch((e) => {
      me.end = 0;
      console.warn('A line is missing:', e.message);
    });
    // Most likely the story goes on in the next one.
    const next = line[0] + 1;
    if (lane === 'talk' && next < this.count) this.pack(next).catch(() => {});
    return true;
  }
  async speak(me, [n, at, size], { who, pan, gain, now }) {
    const { sound } = this;
    const { ctx } = sound;
    const buffer = await sound.decode((await this.pack(n)).slice(at, at + size));
    if (me.dead) return;
    if (ctx.currentTime - now > LATE) {
      me.end = 0;
      return;
    }
    const g = (me.g = ctx.createGain());
    g.gain.value = gain;
    const p = ctx.createStereoPanner();
    p.pan.value = Math.max(-0.8, Math.min(0.8, pan));
    g.connect(p).connect(sound.speech);
    if (ROOM[who]) {
      me.wet = ctx.createGain();
      me.wet.gain.value = ROOM[who];
      p.connect(me.wet).connect(sound.wetSpeech);
    }
    const src = (me.src = ctx.createBufferSource());
    src.buffer = buffer;
    src.connect(g);
    src.start();
    src.onended = () => p.disconnect();
    me.end = ctx.currentTime + buffer.duration;
    me.begun = true;
  }
  hush(lane) {
    const l = this.lanes.get(lane);
    if (!l) return;
    this.lanes.delete(lane);
    l.dead = true;
    if (!l.g) return;
    const t = this.sound.ctx.currentTime;
    l.g.gain.setTargetAtTime(0, t, 0.03);
    l.src?.stop(t + 0.2);
  }
  /** Whether anybody is being heard. */
  get busy() {
    const t = this.sound.ctx?.currentTime ?? 0;
    for (const l of this.lanes.values()) if (l.begun && l.end > t) return true;
    return false;
  }
}
