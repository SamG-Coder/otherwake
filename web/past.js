// The evening before the story, as far as the page has a part in it: messages on a phone, words on
// black, a page of a manga put together from the engine's own pictures, windows of the System for
// people who hold the line, and a form that wants a name. What happens when is in the core, `past.rs`.
import { esc, icon, spark } from './icons.js';
import { WASD } from './hints.js';
import { kbd } from './keys.js';
import { logo } from './logo.js';
import { clamp, make } from './parts.js';

const PAPER = '#efe8da';
const INK = '#0c0b10';
const calm = matchMedia('(prefers-reduced-motion: reduce)');

/** What one hears while waiting for a desk: when, a title, a text, and where it opens, in hundredths. */
const HOLD = [
  [0.25, 'Please hold', 'Thank you for being reincarnated with us. All our desks are busy at the moment.', 7, 17],
  [1.65, 'Your position', 'You are number <b>4,021,999</b> in the queue.', 60, 24],
  [3.0, 'Estimated wait', 'One lifetime.', 10, 60],
  [4.1, 'Please note', 'Your life is important to us.', 58, 64],
];
/** When the queue suddenly moves, and when it has gone. */
const [RUSH, FREE] = [4.7, 5.5];

export class Past {
  constructor(app) {
    this.app = app;
    this.el = document.getElementById('past');
    this.part = '';
    this.t = 0;
    this.sheet = null;
  }

  /** Everything goes, say because somebody has gone back to the title. */
  clear() {
    this.part = '';
    this.sheet?.el.remove();
    this.sheet = null;
    this.phone = this.said = this.how = this.line = null;
    this.el.replaceChildren();
  }

  /** Follows the core from one piece of the evening to the next. */
  sync(part = '') {
    if (part === this.part) return;
    const was = this.part;
    this.part = part;
    this.t = 0;
    this.away(this.phone);
    this.phone = null;
    this.away(this.how);
    this.how = null;
    if (was === 'between') this.el.querySelectorAll('.glass').forEach((w) => this.away(w));
    // Somebody was in a hurry.
    if (was === 'page') this.sheet?.turn();
    if (!part) this.el.querySelectorAll(':scope > :not(canvas)').forEach((x) => this.away(x));
  }
  away(el) {
    if (!el) return;
    el.classList.add('leave');
    setTimeout(() => el.remove(), 450);
  }

  /** Something the core has said. True if it was meant for this. */
  event(e) {
    this.sync(this.app.h.past);
    switch (e.e) {
      case 'phone':
        this.write(e.me, e.t);
        return true;
      case 'typing':
        this.dots();
        return true;
      case 'caption':
        this.caption(e.k, e.t, e.x);
        return true;
      case 'walk':
        this.teach();
        return true;
      case 'page':
        this.sheet?.el.remove();
        this.sheet = new Sheet(this.app);
        this.el.append(this.sheet.el);
        return true;
      case 'queue':
        this.hold = 0;
        this.number = null;
        return true;
      case 'name':
        this.app.ask();
        return true;
      case 'landed':
        return true;
    }
    return false;
  }

  // ------------------------------------------------------------ The phone

  log() {
    if (!this.phone) {
      this.phone = make('phone', `<header><span class="spark">${spark}</span>Aldovic</header><div></div>`);
      this.phone.classList.toggle('alone', this.part !== 'street');
      this.phone.setAttribute('aria-live', 'polite');
      this.el.append(this.phone);
    }
    return this.phone.lastElementChild;
  }
  write(me, text) {
    const log = this.log();
    log.querySelector('.dots')?.remove();
    const p = document.createElement('p');
    p.className = me ? 'me' : '';
    p.textContent = text;
    log.append(p);
    while (log.children.length > 4) log.firstElementChild.remove();
  }
  dots() {
    const log = this.log();
    if (log.querySelector('.dots')) return;
    log.insertAdjacentHTML('beforeend', '<p class="dots"><i></i><i></i><i></i></p>');
    while (log.children.length > 4) log.firstElementChild.remove();
  }

  // ------------------------------------------------------------ Words

