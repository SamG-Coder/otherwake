// The gamepad: what its buttons do in menus, how it shakes, and a picture of it with everything written
// on. Works with pads the browser knows as "standard" (Xbox, PlayStation and most others).
import { padNames, touched } from './keys.js';
import { esc } from './icons.js';

const held = new Map();
let rest = [];
/**
 * Buttons that went down and up since the last frame. In a menu the stick counts as the D-pad, and both repeat.
 * `used` says whether somebody did something: a stick that hangs to one side does not count.
 */
export function buttons(p, dt, menu) {
  const now = new Set(p.buttons.map((b, i) => (b.value > 0.4 ? i : -1)).filter((i) => i >= 0));
  const [x = 0, y = 0] = p.axes;
  if (menu && Math.max(Math.abs(x), Math.abs(y)) > 0.6) now.add(Math.abs(y) >= Math.abs(x) ? (y < 0 ? 12 : 13) : x < 0 ? 14 : 15);
  const fresh = [];
  for (const i of now) {
    const t = held.get(i);
    if (t === undefined || (menu && i >= 12 && t <= dt)) fresh.push(i);
    held.set(i, t === undefined ? 0.42 : t <= dt ? 0.09 : t - dt);
  }
  const gone = [...held.keys()].filter((i) => !now.has(i));
  gone.forEach((i) => held.delete(i));
  const used = fresh.length > 0 || p.axes.some((a, i) => Math.abs(a) > 0.4 && Math.abs(a - (rest[i] ?? a)) > 0.02);
  rest = [...p.axes];
  return { now, fresh, gone, used };
}

/** One button in a screen. `press` plays a key, `top` is the element of the screen in front. */
export function steer(i, top, press) {
  const el = document.activeElement;
  const mine = top?.contains(el);
  const chat = top?.classList.contains('console');
  if (i === 0) {
    const name = mine && el.closest('.name');
    if (name) name.querySelector('button').click();
    else if (mine && el instanceof HTMLButtonElement) el.click();
    else if (chat) top.querySelector('.chips button')?.click();
    else press('Enter');
  } else if (i === 1 || i === 9) press('Escape', i);
  else if (i === 8) press('KeyM');
  else if (i === 4) press('KeyQ');
  else if (i === 5) press('KeyE');
  else if (i >= 12 && chat) {
    // Nobody types with a gamepad, but there are always a few good things to ask.
    const all = [...top.querySelectorAll('button')].filter((b) => b.offsetParent);
    const at = all.indexOf(el);
    const step = i === 13 || i === 15 ? 1 : -1;
    (at < 0 ? top.querySelector('.chips button') : all[(at + step + all.length) % all.length])?.focus();
  } else if (i >= 12) press(['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'][i - 12]);
}

/** The right stick turns pages. */
export function scroll(v, top, dt) {
  if (!top || Math.abs(v) < 0.2) return;
  const box = [top, ...top.querySelectorAll('.page, .rows, .log')].find((e) => e.scrollHeight > e.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(e).overflowY));
  if (box) box.scrollTop += v * 900 * dt;
}

let shaken = 0;
/** `v`: how much the picture trembles, 0 to 1. The pad joins in when that jumps up, or without one the phone. */
export function rumble(pad, v) {
  const up = v - shaken;
  shaken = v;
  if (up < 0.09) return;
  const k = Math.min(1, v);
  // A phone knows only on and off, so a heavy blow is a longer one.
  if (!pad) return void (touched() && navigator.userActivation?.hasBeenActive !== false && navigator.vibrate?.(Math.round(12 + 60 * k * k)));
  if (!pad.vibrationActuator?.playEffect) return;
  try {
    pad.vibrationActuator.playEffect('dual-rumble', { duration: 70 + 210 * k, strongMagnitude: k * k, weakMagnitude: Math.min(1, 0.25 + 0.6 * k) })?.catch?.(() => {});
  } catch {
    // Not every pad can.
  }
}

