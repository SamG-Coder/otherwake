// Fingers on the glass. The left thumb has a stick that comes to wherever it lands, the right thumb turns
// the view, and around it lie the buttons. What they do is the same as with keys; see main.js.
import { touched } from './keys.js';
import { icon } from './icons.js';
import { $, clamp } from './parts.js';

/**
 * The buttons of the right thumb: what they do, their picture and name, where their middle lies, counted
 * in thumbs from the lower corner, and how large they are. The four spells lie around them; see touch.css.
 */
const ROUND = [
  ['attack', 'blade', 'Strike', 1.2, 1.2, 1.64],
  ['dodge', 'boot', 'Dodge', 2.63, 1, 1.08],
  ['guard', 'shield', 'Guard', 2.25, 2.18, 1.08],
  ['jump', 'leap', 'Jump', 1.15, 2.6, 0.96],
  ['lock', 'aim', 'Lock on', 0.45, 3.3, 0.84],
];
const TOP = [['console', 'ask', 'Talk to Claude'], ['system', 'hex', 'The System'], ['map', 'chart', 'Map'], ['pause', 'pause', 'Pause']];
/** Windows open at once and are not held. */
const PAGES = ['console', 'system', 'parcels', 'map', 'pause'];

/** From where on the stick counts, where it is pushed all the way, and where a sprint begins and ends. In rings. */
const [DEAD, FULL, RUN, WALK] = [0.14, 0.92, 1.36, 1.14];

/**
 * `act` is what fingers can do to the game: `begin(id)`, `end(id)`, `page(id)`, `walk(x, y)`, `run(on)`,
 * `turn(dx, dy)` in pixels, `zoom(by)`, `drift(x)` for the view that follows a walk to the side.
 */