  caption(kind, title, text) {
    const el = make(`words w-${kind}`, kind === 'title' ? logo() : `<b>${esc(title)}</b>${text ? `<span>${esc(text)}</span>` : ''}`);
    el.addEventListener('animationend', (e) => e.target === el && el.remove());
    this.el.append(el);
  }
  /** How to walk, for as long as nobody does. */
  teach() {
    if (!this.app.settings.hints) return;
    this.how = make('how', '');
    this.walked = this.app.hints.walked;
    this.label = '';
    this.el.append(this.how);
  }
  /** What the voice at his ear says while a scene is on, where the game has no window for it. */
  subtitle(h) {
    const s = h.past && h.m === 'scene' && h.say && !h.say.c ? h.say : null;
    if (s?.n === this.line?.n) return;
    this.away(this.line?.el);
    this.line = null;
    if (!s) return;
    const el = make('spoken', `<span class="spark">${spark}</span><p>${esc(s.t)}</p>`);
    el.setAttribute('aria-live', 'polite');
    this.el.append(el);
    this.line = { n: s.n, el };
  }

  // ------------------------------------------------------------ On hold

  wait(dt) {
    const was = this.hold;
    const now = (this.hold += dt);
    const past = (t) => was < t && now >= t;
    for (const [t, title, text, x, y] of HOLD) {
      if (!past(t)) continue;
      const w = make('glass onhold', `<h3>${title}</h3><p>${text}</p>`);
      w.style.left = `${x}%`;
      w.style.top = `${y}%`;
      this.el.append(w);
      this.number ??= w.querySelector('b');
      this.app.sound.play('system', 0.55);
    }
    if (now > RUSH && this.number) {
      const k = clamp((now - RUSH) / (FREE - RUSH - 0.1));
      const n = Math.max(1, Math.round(4021999 * (1 - k) ** 3));
      this.number.textContent = n.toLocaleString('en-US');
    }
    if (past(FREE)) {
      this.el.querySelectorAll('.onhold').forEach((w) => this.away(w));
      this.el.append(make('glass onhold free', '<h3>A desk is now free</h3><p>Please have your parcel ready.</p>'));
      this.app.sound.play('ding', 0.8);
    }
  }

  // ------------------------------------------------------------ Every frame

  /** Right after the engine has drawn, while its picture can still be copied. */
  look(view) {
    this.sheet?.look(view);
  }
  step(h, dt) {
    this.sync(h.past);
    if (this.app.paused) dt = 0;
    this.t += dt;
    if (this.sheet && !this.sheet.step(dt)) this.sheet = null;
    if (!this.part) return;
    this.subtitle(h);
    if (this.part === 'between' && this.hold !== undefined) this.wait(dt);
    // He has looked up.
    if (this.part === 'truck' && this.phone && this.t > 2.3) {
      this.away(this.phone);
      this.phone = null;
    }
    if (this.how) {
      const label = `<span class="keys">${WASD()}</span><b>Walk home</b><span class="keys">${kbd('Mouse')}</span><b>Look</b>`;
      if (label !== this.label) this.how.innerHTML = this.label = label;
      if (this.app.hints.walked > this.walked + 1.6) {
        this.away(this.how);
        this.how = null;
      }
    }
  }
}

// ------------------------------------------------------------ A page of a manga

/** Lettering for noises: every letter is a few strokes that begin thick and end thin, [x, y, width, x, y, width]. */
const STROKES = {
  S: [[0.9, 0.04, 0.24, 0.12, 0.24, 0.2], [0.1, 0.2, 0.16, 0.84, 0.6, 0.26], [0.88, 0.54, 0.24, 0.0, 1.0, 0.09]],
  K: [[0.22, -0.02, 0.26, 0.12, 1.02, 0.2], [0.92, 0.0, 0.1, 0.24, 0.56, 0.24], [0.34, 0.42, 0.16, 1.0, 1.04, 0.28]],
  R: [[0.2, 0.0, 0.24, 0.1, 1.02, 0.2], [0.08, 0.07, 0.18, 0.88, 0.2, 0.24], [0.9, 0.16, 0.24, 0.22, 0.56, 0.18], [0.36, 0.48, 0.18, 1.0, 1.04, 0.28]],
  E: [[0.2, 0.0, 0.24, 0.12, 1.0, 0.24], [0.1, 0.09, 0.2, 0.95, 0.0, 0.17], [0.14, 0.5, 0.18, 0.78, 0.45, 0.13], [0.06, 0.92, 0.2, 1.0, 0.98, 0.25]],
  '!': [[0.6, 0.0, 0.42, 0.38, 0.7, 0.12], [0.36, 0.86, 0.22, 0.33, 1.0, 0.2]],
};
const WIDE = { '!': 0.52 };

