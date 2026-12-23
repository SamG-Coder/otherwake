// What came out of a parcel: the slip it was sent back with, and small tags
// beside the hero's face for whatever of it is still going on.
import { icon, esc } from './icons.js';
import { rich, touched } from './keys.js';
import { $, clamp, replay } from './parts.js';

/** What it says on the stamp. */
const STAMP = { curse: 'Curse', gift: 'Gift', event: 'Event', lesson: 'Favour', duel: 'Duel', queue: 'Next' };
const clock = (s) => (s >= 60 ? `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}` : `${s} s`);
/** Quick at first, a little too far, and back. */
const roll = (x) => (x < 1 ? 1 - (1 - x) ** 3 * (1 - x * 0.35) : 1);

export class Fates {
  constructor(sound) {
    this.sound = sound;
    this.slip = $('slip');
    this.box = $('fates');
    this.tags = new Map();
    this.clear();
  }

  clear() {
    this.now = null;
    this.slip.hidden = true;
    this.box.replaceChildren();
    this.tags.clear();
  }

  event(e) {
    if (e.k === 'spin') this.spin(e);
    else if (e.k === 'on') this.open(e);
    else this.over(e);
  }

  /** Names run past in a window, and stop at one of them. */
  spin(e) {
    const el = this.slip;
    this.now = { lot: e.lot, secs: e.secs, t: 0, rows: e.row.length, at: -1, open: false, left: Infinity };
    el.className = `slip ${e.cat ? 'cat' : ''}`;
    el.innerHTML = `<i class="code"></i><i class="hole"></i>
      <header><b>${esc(e.head ?? 'Reincarnation Desk')}</b><span>${e.head ? 'By word of mouth' : `Returned goods \u00b7 No. ${String(400 + e.n * 17).padStart(4, '0')}`}</span></header>
      <div class="reel"><ol>${e.row.map((r) => `<li data-s="${r.s}" style="--k:${Math.min(1, 15.5 / r.t.length).toFixed(2)}">${icon(`lot-${r.k}`)}<b>${esc(r.t)}</b></li>`).join('')}</ol></div>
      <div class="fold"><div class="text"></div></div><em></em>`;
    this.list = el.querySelector('ol');
    el.hidden = false;
    replay(el, 'in');
  }

  /** It is what it is. */
  open(e) {
    // Some come without a parcel: there is nothing to run past, then.
    if (!this.now || this.now.lot !== e.lot || this.now.open) this.spin({ ...e, secs: 0, n: Math.floor(Math.random() * 90), row: [{ k: e.lot, t: e.t, s: e.s }] });
    const { now, slip: el } = this;
    now.t = now.secs;
    now.open = true;
    const lines = [
      `<p class="what">${esc(e.what)}</p>`,
      e.but && `<p class="but"><b>On the bright side</b>${esc(e.but)}</p>`,
      e.out && `<p class="out"><b>${e.s === 'curse' ? 'Way out' : 'What to do'}</b>${esc(e.out)}${e.of > 1 ? `: <i>${Math.round(e.of)}</i>` : ''}</p>`,
      e.why && `<p class="why"><b>${e.head ? 'By the way' : 'Reason for return'}</b><q>${esc(e.why)}</q></p>`,
    ].filter(Boolean);
    el.querySelector('.text').innerHTML = lines.join('');
    el.querySelector('em').textContent = STAMP[e.lot] ?? STAMP[e.s];
    el.dataset.s = e.s;
    el.classList.add('open');
    setTimeout(() => this.now === now && this.sound.play('stamp', 0.7), 210);
    // Long enough to read it, and not longer: some of them have legs.
    const letters = (e.what + e.but + e.out + e.why).length;
    now.left = e.s === 'event' ? clamp(2.6 + letters * 0.022, 4, 6.5) : clamp(3 + letters * 0.034, 5, 9.5);
    this.show();
  }

