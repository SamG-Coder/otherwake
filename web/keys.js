// Which key does what, what it is called, and how it is drawn. The story and the texts speak of keys
// by the names they have while nobody has changed anything ("press T"); here those names become
// whatever the player really uses, be it other keys, a gamepad or the glass of a phone.
import { esc, icon } from './icons.js';

/** id, what it does, where it is listed, its keys, and the name texts use for it. */
const A = (id, name, group, keys, label) => ({ id, name, group, keys, label });
export const ACTIONS = [
  A('forward', 'Forward', 'Move', ['KeyW', 'ArrowUp'], 'W'),
  A('left', 'Left', 'Move', ['KeyA', 'ArrowLeft'], 'A'),
  A('back', 'Back', 'Move', ['KeyS', 'ArrowDown'], 'S'),
  A('right', 'Right', 'Move', ['KeyD', 'ArrowRight'], 'D'),
  A('jump', 'Jump', 'Move', ['Space', null], 'Space'),
  A('dodge', 'Dodge, hold to sprint', 'Move', ['ShiftLeft', 'KeyC'], 'Shift'),
  A('walk', 'Walk slowly', 'Move', ['KeyZ', null], 'Z'),
  A('use', 'Talk, take, open', 'Move', ['KeyE', null], 'E'),
  A('attack', 'Strike, hold for heavy', 'Fight', ['Mouse0', null], 'LMB'),
  A('guard', 'Guard and parry', 'Fight', ['Mouse2', null], 'RMB'),
  A('lock', 'Lock on', 'Fight', ['KeyX', 'Mouse1'], 'X'),
  A('potion', 'Drink a Red Draught', 'Fight', ['KeyH', null], 'H'),
  A('spell1', 'First spell', 'Fight', ['Digit1', 'Numpad1'], '1'),
  A('spell2', 'Second spell', 'Fight', ['Digit2', 'Numpad2'], '2'),
  A('spell3', 'Third spell', 'Fight', ['Digit3', 'Numpad3'], '3'),
  A('spell4', 'Fourth spell', 'Fight', ['Digit4', 'Numpad4'], '4'),
  A('console', 'Talk to Aldovic', 'Aldovic and menus', ['KeyT', 'Enter'], 'T'),
  A('assist', 'Aldovic helps at once', 'Aldovic and menus', ['KeyQ', null], 'Q'),
  A('focus', 'Long Thought', 'Aldovic and menus', ['KeyR', null], 'R'),
  A('echo', 'Echoes: bind, call', 'Aldovic and menus', ['KeyF', null], 'F'),
  A('resonate', 'Resonance', 'Aldovic and menus', ['KeyV', null], 'V'),
  A('system', 'The System', 'Aldovic and menus', ['Tab', null], 'Tab'),
  A('map', 'Map', 'Aldovic and menus', ['KeyM', null], 'M'),
  A('pause', 'Pause', 'Aldovic and menus', ['Escape', 'KeyP'], 'Esc'),
];
const byId = Object.fromEntries(ACTIONS.map((a) => [a.id, a]));
const byLabel = Object.fromEntries(ACTIONS.map((a) => [a.label, a]));

// ------------------------------------------------------------ What is bound to what

let bound = {};
let lookup = new Map();
const same = (code) => ({ ShiftRight: 'ShiftLeft', ControlRight: 'ControlLeft', NumpadEnter: 'Enter' })[code] ?? code;
const index = () => {
  lookup = new Map();
  for (const a of ACTIONS) for (const c of bound[a.id]) if (c) lookup.set(c, a.id);
};
/** Takes the player's own choices over the usual ones. */
export function useKeys(own) {
  bound = Object.fromEntries(ACTIONS.map((a) => [a.id, [...(Array.isArray(own?.[a.id]) ? own[a.id] : a.keys)].slice(0, 2)]));
  index();
}
useKeys(null);
/** Only what differs from the usual, for keeping. */
export const ownKeys = () => Object.fromEntries(ACTIONS.filter((a) => a.keys.some((k, i) => (k ?? null) !== (bound[a.id][i] ?? null))).map((a) => [a.id, bound[a.id]]));
export const keysOf = (id) => bound[id];
/** What a key does, or nothing. */
export const doing = (code) => lookup.get(same(code));

/** Keys that belong to the browser (Ctrl and W would close the game), or that must always lead out. */
export const barred = (code) => code === 'Escape' || /^(F\d+|Meta.*|OS.*|Control.*|Alt.*|ContextMenu|PrintScreen|Unidentified|)$/.test(code);
/**
 * Gives an action a key. Whoever had it takes the old one in exchange.
 * Returns the action that had to swap, if there was one.
 */