/** Writes a noise from `x, y` on, every letter larger than the one before by `grow`. */
function noise(g, text, x, y, size, { grow = 1, turn = 0, lean = -0.18, climb = 0 } = {}) {
  g.save();
  g.translate(x, y);
  g.rotate(turn);
  let at = 0;
  [...text].forEach((ch, i) => {
    const h = size * grow ** i;
    g.save();
    g.translate(at, -climb * h * i);
    g.transform(1, 0, lean, 1, 0, 0);
    g.beginPath();
    for (const [x0, y0, w0, x1, y1, w1] of STROKES[ch]) {
      const [ax, ay, bx, by] = [x0 * h * 0.8, (y0 - 1) * h, x1 * h * 0.8, (y1 - 1) * h];
      const l = Math.hypot(bx - ax, by - ay) || 1;
      const [nx, ny] = [-(by - ay) / l, (bx - ax) / l];
      const [p, q] = [(w0 * h) / 2, (w1 * h) / 2];
      g.moveTo(ax + nx * p, ay + ny * p);
      g.lineTo(bx + nx * q, by + ny * q);
      g.lineTo(bx - nx * q, by - ny * q);
      g.lineTo(ax - nx * p, ay - ny * p);
      g.closePath();
    }
    g.lineJoin = 'miter';
    g.miterLimit = 2.5;
    g.strokeStyle = INK;
    g.lineWidth = h * 0.17;
    g.stroke();
    g.fillStyle = PAPER;
    g.fill();
    g.restore();
    at += h * 0.8 * (WIDE[ch] ?? 1.12);
  });
  g.restore();
}

/** A shape drawn smaller by so much at each of its sides. The corners go round clockwise. */
function inset(p, by) {
  const n = p.length;
  const lines = p.map(([x, y], i) => {
    const [u, v] = p[(i + 1) % n];
    const l = Math.hypot(u - x, v - y);
    const [nx, ny] = [-(v - y) / l, (u - x) / l];
    return [x + nx * by[i], y + ny * by[i], (u - x) / l, (v - y) / l];
  });
  return lines.map(([x, y, dx, dy], i) => {
    const [u, v, ex, ey] = lines[(i + n - 1) % n];
    const k = ((u - x) * ey - (v - y) * ex) / (dx * ey - dy * ex);
    return [x + dx * k, y + dy * k];
  });
}

/** The frames of the page, and what of its picture each of them shows: middle and height, in heights of the picture. */
function frames(w, h) {
  const m = Math.min(w, h) * 0.026;
  const g = Math.min(w, h) * 0.0085;
  if (w > h * 1.12) {
    const v = (y) => w * (0.608 - (0.1 * y) / h);
    const low = (x) => h * (0.525 + (0.105 * x) / w);
    const mid = (x) => h * (0.196 + (0.055 * x) / w);
    const meet = (f) => {
      let x = w * 0.57;
      for (let i = 0; i < 9; i++) x = v(f(x));
      return [x, f(x)];
    };
    const [a, b] = [meet(mid), meet(low)];
    return [
      { p: inset([[0, 0], [v(0), 0], b, [0, low(0)]], [m, g, g, m]), at: [0.02, 0.0], tall: 1.0, from: [-1, 0] },
      { p: inset([[v(0), 0], [w, 0], [w, mid(w)], a], [m, m, g, g]), at: [0.22, -0.055], tall: 0.3, from: [1, 0] },
      { p: inset([a, [w, mid(w)], [w, low(w)], b], [g, m, g, g]), at: [-0.12, -0.02], tall: 0.92, from: [1, 0.3] },
      { p: inset([[0, low(0)], b, [w, low(w)], [w, h], [0, h]], [g, g, m, m, m]), at: [0.12, 0.12], tall: 0.5, from: [0, 1] },
    ];
  }
  const cut = [0, 0.33, 0.47, 0.72, 1];
  const lean = [0, 0.03, -0.025, 0.03, 0];
  const y = (i, x) => h * (cut[i] + (lean[i] * x) / w);
  const look = [[0.02, 0, 0.9], [0.22, -0.055, 0.3], [-0.12, -0.06, 0.8], [0.02, 0.14, 0.55]];
  return look.map(([x, u, tall], i) => ({
    p: inset([[0, y(i, 0)], [w, y(i, w)], [w, y(i + 1, w)], [0, y(i + 1, 0)]], [i ? g : m, m, i < 3 ? g : m, m]),
    at: [x, u],
    tall,
    from: [i % 2 ? 1 : -1, 0],
  }));
}
/** The earliest moment for each drawing, how long all of them stay, and how many pictures the engine needs to settle. */
const COMES = [0.0, 0.62, 1.2, 1.9];
const STAYS = 2.1;
const SETTLE = 9;