export function glass(app, act) {
  const el = $('touch');
  const tag = (id, pic, name, style = '') => `<div class="tb" data-do="${id}" role="button" aria-label="${name}"${style}>${icon(pic)}</div>`;
  el.innerHTML = `<div id="stick"><svg viewBox="-60 -60 120 120" aria-hidden="true"><circle class="r" r="50"/><circle class="q" r="${50 * DEAD + 15}"/><path class="t" d="M0-57V-50M0 57V50M-57 0H-50M57 0H50"/><path class="go" d="M-14-89 0-101 14-89M-9-103 0-111 9-103"/></svg><i></i></div>
    ${ROUND.map(([id, pic, name, x, y, d]) => tag(id, pic, name, ` style="--x:${x};--y:${y};--d:${d}"`)).join('')}
    <div id="tops">${TOP.map((b) => tag(...b)).join('')}</div>
    <div id="use" class="tb" data-do="use" role="button" hidden>${icon('hand')}<span></span></div>`;
  const stick = $('stick');
  const knob = stick.lastElementChild;
  const use = $('use');
  const by = Object.fromEntries([...el.querySelectorAll('[data-do]')].map((b) => [b.dataset.do, b]));

  /** Every finger that is down, and what it is there for. */
  const down = new Map();
  /** The finger on the stick, and the middle it is measured from. */
  let thumb = null;
  /** A thumb that has stayed on the stick while a window was open. It goes on as soon as the window has gone. */
  let asleep = null;
  const base = { x: 0, y: 0 };
  let ring = 60;
  const me = {
    /** How far the hero is pushed, or nothing. */
    push: null,
    running: false,
    /** When the glass was touched last. Browsers send mouse events after that which nobody has made. */
    last: -1e9,
    on: false,
  };

  // ------------------------------------------------------------ The stick

  const show = (dx, dy) => {
    const k = Math.min(1, (ring * 1.1) / (Math.hypot(dx, dy) || 1));
    knob.style.translate = `${(dx * k).toFixed(1)}px ${(dy * k).toFixed(1)}px`;
    if (me.running) stick.style.setProperty('--way', `${Math.atan2(dx, -dy).toFixed(3)}rad`);
  };
  const place = () => {
    stick.style.left = `${base.x}px`;
    stick.style.top = `${base.y}px`;
  };
  const run = (on) => {
    if (on === me.running) return;
    me.running = on;
    stick.classList.toggle('run', on);
    act.run(on);
  };
  const steer = (f) => {
    let dx = f.x - base.x;
    let dy = f.y - base.y;
    const d = Math.hypot(dx, dy);
    // It comes along when the thumb wanders off, so that the way back is never long.
    const over = d - ring * 1.8;
    if (over > 0) {
      base.x += (dx / d) * over;
      base.y += (dy / d) * over;
      dx -= (dx / d) * over;
      dy -= (dy / d) * over;
      place();
    }
    const k = clamp((d / ring - DEAD) / (FULL - DEAD));
    me.push = k > 0 ? [(dx / d) * k, (-dy / d) * k] : null;
    run(d > ring * (me.running ? WALK : RUN));
    act.walk(...(me.push ?? [0, 0]));
    show(dx, dy);
  };
  const rest = () => {
    thumb = null;
    run(false);
    if (me.push) act.walk(0, 0);
    me.push = null;
    stick.classList.remove('on');
    stick.style.left = stick.style.top = '';
    knob.style.translate = '';
  };

  // ------------------------------------------------------------ Fingers come and go

  /** The button under a finger, or the one right next to it: thumbs are not needles. */
  const near = (x, y) => {
    let best = null;
    let least = ring * 0.2;
    for (const b of document.querySelectorAll('#touch [data-do], #hud [data-do]')) {
      const r = b.getBoundingClientRect();
      if (!r.width) continue;
      const c = Math.min(r.width, r.height) / 2;
      const d = Math.hypot(Math.max(0, Math.abs(x - r.left - r.width / 2) - r.width / 2 + c), Math.max(0, Math.abs(y - r.top - r.height / 2) - r.height / 2 + c)) - c;
      if (d < least) [best, least] = [b, d];
    }
    return best;
  };
  /** Is this the half of the glass that walks? */
  const walks = (x, y) => (app.settings.hand ? innerWidth - x : x) < innerWidth * 0.44 && y > innerHeight * 0.24;

  me.down = (e) => {
    ring = stick.offsetWidth / 2.4 || 60;
    // The first finger on the glass: whoever is still known from before has left without a word.
    if (e.isPrimary && [...down.values()].some((o) => o.kind === e.pointerType)) me.drop(true);
    const f = { x: e.clientX, y: e.clientY, at: [e.clientX, e.clientY], looks: false, kind: e.pointerType };
    const b = near(f.x, f.y);
    if (b) {
      const id = b.dataset.do;
      if (PAGES.includes(id)) return act.page(id);
      f.el = b;
      f.id = id;
      b.classList.add('tap');
      act.begin(id);
    } else if (!thumb && walks(f.x, f.y)) {
      thumb = f;
      // With the middle right at the edge there would be no room to push towards it.
      base.x = clamp(f.x, ring * 0.8, innerWidth - ring * 0.8);
      base.y = clamp(f.y, ring * 0.8, innerHeight - ring * 0.8);
      stick.classList.add('on');
      place();
      steer(f);
    }
    down.set(e.pointerId, f);
  };
  me.move = (e) => {
    const f = down.get(e.pointerId);
    if (!f) return;
    const dx = e.clientX - f.x;
    const dy = e.clientY - f.y;
    // Two fingers that both look around: closer, or further away.
    const other = f !== thumb && !f.el && [...down.values()].find((o) => o !== f && o !== thumb && o !== asleep && !o.el);
    const was = other && Math.hypot(f.x - other.x, f.y - other.y);
    f.x = e.clientX;
    f.y = e.clientY;
    if (f === thumb) return steer(f);
    // In a cut-in there is nothing to turn, but its finger is still there afterwards.
    if (f === asleep || !me.on) return;
    if (other) {
      const now = Math.hypot(f.x - other.x, f.y - other.y);
      if (was > 20 && now > 20) act.zoom((was / now - 1) * 10);
      return;
    }
    // A thumb on a button is never quite still. Once it has moved for good, it means the view.
    f.looks ||= !f.el || Math.hypot(f.x - f.at[0], f.y - f.at[1]) > ring * 0.2;
    if (f.looks) act.turn(dx, dy);
  };
  me.up = (e) => {
    const f = down.get(e.pointerId);
    if (!f) return;
    down.delete(e.pointerId);
    if (f === thumb) return rest();
    if (f === asleep) asleep = null;
    if (!f.el) return;
    // The same button may be under a second finger.
    if ([...down.values()].some((o) => o.id === f.id)) return;
    f.el.classList.remove('tap');
    act.end(f.id);
  };
  /** Lets go of everything, say because a window has opened. `gone`: and no finger is there any more. */
  me.drop = (gone) => {
    asleep = gone ? null : (thumb ?? asleep);
    // First the stick: a dodge that is let go while walking may mean a sprint, see main.js.
    rest();
    for (const [key, f] of down) {
      if (f === asleep) continue;
      down.delete(key);
      if (!f.el) continue;
      f.el.classList.remove('tap');
      act.end(f.id);
    }
  };

  // ------------------------------------------------------------ Every frame

  const flag = (b, name, on) => {
    b.now ??= {};
    if (b.now[name] !== !!on) b.classList.toggle(name, (b.now[name] = !!on));
  };
  const hide = (b, off) => {
    if (b.hidden !== !!off) b.hidden = !!off;
  };
  /**
   * `on`: is there anything to touch right now? In a cut-in or a talk there is not, but the fingers stay
   * known: like keys, they go on afterwards if they are still down, and let go if they are not.
   */
  me.draw = (h, on, dt) => {
    on &&= touched();
    if (on !== me.on) {
      me.on = on;
      el.classList.toggle('off', !on);
    }
    if (!on) return;
    if (asleep) {
      if (!thumb) {
        thumb = asleep;
        stick.classList.add('on');
        place();
        steer(thumb);
      }
      asleep = null;
    }
    // Whoever has no sword yet has nothing to strike with, and nobody to aim at.
    const bare = h.b === 'wake' || h.b === 'sword';
    const home = h.m === 'walk';
    for (const id of ['jump', 'dodge', 'system', 'map']) hide(by[id], home);
    for (const id of ['attack', 'guard']) hide(by[id], bare);
    hide(by.lock, bare || !(h.near || h.lock));
    flag(by.lock, 'held', h.lock);
    hide(by.console, !h.met);
    hide(use, !h.use);
    if (h.use) {
      const t = `${h.use[2]} ${h.use[3]}`;
      if (use.t !== t) use.lastElementChild.textContent = use.t = t;
    }
    // Walking to the side with one thumb: the view comes along by itself, as long as nobody is after us.
    const looks = [...down.values()].some((f) => f.looks);
    if (me.push && !looks && !h.near && !h.lock) act.drift(me.push[0] * Math.abs(me.push[0]) * dt);
  };
  return me;
}