export function bind(id, slot, code) {
  code = code && same(code);
  const old = bound[id][slot] ?? null;
  let other = null;
  if (code) {
    const had = lookup.get(code);
    if (had) {
      const at = bound[had].indexOf(code);
      bound[had][at] = had === id ? null : old;
      if (had !== id) other = byId[had];
    }
  }
  bound[id][slot] = code;
  // The first place is never the empty one.
  for (const a of ACTIONS) if (!bound[a.id][0] && bound[a.id][1]) bound[a.id].reverse();
  index();
  relabel();
  return other;
}

// ------------------------------------------------------------ What they are called

const NAMES = {
  Space: 'Space', Enter: 'Enter', Tab: 'Tab', Escape: 'Esc', Backspace: 'Backspace', Delete: 'Del', Insert: 'Ins', Home: 'Home', End: 'End', PageUp: 'PgUp', PageDown: 'PgDn', CapsLock: 'Caps',
  ShiftLeft: 'Shift', ControlLeft: 'Ctrl', AltLeft: 'Alt', AltRight: 'AltGr',
  ArrowUp: '\u2191', ArrowDown: '\u2193', ArrowLeft: '\u2190', ArrowRight: '\u2192',
  Comma: ',', Period: '.', Slash: '/', Backslash: '\\', Semicolon: ';', Quote: "'", BracketLeft: '[', BracketRight: ']', Minus: '-', Equal: '=', Backquote: '`', IntlBackslash: '<',
  Mouse0: 'Left mouse', Mouse1: 'Middle mouse', Mouse2: 'Right mouse', Mouse3: 'Mouse 4', Mouse4: 'Mouse 5',
};
/** What is printed on this keyboard, where the browser tells. */
let printed = null;
export function nameOf(code) {
  if (!code) return '';
  if (/^Digit\d$/.test(code)) return code[5];
  if (/^Numpad/.test(code)) return `Num ${{ Add: '+', Subtract: '-', Multiply: '*', Divide: '/', Decimal: '.' }[code.slice(6)] ?? code.slice(6)}`;
  const p = /^(Key|Comma|Period|Slash|Semicolon|Quote|Bracket|Minus|Equal|Back(slash|quote)|Intl)/.test(code) && printed?.get?.(code);
  if (p) return p.toUpperCase();
  return NAMES[code] ?? (/^Key/.test(code) ? code[3] : code);
}
try {
  navigator.keyboard
    ?.getLayoutMap?.()
    .then((m) => {
      printed = m;
      relabel();
    })
    .catch(() => {});
} catch {
  // Not in this frame.
}

// ------------------------------------------------------------ The gamepad

const XBOX = { A: 'A', B: 'B', X: 'X', Y: 'Y', LB: 'LB', RB: 'RB', LT: 'LT', RT: 'RT', L3: 'L3', R3: 'R3', LS: 'Left stick', RS: 'Right stick', View: 'View', Menu: 'Menu' };
const SONY = { ...XBOX, A: '\u2715', B: '\u25cb', X: '\u25a1', Y: '\u25b3', LB: 'L1', RB: 'R1', LT: 'L2', RT: 'R2', View: 'Create', Menu: 'Options' };
/** The name of a key in the texts: the button that does the same. */
const TWIN = { W: 'LS', A: 'LS', S: 'LS', D: 'LS', Mouse: 'RS', Space: 'A', Shift: 'B', E: 'X', H: 'Y', Q: 'RB', LMB: 'RT', RMB: 'LT', X: 'R3', V: 'L3', M: 'View', Esc: 'Menu', F: '\u25bc', R: '\u25b6', Tab: '\u25c0', T: '\u25b2' };
const CROSS = { F: 'down on the D-pad', R: 'right on the D-pad', Tab: 'left on the D-pad', T: 'up on the D-pad' };

let on = false;
let names = XBOX;
export const padded = () => on;
export const padNames = () => names;

// ------------------------------------------------------------ The glass

/**
 * A phone or a tablet: its first way in is a finger. With a trackpad on its back an iPad says that it has a
 * mouse, and it always says that it is a Mac. But no Mac has a glass to touch.
 */
export const handheld =
  (navigator.maxTouchPoints > 0 && matchMedia('(pointer: coarse)').matches) ||
  (navigator.maxTouchPoints > 1 && /^(Mac|iP)/.test(navigator.platform)) ||
  /Android/.test(navigator.userAgent) ||
  !!navigator.userAgentData?.mobile;