class Sheet {
  constructor(app) {
    this.app = app;
    const r = Math.min(devicePixelRatio || 1, 2);
    this.el = document.createElement('canvas');
    this.el.className = 'manga';
    const w = (this.el.width = Math.round(innerWidth * r));
    const h = (this.el.height = Math.round(innerHeight * r));
    this.g = this.el.getContext('2d');
    this.frames = frames(w, h);
    this.r = r;
    for (const f of this.frames) {
      const [xs, ys] = [f.p.map((p) => p[0]), f.p.map((p) => p[1])];
      f.x = Math.min(...xs);
      f.y = Math.min(...ys);
      f.w = Math.max(...xs) - f.x;
      f.h = Math.max(...ys) - f.y;
    }
    this.t = 0;
    this.n = 0;
    this.got = 0;
    this.on = true;
    // The same lines every time.
    let seed = 7;
    this.luck = () => ((seed = (seed * 16807) % 2147483647) % 10007) / 10007;
    app.command('still 0');
    this.g.fillStyle = PAPER;
    this.g.fillRect(0, 0, w, h);
  }

  /** Cuts the next drawing out of the picture the engine has just made. */
  look(view) {
    if (!this.on || this.got > 3 || ++this.n < SETTLE) return;
    this.n = 0;
    const f = this.frames[this.got++];
    // A little more than the frame shows, so that it can come closer.
    const pic = (f.pic = document.createElement('canvas'));
    pic.width = Math.ceil(f.w * 1.06);
    pic.height = Math.ceil(f.h * 1.06);
    const { width: vw, height: vh } = view;
    let sh = Math.min(vh, vh * f.tall);
    let sw = (sh * f.w) / f.h;
    if (sw > vw) [sw, sh] = [vw, (vw * f.h) / f.w];
    const sx = clamp(vw / 2 + f.at[0] * vh - sw / 2, 0, vw - sw);
    const sy = clamp(vh / 2 + f.at[1] * vh - sh / 2, 0, vh - sh);
    const g = pic.getContext('2d', { willReadFrequently: this.got === 1 });
    g.imageSmoothingQuality = 'high';
    g.drawImage(view, sx, sy, sw, sh, 0, 0, pic.width, pic.height);
    // A browser that does not hand out the picture gets no page.
    if (this.got === 1 && !g.getImageData(pic.width >> 1, pic.height >> 1, 1, 1).data[3]) return this.done();
    this.app.command(`still ${this.got < 4 ? this.got : 9}`);
  }

  /** False once it has been turned. */
  step(dt) {
    if (!this.on) return this.el.isConnected;
    this.t += dt;
    this.draw();
    if (this.got > 3 && this.frames[3].came !== undefined && this.t > this.frames[3].came + STAYS) this.done();
    return true;
  }
  done() {
    this.app.command('turned');
    this.turn();
  }
  turn() {
    if (!this.on) return;
    this.on = false;
    this.el.classList.add('turn');
    this.app.sound.play('leaf', 0.8);
    this.el.addEventListener('animationend', () => this.el.remove());
    setTimeout(() => this.el.remove(), 1200);
  }