/** Keeps the picture awake while nobody touches it, say during a scene. */
let awake = null;
export async function stay(on) {
  try {
    if (on && !awake && !document.hidden) {
      awake = await navigator.wakeLock?.request('screen');
      awake?.addEventListener('release', () => (awake = null));
    } else if (!on) await awake?.release();
  } catch {
    // Then it sleeps when it wants to.
  }
}

/**
 * What the keyboard on the screen leaves of the page, for windows in which something is typed: --vvt is
 * where that part begins, --vvh how high it is.
 */
export function eye() {
  const v = window.visualViewport;
  const root = document.documentElement;
  const fit = () => {
    root.style.setProperty('--vvt', `${(v?.offsetTop ?? 0).toFixed(1)}px`);
    root.style.setProperty('--vvh', `${(v?.height ?? innerHeight).toFixed(1)}px`);
    root.classList.toggle('typing', touched() && !!v && v.height * v.scale < innerHeight * 0.8);
  };
  v?.addEventListener('resize', fit);
  v?.addEventListener('scroll', fit);
  addEventListener('resize', fit);
  // Safari pushes the page up for its keyboard and sometimes forgets it there.
  addEventListener('focusout', () => setTimeout(() => touched() && !/^(INPUT|TEXTAREA)$/.test(document.activeElement?.tagName) && scrollTo(0, 0), 60));
  fit();
}

/** Everything the glass can do, for the page about the controls. */
export const lesson = () =>
  `<div class="tips">${[
    ['stick', 'Move', 'The stick comes to your thumb, anywhere on that side. Push past its ring to sprint.'],
    ['drag', 'Look', 'Drag anywhere on the other side. Two fingers bring the view closer or take it back.'],
    ['blade', 'Strike', 'Again and again for a combo of four. Hold it for a heavy blow, tap it in the air to come down sword first.'],
    ['boot', 'Dodge', 'At the last moment, and then strike back at once. Hold it to sprint.'],
    ['shield', 'Guard', 'Hold it. Raised just before a blow lands it is a parry.'],
    ['leap', 'Jump', 'Also over things that glow on the ground.'],
    ['aim', 'Lock on', 'Appears when somebody is after you. Tap it again to let go.'],
    ['hand', 'Talk, take, open', 'The blue button appears when something is close enough, and says what it is.'],
    ['ask', 'Talk to Claude', 'Pick something to ask, or type it in your own words.'],
    ['assist', 'Claude helps at once', 'Heals, shields or shoots, whatever is needed most.'],
    ['think', 'Extended Thinking', 'Time slows down, and weak points show.'],
    ['echo', 'Echoes', 'Binds what is left of a strong enemy, calls it, sends it back.'],
    ['twin', 'Resonance', 'Once you and Claude are in step. A second tap ends it with one blow.'],
    ['potion', 'Drink a Red Draught', 'Heals almost half of you, and takes a moment.'],
  ]
    .map(([pic, name, text]) => `<div class="tip"><span class="keys"><kbd class="g">${icon(pic)}</kbd></span><div><h3>${name}</h3><p>${text}</p></div></div>`)
    .join('')}</div>`;
