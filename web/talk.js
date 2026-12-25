// Conversations: the box at the bottom, the answers, and a list of everything that has been said.
import { doing, keyed } from './keys.js';
import { esc } from './icons.js';
import { $ } from './parts.js';

const KEPT = 60;

/** Letters `from` to `to` of a line. Words between asterisks lean, also while only half of one is there. */
function part(all, from, to) {
  let lean = all.slice(0, from).filter((c) => c === '*').length % 2 > 0;
  let out = lean ? '<em>' : '';
  for (const c of all.slice(from, to)) {
    if (c !== '*') out += esc(c);
    else out += (lean = !lean) ? '<em>' : '</em>';
  }
  return lean ? `${out}</em>` : out;
}

export class Talk {
  constructor(app) {
    this.app = app;
    this.el = $('talk');
    [this.name, this.p, this.ol, this.more] = ['.name', 'p', 'ol', '.more'].map((s) => this.el.querySelector(s));
    this.now = null;
    this.sel = 0;
    this.slide = 0;
    /** What was said lately, by whom: for the System's page. */
    this.lines = [];
    this.ol.addEventListener('pointerover', (e) => {
      const li = e.target.closest('li');
      if (li) this.select([...this.ol.children].indexOf(li));
    });
    this.el.addEventListener('click', (e) => {
      e.stopPropagation();
      if (e.target.closest('li')) this.choose(this.sel);
      else this.next();
    });
  }
  clear() {
    this.lines = [];
  }
  /** Writes a line down. The same one twice in a row counts once. */
  note(who, name, text) {
    if (!text || this.lines.at(-1)?.text === text.replaceAll('*', '')) return;
    this.lines.push({ who, name, text: text.replaceAll('*', '') });
    if (this.lines.length > KEPT) this.lines.shift();
  }
  draw(h) {
    const t = h.talk;
    const on = t && !t.wait;
    if (this.el.hidden === !!on) this.el.hidden = !on;
    const { voice } = this.app.sound;
    if (!on) {
      if (this.now) voice.hush('talk');
      this.now = null;
      return;
    }
    if (!this.now || this.now.n !== t.n || this.now.t !== t.t) {
      this.el.className = { king: 'king', aldovic: 'aldovic', hero: 'hero' }[t.k] ?? '';
      this.name.textContent = t.w;
      this.ol.replaceChildren();
      this.picks = '';
      this.sel = 0;
      this.shown = -1;
      this.note(t.k, t.w, t.t);
      if (t.k === 'hero') voice.hush('talk');
      else voice.say(t.t, { who: t.k });
      // Aldovic has no voice, only words and a chime.
      if (t.k === 'aldovic') this.app.sound.play('talk_aldovic', 0.7);
    }
    const upto = t.d ? Infinity : t.c;
    if (this.shown !== upto) {
      this.shown = upto;
      const all = [...keyed(t.t)];
      const n = t.d ? all.length : t.c;
      this.p.innerHTML = `${part(all, 0, n)}<i>${part(all, n)}</i>`;
    }
    const picks = t.d ? t.p : [];
    const key = picks.join('\n');
    if (key !== this.picks) {
      this.picks = key;
      this.ol.innerHTML = picks.map((x, i) => `<li><kbd>${i + 1}</kbd><span>${esc(x)}</span></li>`).join('');
      this.select(0, true);
    }
    this.more.classList.toggle('on', t.d && !picks.length);
    this.now = t;
  }
  select(i, quiet) {
    const n = this.ol.children.length;
    if (!n) return;
    i = (i + n) % n;
    if (i !== this.sel && !quiet) this.app.sound.play('point', 0.3);
    this.sel = i;
    [...this.ol.children].forEach((li, k) => li.classList.toggle('sel', k === i));
  }
  choose(i) {
    if (!this.now?.d || i >= this.now.p.length) return;
    this.note('hero', this.app.h.name ?? 'You', this.now.p[i]);
    this.app.command(`choose ${i}`);
  }
  next() {
    if (!this.now) return;
    if (this.now.d && this.now.p.length) this.choose(this.sel);
    else this.app.command('next');
  }
  /** Returns whether the key meant something here. */
  key(e) {
    const act = doing(e.code);
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.code] ?? { back: 1, forward: -1 }[act];
    if (step) this.select(this.sel + step);
    else if (/^(Digit|Numpad)[1-4]$/.test(e.code)) this.choose(+e.code.at(-1) - 1);
    else if (['Space', 'Enter', 'NumpadEnter'].includes(e.code) || act === 'jump' || act === 'use') {
      if (!e.repeat) this.next();
    } else return false;
    return true;
  }
  /** With the pointer locked, moving the mouse walks through the answers. */
  mouse(dy) {
    if (!this.ol.children.length) return;
    this.slide += dy;
    while (Math.abs(this.slide) > 42) {
      const n = this.ol.children.length;
      const to = this.sel + Math.sign(this.slide);
      this.slide -= Math.sign(this.slide) * 42;
      if (to >= 0 && to < n) this.select(to);
    }
  }
}
