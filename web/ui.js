// The stack of screens: which one is in front, where the cursor stands, and the keys that every
// screen understands. What the screens look like is in the files they come from.
import { doing, touched } from './keys.js';
import { $, STOPS, stops } from './parts.js';
import { code, pause, saves, sure, title } from './menu.js';
import { system } from './system.js';
import { chat } from './console.js';
import { map } from './map.js';
import { shop } from './shop.js';
import { credits, fallen } from './ends.js';
import { form } from './past.js';
import { Talk } from './talk.js';

/**
 * What a screen may bring along: `el`; `focus()` for where the cursor begins; `key(e)`, which says
 * whether it used the key; `step(dt)`; `close()`; `stay`, if Esc does not close it; `over`, if what is
 * below stays visible; `live`, if the game goes on behind it; `also`, actions whose keys close it;
 * `writes`, if there is something to type.
 */
const SCREENS = { title, form, sure, saves, code, pause, system, console: chat, map, shop, fallen, credits };
const WAYS = { ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0], ArrowLeft: [-1, 0] };
const STEPS = { back: [0, 1], forward: [0, -1], right: [1, 0], left: [-1, 0] };
const typing = (e) => e instanceof HTMLTextAreaElement || (e instanceof HTMLInputElement && e.type !== 'range');

export class Ui {
  /** `app` brings the game, settings and sound together; see main.js. */
  constructor(app) {
    this.app = app;
    this.stack = [];
    /** Which page of the System was open last. */
    this.tab = 'status';
    this.talk = new Talk(app);
    // One cursor for everything: the mouse carries it along.
    $('screens').addEventListener('pointermove', (e) => {
      if (e.pointerType === 'touch' || (!e.movementX && !e.movementY)) return;
      const b = e.target.closest?.(STOPS);
      if (!b || b === document.activeElement || typing(document.activeElement)) return;
      b.focus({ preventScroll: true });
      app.sound.play('point', 0.12);
    });
    // The cross in the corner of a window, for people without an Esc key.
    $('screens').addEventListener(
      'click',
      (e) => {
        if (!e.target.closest?.('[data-shut]')) return;
        e.stopPropagation();
        this.back();
      },
      true
    );
  }
  /** One step back, as if by Esc. */
  back() {
    this.key({ code: 'Escape', key: 'Escape', target: document.body, preventDefault() {} });
  }
  get top() {
    return this.stack.at(-1);
  }
  get open() {
    return this.top?.name ?? null;
  }
  ask(line) {
    return this.app.command(line);
  }

  show(name, arg) {
    const s = SCREENS[name](this, arg);
    if (!s) return false;
    s.name = name;
    s.el.classList.add('screen');
    const below = this.top;
    if (below) {
      below.last = document.activeElement;
      // Another screen on top hides the one below.
      if (!s.over) below.el.hidden = true;
    }
    this.stack.push(s);
    $('screens').append(s.el);
    const own = s.el.querySelector('[autofocus]');
    // Fingers need no cursor, and a keyboard that jumps up by itself is in the way.
    if (touched()) document.activeElement?.blur?.();
    else if (own) own.focus();
    else if (s.focus) s.focus();
    else this.first(s.el);
    this.app.changed();
    return true;
  }
  close() {
    const s = this.stack.pop();
    if (!s) return;
    s.close?.();
    s.el.classList.add('leave');
    s.el.inert = true;
    setTimeout(() => s.el.remove(), 200);
    const below = this.top;
    document.activeElement?.blur?.();
    if (below) {
      below.el.hidden = false;
      if (!touched()) below.last?.focus?.({ preventScroll: true });
    }
    this.app.changed();
  }
  closeAll() {
    while (this.stack.length) this.close();
  }
  step(dt) {
    this.top?.step?.(dt);
  }

  // ------------------------------------------------------------ The cursor

  first(el) {
    if (!touched()) stops(el)[0]?.focus({ preventScroll: true });
  }
  /** To the next thing in a direction, the way it looks. */
  go(dx, dy) {
    const s = this.top;
    if (!s) return;
    const all = stops(s.el);
    const el = document.activeElement;
    if (!all.includes(el)) return this.first(s.el);
    const a = el.getBoundingClientRect();
    let best = null;
    let least = Infinity;
    const look = (r) => {
      const along = dx > 0 ? r.left - a.right : dx < 0 ? a.left - r.right : dy > 0 ? r.top - a.bottom : a.top - r.bottom;
      const beside = dx ? Math.max(0, r.top - a.bottom, a.top - r.bottom) : Math.max(0, r.left - a.right, a.left - r.right);
      const off = dx ? Math.abs(r.top + r.height / 2 - a.top - a.height / 2) : Math.abs(r.left + r.width / 2 - a.left - a.width / 2);
      return { along, score: Math.max(0, along) + beside * 3 + off * 0.3 };
    };
    for (const b of all) {
      if (b === el) continue;
      const { along, score } = look(b.getBoundingClientRect());
      if (along >= -5 && score < least) [best, least] = [b, score];
    }
    // At the end of a list it begins again at the other end.
    if (!best && dy) {
      const col = all.filter((b) => {
        const r = b.getBoundingClientRect();
        return Math.min(r.right, a.right) - Math.max(r.left, a.left) > 0;
      });
      best = dy > 0 ? col[0] : col.at(-1);
    }
    if (!best || best === el) return;
    best.focus({ preventScroll: true });
    best.scrollIntoView({ block: 'nearest' });
    // In a list with a page beside it, standing on a line opens it.
    if ('pick' in best.dataset) return best.click();
    this.app.sound.play('point', 0.18);
  }

  /** A key while a screen is open. */
  key(e) {
    const s = this.top;
    if (!s) return;
    const text = typing(e.target);
    // Holding a key down chooses once.
    if (e.repeat && !text && ['Enter', 'NumpadEnter', 'Space'].includes(e.code)) return e.preventDefault();
    if (s.key?.(e)) return;
    const act = text ? null : doing(e.code);
    if (e.code === 'Escape' || (act && s.also?.includes(act))) {
      e.preventDefault();
      if (s.stay) return;
      this.app.sound.play('next');
      return this.close();
    }
    const way = WAYS[e.code] ?? STEPS[act];
    if (way && !text) {
      e.preventDefault();
      this.go(...way);
    }
  }
}