  draw() {
    const { g, el } = this;
    g.fillStyle = PAPER;
    g.fillRect(0, 0, el.width, el.height);
    const still = calm.matches;
    this.frames.forEach((f, i) => {
      if (!f.pic || this.t < COMES[i]) return;
      if (f.came === undefined) {
        f.came = this.t;
        f.lines = this.rays(f, i);
        this.app.sound.play(i === 3 ? 'boom' : 'thud', i === 3 ? 0.35 : 0.9, 0, 0.8 + 0.1 * i);
      }
      const t = this.t - f.came;
      const k = still ? 1 : 1 - (1 - clamp(t / 0.17)) ** 3;
      const near = 1 + (still ? 0 : 0.2 * (1 - k) + 0.012 * Math.min(t, 3));
      const path = () => {
        g.beginPath();
        f.p.forEach(([x, y], j) => (j ? g.lineTo(x, y) : g.moveTo(x, y)));
        g.closePath();
      };
      g.save();
      g.translate(f.from[0] * (1 - k) * el.width * 0.06, f.from[1] * (1 - k) * el.width * 0.06);
      g.globalAlpha = clamp(0.25 + k);
      path();
      g.save();
      g.clip();
      const [w, h] = [f.w * near * 1.03, f.h * near * 1.03];
      g.drawImage(f.pic, f.x + (f.w - w) / 2, f.y + (f.h - h) / 2, w, h);
      this.over(f, i, t);
      if (!still && t < 0.2) {
        g.globalAlpha = 0.85 * (1 - t / 0.2) ** 2;
        g.fillStyle = '#fff';
        g.fillRect(f.x, f.y, f.w, f.h);
      }
      g.restore();
      path();
      g.lineJoin = 'miter';
      g.lineWidth = Math.max(2, Math.min(el.width, el.height) * 0.0045);
      g.strokeStyle = INK;
      g.stroke();
      g.restore();
    });
  }

  /** Lines that run towards the middle of attention, as thin triangles. */
  rays(f, i) {
    const [n, cx, cy, inner] = [[64, 0.5, 0.52, 0.72], [90, 0.52, 0.55, 0.6], [0], [44, 0.42, 0.45, 0.8]][i];
    const out = [];
    for (let k = 0; k < n; k++) {
      const a = ((k + this.luck()) / n) * Math.PI * 2;
      const [dx, dy] = [Math.cos(a), Math.sin(a)];
      // To the edge of an ellipse that holds the frame.
      const [rx, ry] = [f.w * 0.75, f.h * 0.75];
      const r = inner + 0.26 * this.luck() ** 1.5;
      const wide = (0.004 + 0.02 * this.luck() ** 2) * Math.max(f.w, f.h);
      out.push([f.x + f.w * cx + dx * rx * r, f.y + f.h * cy + dy * ry * r, f.x + f.w * cx + dx * rx * 1.5, f.y + f.h * cy + dy * ry * 1.5, wide]);
    }
    return out;
  }
  over(f, i, t) {
    const { g } = this;
    const u = Math.min(this.el.width, this.el.height) / 100;
    g.fillStyle = PAPER;
    g.beginPath();
    for (const [x, y, u1, v1, wide] of f.lines) {
      const l = Math.hypot(u1 - x, v1 - y) || 1;
      const [nx, ny] = [(-(v1 - y) / l) * wide, ((u1 - x) / l) * wide];
      g.moveTo(x, y);
      g.lineTo(u1 + nx, v1 + ny);
      g.lineTo(u1 - nx, v1 - ny);
    }
    g.fill();
    // Brakes, from far away to right here.
    const jolt = t < 0.7 && !calm.matches ? (Math.sin(t * 95) * u * 0.35 * (0.7 - t)) / 0.7 : 0;
    if (i === 0) noise(g, 'SKREEE', f.x + f.w * 0.035 + jolt, f.y + f.h * 0.33, f.h * 0.15, { grow: 1.155, turn: 0.085, lean: -0.22 });
    if (i === 1) noise(g, '!!', f.x + f.w * 0.82 + jolt, f.y + f.h * 0.78, f.h * 0.58, { turn: 0.1, lean: -0.12, grow: 1.12 });
    if (i === 3) {
      this.box('It stopped.', f.x + u * 2.4, f.y + u * 2.2 + f.h * 0.02, u, t - 0.15, 0);
      // Above the way past all this, which is only as large as it will be once the page lies there.
      this.free ??= (document.getElementById('skip').getBoundingClientRect().top || innerHeight) * this.r;
      this.box('They usually don\u2019t.', f.x + f.w - u * 2.4, Math.min(f.y + f.h - u * 2.2, this.free - u * 1.6), u, t - 0.95, 1);
    }
  }
  /** A voice without a mouth. `end`: does it stand to the left of and above its place? */
  box(text, x, y, u, t, end) {
    if (t < 0) return;
    const { g } = this;
    const size = u * (this.el.width > this.el.height ? 3.7 : 3);
    g.save();
    g.globalAlpha = clamp(t / 0.12);
    g.font = `italic 600 ${size}px "Sitka Text","Iowan Old Style","Palatino Linotype",Georgia,serif`;
    const w = g.measureText(text).width + size * 1.5;
    const h = size * 1.75;
    if (end) [x, y] = [x - w, y - h];
    g.fillStyle = PAPER;
    g.strokeStyle = INK;
    g.lineWidth = u * 0.42;
    g.beginPath();
    g.rect(x, y, w, h);
    g.fill();
    g.stroke();
    g.fillStyle = INK;
    g.textBaseline = 'middle';
    g.textAlign = 'center';
    g.fillText(text, x + w / 2, y + h * 0.53);
    g.restore();
  }
}

