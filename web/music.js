// The score: one recording for every mood. They run on without a seam and make way for each other.

/** Seconds in which the old piece leaves and the new one arrives. */
const FADE = { battle: 0.7, boss: 0.7, king: 1.2, ask: 1.5, desk: 1.2, dawn: 2 };
/** Some pieces should carry a scene, others only lie under it. */
const GAIN = { battle: 1.05, boss: 1.15, king: 1.15, dawn: 1.15, title: 1.1, crypt: 0.9, night: 0.85, ask: 0.85 };
/** How many unpacked pieces are kept. Each takes about 40 MB. */
const KEPT = 2;

const half = (up) => Float32Array.from({ length: 33 }, (_, i) => Math.sin(((up ? i : 32 - i) / 32) * (Math.PI / 2)));
const [UP, DOWN] = [half(true), half(false)];

/** Plays a recording for ever: its end runs into its beginning for `lap` seconds. */
export class Ring {
  constructor(ctx, out, buffer, lap, from = 0) {
    Object.assign(this, { ctx, out, buffer, live: new Set() });
    this.lap = Math.min(lap, buffer.duration / 3);
    this.next = ctx.currentTime + 0.03;
    this.turn(from, 0.05);
  }
  turn(from, rise) {
    const { ctx, buffer, lap } = this;
    const at = Math.max(ctx.currentTime, this.next);
    const long = buffer.duration - from;
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    const g = ctx.createGain();
    g.gain.setValueCurveAtTime(UP, at, rise);
    g.gain.setValueCurveAtTime(DOWN, at + long - lap, lap);
    src.connect(g).connect(this.out);
    src.start(at, from);
    src.stop(at + long + 0.05);
    this.live.add(src);
    src.onended = () => {
      this.live.delete(src);
      g.disconnect();
    };
    this.began = at - from;
    this.next = at + long - lap;
  }
  /** How far into the recording it is. */
  get place() {
    return Math.max(0, this.ctx.currentTime - this.began);
  }
  tick() {
    if (this.ctx.currentTime > this.next - 1.5) this.turn(0, this.lap);
  }
  stop() {
    for (const s of this.live) s.stop();
  }
}

export class Music {
  /** `load` brings a piece by its name, ready to be played. */
  constructor(ctx, out, load) {
    Object.assign(this, { ctx, out, load, now: null, want: null, old: [] });
    this.ready = new Map();
    /** Where each piece was left. After a fight the village goes on where it stopped. */
    this.left = new Map();
  }

  mood(name) {
    if (this.want === name) return;
    this.want = name;
    // The piece before plays on until this one is there.
    this.piece(name).then(
      (b) => b && this.want === name && this.now?.name !== name && this.begin(name, b),
      (e) => console.warn('No music:', e.message),
    );
  }
  piece(name) {
    let p = this.ready.get(name);
    if (!p) {
      p = this.load(name);
      p.catch(() => this.ready.delete(name));
    }
    // The latest stand last, and the first go.
    this.ready.delete(name);
    this.ready.set(name, p);
    for (const n of this.ready.keys()) {
      if (this.ready.size <= KEPT) break;
      if (n !== this.now?.name && n !== name) this.ready.delete(n);
    }
    return p;
  }
  begin(name, buffer) {
    const t = this.ctx.currentTime;
    const fade = FADE[name] ?? 2.6;
    const first = !this.now;
    this.leave(fade);
    const g = this.ctx.createGain();
    g.connect(this.out);
    g.gain.setValueAtTime(0, t);
    g.gain.setTargetAtTime(GAIN[name] ?? 1, t, first ? 0.12 : fade / 3);
    const left = this.left.get(name);
    // Fights begin at their beginning.
    const from = left && !FADE[name] && t - left.t < 240 && left.at < buffer.duration - 12 ? left.at : 0;
    this.now = { name, g, ring: new Ring(this.ctx, g, buffer, 3.5, from) };
  }
  /** What plays now makes room. */
  leave(fade) {
    const d = this.now;
    if (!d) return;
    const t = this.ctx.currentTime;
    this.left.set(d.name, { at: d.ring.place, t });
    d.g.gain.cancelScheduledValues(t);
    d.g.gain.setTargetAtTime(0, t, fade / 3);
    d.end = t + fade * 1.8;
    this.old.push(d);
    this.now = null;
  }
  silence() {
    this.want = null;
    this.leave(1.5);
  }
  tick() {
    const t = this.ctx.currentTime;
    this.old = this.old.filter((d) => {
      if (t < d.end) return true;
      d.ring.stop();
      d.g.disconnect();
      return false;
    });
    this.now?.ring.tick();
  }
}