/** A drawing of the pad, with lines from its parts to what they do. */
export function gamepad() {
  const n = padNames();
  // Where the line of a group ends on the drawing, and its buttons with their words.
  const L = [
    [[222, 92], [n.LT, 'Guard and parry']],
    [[208, 132], [`${n.LB} + ${n.A} ${n.B} ${n.X} ${n.Y}`, 'Your four spells']],
    [[212, 206], [n.LS, 'Move'], [`${n.L3}, stick pressed`, 'Resonance']],
    [[304, 278], ['\u25b2', 'Talk to Claude'], ['\u25c0', 'The System'], ['\u25b6', 'Extended Thinking'], ['\u25bc', 'Echoes: bind, call']],
  ];
  const R = [
    [[678, 92], [n.RT, 'Strike, hold for heavy']],
    [[692, 132], [n.RB, 'Claude helps at once']],
    [[722, 206], [n.Y, 'Drink a Red Draught'], [n.B, 'Dodge, hold to sprint'], [n.A, 'Jump'], [n.X, 'Talk, take, open']],
    [[592, 300], [n.RS, 'Look'], [`${n.R3}, stick pressed`, 'Lock on']],
  ];
  const place = ([x, y]) => [540 + (x - 450) * 0.86, 318 + (y - 280) * 0.86];
  const side = (groups, right) => {
    const [text, bar, way, end] = right ? [834, 820, 806, 'start'] : [246, 260, 274, 'end'];
    let row = 0;
    return groups
      .map(([to, ...all]) => {
        const top = 34 + row * 76;
        row += all.length;
        const low = top + (all.length - 1) * 76;
        const [x, y] = place(to);
        const words = all.map(([k, t], i) => `<text x="${text}" y="${top + i * 76}" text-anchor="${end}"><tspan class="k">${esc(k)}</tspan></text><text x="${text}" y="${top + i * 76 + 25}" text-anchor="${end}">${esc(t)}</text>`).join('');
        const mid = (top + low) / 2 + 3;
        return `<path class="r" d="M${bar} ${top - 14}V${low + 28}M${bar} ${mid}H${way}L${x} ${y}"/><circle class="d" cx="${x}" cy="${y}" r="4"/>${words}`;
      })
      .join('');
  };
  const round = (x, y, t) => `<circle class="b" cx="${x}" cy="${y}" r="16"/><text class="m" x="${x}" y="${y + 7}" text-anchor="middle">${esc(t)}</text>`;
  const small = (x, name, what) => `<text x="${x}" y="206" text-anchor="middle"><tspan class="k">${esc(name)}</tspan></text><path class="r" d="M${x} 214V236"/><text x="${x}" y="280" text-anchor="middle">${what}</text>`;
  return `<svg class="gamepad" viewBox="0 0 1080 620" role="img" aria-label="What the buttons of a gamepad do">
    <g transform="translate(540 318) scale(.86) translate(-450 -280)">
      <path class="s" d="M236 112c4-26 22-40 52-40 26 0 40 10 44 28M664 112c-4-26-22-40-52-40-26 0-40 10-44 28"/>
      <path class="p" d="M330 112c-60-14-116 2-132 46-26 70-52 168-46 226 4 36 34 48 58 26 30-28 50-66 92-74h296c42 8 62 46 92 74 24 22 54 10 58-26 6-58-20-156-46-226-16-44-72-60-132-46-20 10-46 12-120 12s-100-2-120-12Z"/>
      <circle class="b" cx="246" cy="206" r="36"/><circle class="t" cx="246" cy="206" r="23"/>
      <circle class="b" cx="560" cy="288" r="36"/><circle class="t" cx="560" cy="288" r="23"/>
      <path class="b" d="M310 256h24v20h20v24h-20v20h-24v-20h-20v-24h20Z"/>
      ${round(672, 170, n.Y)}${round(708, 206, n.B)}${round(672, 242, n.A)}${round(636, 206, n.X)}
      <rect class="b" x="386" y="188" width="34" height="18" rx="9"/><rect class="b" x="480" y="188" width="34" height="18" rx="9"/>
    </g>
    ${small(499.500, n.View, 'Map')}${small(580.500, n.Menu, 'Pause')}${side(L, false)}${side(R, true)}</svg>`;
}