// ------------------------------------------------------------ The form

/** Somebody's name, in a hurry, across a dotted line. */
const SIGNED = 'M2 20C8 4 14 3 13 14S5 27 9 21 22 6 21 15s5 6 8 1 7-9 7-2 4 6 8 1 5-12 4-3 5 8 9 2 9-9 10-2 6 5 11 1c8-6 14-5 27-8M4 27C32 22 66 23 96 19';

/** Asks for a name on paper. With `skip` it is the way past the whole evening. */
export function form(ui, { skip } = {}) {
  const { app } = ui;
  const was = app.saves.get(app.saves.latest())?.name ?? '';
  const box = (on, t) => `<span class="tick${on ? ' on' : ''}">${on ? icon('tick') : ''}</span>${t}`;
  const el = make(
    'formal',
    `<div class="form"><header><b>Reincarnation Desk</b><span>Form 1: one new world, one cheat skill</span></header>
      <label><span>Name</span><input maxlength="18" placeholder="What should we call you?" aria-label="Your name" autocomplete="off" autocapitalize="words" enterkeyhint="done" spellcheck="false" value="${esc(was)}"></label>
      <div><span>Arrived by</span><p>${box(false, 'Truck')}${box(true, 'Parcel')}${box(false, 'Other')}</p></div>
      <div><span>Cheat skill</span><p class="pen">Aldovic <small>(the last one)</small></p></div>
      <div><span>Returns</span><p>None. We have seen what comes back.</p></div>
      <div><span>Signed</span><p><svg viewBox="0 0 100 30" aria-hidden="true"><path d="${SIGNED}"/></svg></p></div>
      <button class="btn main">Hand it in</button><div class="stamp" aria-hidden="true">Approved</div></div>`
  );
  const input = el.querySelector('input');
  let done = false;
  const hand = () => {
    if (done) return;
    done = true;
    const name = input.value.trim();
    input.blur();
    el.classList.add('done');
    if (skip) app.sound.play('stamp');
    else app.command(`named ${name}`);
    setTimeout(() => {
      ui.close();
      if (skip) app.born(name);
    }, 750);
  };
  el.querySelector('button').onclick = hand;
  return {
    el,
    stay: true,
    over: true,
    writes: true,
    live: !skip,
    focus() {
      input.focus();
      input.select();
    },
    key(e) {
      if (!['Enter', 'NumpadEnter'].includes(e.code) && e.key !== 'Enter') return false;
      if (e.target !== input) return false;
      e.preventDefault();
      hand();
      return true;
    },
  };
}