  over(e) {
    const el = this.tags.get(e.lot);
    if (!el) return;
    this.tags.delete(e.lot);
    el.classList.add(e.won ? 'won' : 'lost');
    el.querySelector('small').textContent = e.won ? (e.s === 'curse' ? 'Broken' : 'Done') : e.s === 'event' ? 'Over' : 'Worn off';
    setTimeout(() => {
      el.classList.add('leave');
      setTimeout(() => el.remove(), 420);
    }, 1500);
  }

  /** How far the slip reaches to the right and down, while there is one. It folds out, so this grows. */
  get edge() {
    const { slip } = this;
    return this.now && { right: slip.offsetLeft + slip.offsetWidth, bottom: slip.offsetTop + slip.offsetHeight };
  }

  show() {
    const { now, list } = this;
    const k = now.secs ? roll(clamp(now.t / (now.secs - 0.25))) : 1;
    const y = k * (now.rows - 1);
    list.style.transform = `translateY(${(-y * 100) / now.rows}%)`;
    const at = Math.round(y);
    if (at !== now.at) {
      list.children[now.at]?.classList.remove('on');
      list.children[at].classList.add('on');
      this.slip.dataset.s = list.children[at].dataset.s;
      if (now.at >= 0 && now.secs) this.sound.play('point', 0.32 + 0.3 * k, -0.15, 0.8 + 0.35 * k);
      now.at = at;
    }
  }

  draw(h, dt) {
    const { now } = this;
    if (now) {
      if (now.t < now.secs) {
        now.t = Math.min(now.secs, now.t + dt);
        this.show();
      } else if (now.open) {
        // Whoever is being bitten has read enough.
        now.left -= dt * (h.danger ? 1.5 : 1);
        if (now.left <= 0) {
          this.now = null;
          this.slip.classList.add('leave');
          setTimeout(() => this.now || (this.slip.hidden = true), 420);
        }
      }
    }
    for (const a of h.fate ?? []) this.tag(a);
    for (const [k, el] of this.tags) {
      if ((h.fate ?? []).some((a) => a.k === k)) continue;
      // Gone without a word, as when another story begins.
      el.remove();
      this.tags.delete(k);
    }
  }

  tag(a) {
    let el = this.tags.get(a.k);
    if (!el) {
      el = document.createElement('div');
      el.className = 'fate';
      el.dataset.do = 'parcels';
      el.dataset.s = a.s;
      el.innerHTML = `<span class="pic">${icon(`lot-${a.k}`)}</span><div><b>${esc(a.t)}</b><small></small></div><time></time><u></u>`;
      this.box.append(el);
      this.tags.set(a.k, el);
    }
    const [, words, time, bar] = el.children;
    const put = (at, name, v, go) => {
      if (at[name] !== v) go((at[name] = v));
    };
    const [n, of] = [a.n ?? 0, a.of ?? 0];
    put(el, 'way', `${a.o ?? ''}|${n}|${of}`, () => {
      words.lastElementChild.innerHTML = `${a.o ? rich(a.o) : ''}${of > 1 ? ` <i>${n}<s>/</s>${of}</i>` : ''}`;
      if (el.was !== undefined && n > el.was) replay(el, 'step');
      el.was = n;
    });
    put(el, 'sec', a.sec, (s) => (time.textContent = s === undefined ? '' : clock(s)));
    put(el, 'part', of ? (n / of).toFixed(3) : '0', (v) => el.style.setProperty('--n', v));
    put(el, 'len', (a.l ?? 1).toFixed(3), (v) => bar.style.setProperty('--l', v));
    const soon = a.sec !== undefined && a.sec <= 10;
    put(el, 'soon', soon, (v) => el.classList.toggle('soon', v));
  }

  /** How many are to be seen, for whatever stands below them on a phone. */
  get rows() {
    return touched() ? Math.ceil(this.tags.size / 2) : this.tags.size;
  }
}