/** What does the same on the glass: its picture, and its name in a sentence. */
const GLASS = {
  W: ['stick', 'the stick'], A: ['stick', 'the stick'], S: ['stick', 'the stick'], D: ['stick', 'the stick'], Z: ['stick', 'the stick'],
  Mouse: ['drag', 'the view'], Space: ['leap', 'the arrow'], Shift: ['boot', 'the boot'], E: ['hand', 'the blue button'],
  LMB: ['blade', 'the sword'], RMB: ['shield', 'the shield'], X: ['aim', 'the crosshair'], H: ['potion', 'the red flask'],
  T: ['ask', 'the speech bubble'], Q: ['assist', 'my star'], R: ['think', '\u201cThink\u201d'], F: ['echo', 'the ghost'], V: ['twin', 'the two rings'],
  Tab: ['hex', 'the hexagon'], M: ['chart', 'the map'], Esc: ['pause', 'the pause button'],
};
let glass = false;
/** Is the game being played with fingers? */
export const touched = () => glass;
/** Sentences that speak of keys in passing, for people who have none. */
const SAID = [
  [/Left mouse to strike, right to guard,.*Tab for the System\./, 'Left thumb to walk, right thumb to look around. The sword strikes, the shield guards, the boot dodges and sprints, the arrow jumps. Boxes 1 to 4 are your spells, my star is me, \u201cThink\u201d slows time, the ghost is for Echoes and the red flask is for you.'],
  [/Right mouse button to guard\. Press it/, 'The shield is your guard. Tap it'],
  [/Shift to dodge\. Keep holding it and you sprint\./, 'The boot dodges. Keep your thumb on it and you sprint, or push the stick past its ring.'],
  [/^One to four\. They go/, 'The four boxes around the sword. They go'],
  [/^X, or the middle mouse button\. Do it again/, 'The crosshair. Tap it again'],
  [/^H\. It takes/, 'The red flask. It takes'],
  [/^Left mouse button, up to four/, 'The sword, up to four'],
  [/Click for a combo, hold for a heavy blow\. RMB guards, Shift dodges\./, 'Tap the sword for a combo, hold it for a heavy blow. The shield guards, the boot dodges.'],
  [/That's under Esc, Settings: mouse speed,/, "That's under Pause, Settings: how fast the view turns,"],
  [/\bEsc stops all of it/, 'the pause button stops all of it'],
  [/Start there: Tab, then/, 'Start there: the hexagon, then'],
  [/^H drinks a draught, and you have/, 'The red flask is a draught, and you have'],
  [/\bIn a fight, Q: if/, 'In a fight, tap my star: if'],
  [/ with (X|Tab|1)(?=[.,]|$)/g, (_, k) => ({ X: '', Tab: ' with the hexagon', 1: ' with box 1' })[k]],
  [/\bpress 1\b/, 'tap box 1'],
  [/\bWhat does F do\b/, 'What does the ghost do'],
  [/\bF again calls\b/, 'The same ghost calls'],
  [/(^|[.!?] )F (is for Echoes|calls)/g, '$1The ghost $2'],
  [/\bF calls\b/g, 'the ghost calls'],
  [/\bstand by what's left and press it\b/, "stand by what's left and tap it"],
  [/\bH drinks one\b/, 'The red flask is one'],
  [/\bthat's H\b/, "that's the flask"],
  [/\band R makes those longer\b/, 'and thinking makes those longer'],
  [/\bV, whenever you like/, 'The two rings, whenever you like'],
  [/\bone for each of the keys from 1 to 4\b/, 'one for each of the four boxes around the sword'],
  [/\bThe other one can have a key of its own\b/, 'The other one can have a box of its own'],
  [/\b(all four) keys\b/, '$1 boxes'],
  [/\bon one key, and something that drains on another\b/, 'in one box, and something that drains in another'],
  [/\bon a key forever\b/, 'in a box forever'],
  [/\bone key away\b/, 'one tap away'],
  [/\bthe one with the keyboard\b/, 'the one on the other side of the glass'],
  [/\bnext to the Echo key\b/, 'next to the ghost'],
  [/\bon key ([1-4])\b/g, 'in box $1'],
  [/\b([Kk])ey ([1-4])\b/g, (_, k, n) => `${k === 'K' ? 'Box' : 'box'} ${n}`],
];
const glassy = (t) => SAID.reduce((s, [a, b]) => s.replace(a, b), t);
/** Keys are pressed, glass is tapped. */
const tap = (verb) => ({ Press: 'Tap', press: 'tap', Pressing: 'Tapping', pressing: 'tapping' })[verb] ?? verb;

// ------------------------------------------------------------ How they are drawn

const BODY = 'M10 1.500c4.800 0 8 3 8 7.700v7.600c0 4.700-3.200 7.700-8 7.700s-8-3-8-7.700V9.200c0-4.700 3.200-7.700 8-7.700Z';
const MOUSE = (part) => {
  const lit = {
    0: '<path class="f" d="M9.200 1.700v8.300H2.300V8.700c0-4 2.800-6.700 6.900-7Z"/>',
    2: '<path class="f" d="M10.800 1.700v8.300h6.900V8.700c0-4-2.800-6.700-6.900-7Z"/>',
    1: '<rect class="f" x="8" y="4" width="4" height="7" rx="2"/>',
  }[part];
  const way = part === 'move' ? '<path class="w" d="M-2.500 9.500-6 13l3.500 3.500M22.500 9.500 26 13l-3.500 3.500"/>' : '';
  return `<svg class="ms" viewBox="${part === 'move' ? '-7 0 34 26' : '0 0 20 26'}" aria-hidden="true"><path class="b" d="${BODY}"/>${lit ?? ''}<path class="w" d="${BODY}M2 10.200h16M10 1.500v8.700"/>${way}</svg>`;
};
/** What a key of the texts is called right now. */
export function keyName(k) {
  if (glass) return GLASS[k]?.[1] ?? k;
  if (on) {
    if (/^[1-4]$/.test(k)) return `${names.LB} ${names['ABXY'[k - 1]]}`;
    return names[TWIN[k]] ?? TWIN[k] ?? names[k] ?? k;
  }
  const a = byLabel[k];
  return a ? nameOf(bound[a.id][0]) || '\u2013' : k;
}
/** The face of a key cap: letters, a small mouse, or the picture on the glass. */
const face = (k, p) => {
  if (glass) return GLASS[k] ? icon(GLASS[k][0]) : esc(k);
  if (on) return esc(p ? names[p] : keyName(k));
  if (k === 'Mouse') return MOUSE('move');
  const code = byLabel[k] && bound[byLabel[k].id][0];
  return /^Mouse[012]$/.test(code) ? MOUSE(code[5]) : esc(keyName(k));
};
const button = (k, p) => (on ? (p || TWIN[k] || '') : '');
/** A key cap. `p` is the button where it isn't the usual twin. */
export const kbd = (k, p = '') => `<kbd data-k="${k}" data-p="${p}" data-b="${button(k, p)}">${face(k, p)}</kbd>`;
/** A key that does the same in every window, whatever the player has changed, and its button. */
export const fixed = (k, p = '') => `<kbd data-f="${k}" data-p="${p}">${esc(on && p ? names[p] : k)}</kbd>`;
/** The cap of one certain key, whatever it does. */
export const cap = (code) => `<kbd>${/^Mouse[012]$/.test(code) ? MOUSE(code[5]) : esc(nameOf(code))}</kbd>`;

const VERB = /\b([Pp]ress(?:ing)?|[Hh]old) (Tab|Space|Shift|Esc|[EFHMQRTVXZ])\b/g;
/** A sentence, with the keys it mentions. */
export const keyed = (t) =>
  !t
    ? t
    : glass
    ? glassy(t).replace(VERB, (_, verb, k) => `${tap(verb)} ${keyName(k)}`)
    : t
        .replace(VERB, (_, verb, k) => `${verb} ${(on && CROSS[k]) || keyName(k)}`)
        .replace(/\bRMB\b|\b[Rr]ight mouse(?: button)?/g, (x) => (on ? names.LT : x === 'RMB' ? 'Right mouse' : byLabel.RMB && bound.guard[0] === 'Mouse2' ? x : keyName('RMB')))
        .replace(/\bLMB\b|\b[Ll]eft mouse(?: button)?/g, (x) => (on ? names.RT : x === 'LMB' ? 'Left mouse' : bound.attack[0] === 'Mouse0' ? x : keyName('LMB')))
        .replace(/\bShift dodges\b/g, () => `${keyName('Shift')} dodges`)
        .replace(/\bF again\b/g, () => (on ? 'The same button' : `${keyName('F')} again`));
/** The same as a piece of the page, with the keys drawn. */
export const rich = (t) => esc(glass ? glassy(t ?? '') : (t ?? '')).replace(VERB, (_, verb, k) => `${glass ? tap(verb) : verb} ${kbd(k)}`);

export function relabel() {
  for (const el of document.querySelectorAll('kbd[data-k]')) {
    const { k, p } = el.dataset;
    el.dataset.b = button(k, p);
    el.innerHTML = face(k, p);
  }
  for (const el of document.querySelectorAll('kbd[data-f]')) el.textContent = on && el.dataset.p ? names[el.dataset.p] : el.dataset.f;
  for (const f of listeners) f();
}
const listeners = [];
/** Told whenever keys have other names. */
export const onNames = (f) => listeners.push(f);

/** What was used last: a gamepad, a finger ('touch'), or mouse and keys (nothing). Returns whether that is news. */
export function device(by) {
  const finger = by === 'touch';
  const pad = finger ? null : by;
  if (glass === finger && on === !!pad) return false;
  glass = finger;
  on = !!pad;
  if (pad) names = /054c|dualsense|dualshock|playstation/i.test(pad.id ?? '') ? SONY : XBOX;
  document.body.classList.toggle('pad', on);
  document.documentElement.classList.toggle('touch', glass);
  relabel();
  return true;
}
