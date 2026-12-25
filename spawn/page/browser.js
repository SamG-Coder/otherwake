// The rest of what the game's files expect from a browser: sizes, frames, storage, input.
import * as dom from "./dom.js";
import { glass, holds, hovered, active } from "./css.js";
import { show, under, computed, told, keyboard, pushed } from "./boxes.js";
export const { document, window, make, console, performance } = dom;
const { Event_ } = dom;
export { told };
export const Element = dom.Element_, HTMLElement = dom.Element_, HTMLButtonElement = dom.Button_, HTMLInputElement = dom.Input_, HTMLTextAreaElement = dom.Area_, KeyboardEvent = Event_, Event = Event_, CustomEvent = Event_, PointerEvent = Event_;
export const addEventListener = (...a) => window.addEventListener(...a), removeEventListener = (...a) => window.removeEventListener(...a), dispatchEvent = (e) => { const t = /^key/.test(e.type) ? document.activeElement ?? document.body : window; return t.dispatchEvent(e); };
export const getComputedStyle = computed, scrollTo = () => {}, getSelection = () => null;
// Sizes: a changing number leaves a file as a live binding.
export let innerWidth = 1280, innerHeight = 720, devicePixelRatio = 1;
export const visualViewport = undefined;
export const screen = { get width() { return innerWidth; }, get height() { return innerHeight; }, orientation: null };
export const history = { state: null, pushState(s) { this.state = s; } };
export const location = { href: "", search: "", hash: "", hostname: "spawn", reload() {} };
export const matchMedia = (q) => ({ get matches() { return holds(q); }, addEventListener() {}, removeEventListener() {} });
const real = globalThis.navigator;
export const navigator = { maxTouchPoints: 0, platform: "Win32", userAgent: "Spawn", hardwareConcurrency: real?.hardwareConcurrency ?? 4, language: "en", onLine: true, userActivation: { hasBeenActive: true, isActive: true }, getGamepads: () => { try { return real?.getGamepads?.() ?? []; } catch { return []; } }, vibrate: (...a) => { try { return real?.vibrate?.(...a); } catch { return false; } } };
// ------------------------------------------------------------ Storage: a text on the player's own thing, which Spawn keeps
const kept = new Map(); let keeper = null, wrote = false;
export const keeps = (thing, text) => { keeper = thing; if (wrote) return store(); try { for (const [k, v] of Object.entries(JSON.parse(text || "{}"))) kept.set(k, v); } catch { /* nothing kept yet */ } };
const store = () => { if (kept.size) wrote = true; if (keeper) keeper(JSON.stringify(Object.fromEntries(kept))); };
export const localStorage = { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => { kept.set(k, String(v)); store(); }, removeItem: (k) => { if (kept.delete(k)) store(); }, key: (i) => [...kept.keys()][i] ?? null, get length() { return kept.size; }, clear() { kept.clear(); store(); } };
// ------------------------------------------------------------ Frames
let calls = new Map(), nth = 0;
/** A save of the game's files that comes while somebody plays starts the page anew. Then only the newest of its loops goes on. */
const loops = [];
export const requestAnimationFrame = (f) => { nth++; if (f.name === "loop" && f !== loops.at(-1)) { if (loops.includes(f)) return nth; loops.push(f); for (const [k, g] of calls) if (g.name === "loop") calls.delete(k); } calls.set(nth, f); return nth; }, cancelAnimationFrame = (n) => calls.delete(n);
/** The size of the glass, as Spawn says it. */
export function measure(w, h, r, safe, coarse) {
  const s = { left: safe[0], top: safe[1], right: Math.max(0, w - safe[0] - safe[2]), bottom: Math.max(0, h - safe[1] - safe[3]) };
  const other = coarse !== glass.coarse || w !== innerWidth || h !== innerHeight || r !== devicePixelRatio; if (!other && glass.safe && s.top === glass.safe.top && s.left === glass.safe.left && s.right === glass.safe.right && s.bottom === glass.safe.bottom) return;
  innerWidth = glass.w = w; innerHeight = glass.h = h; devicePixelRatio = r; glass.safe = s; glass.coarse = coarse; navigator.maxTouchPoints = coarse ? 5 : 0; dom.news.all = true; window.dispatchEvent(new Event_("resize", { bubbles: false }));
}
export function turn() { const l = calls; calls = new Map(); const now = performance.now(); for (const f of l.values()) try { f(now); } catch (e) { console.error(e); } try { show(); } catch (e) { console.error(e); dom.news.all = true; } }
// ------------------------------------------------------------ Mouse and fingers
const chain = (el) => { const l = []; for (let n = el; n instanceof dom.Element_; n = n.parentNode) l.push(n); return l; };
const same = (set, l) => { if (set.size === l.length && l.every((e) => set.has(e))) return; set.clear(); for (const e of l) set.add(e); dom.news.all = true; };
const pressedOn = new Map(); let mx = 0, my = 0, held = 0, slides = null;
const slide = (el, x) => { const r = el.getBoundingClientRect(), lo = +el.min, hi = +el.max, st = +el.step || 1, k = Math.max(0, Math.min(1, (x - r.left) / (r.width || 1))), v = +(lo + Math.round((k * (hi - lo)) / st) * st).toFixed(4); if (String(v) !== el.value) { el.value = v; el.dispatchEvent(new Event_("input")); } };
function fires(type, el, o) { return el.dispatchEvent(new Event_(type, { isTrusted: true, ...o })); }
export const trace = [];
const who = (el) => `${el?.localName}${el?.id ? '#' + el.id : ''}${el?.className ? '.' + el.className : ''}${el instanceof dom.Button_ ? ' "' + el.textContent.trim().slice(0, 14) + '"' : ''}`;
const note = (t) => { trace.push(t); if (trace.length > 7) trace.shift(); };
function lands(el, o) {
  note(`down ${o.button ?? 0} at ${Math.round(o.clientX)} ${Math.round(o.clientY)} on ${who(el)}`);
  pressedOn.set(o.pointerId, el); const touch = o.pointerType === "touch"; fires("pointerdown", el, o); if (touch) fires("touchstart", el, { ...o }); const on = touch || fires("mousedown", el, o);
  if (o.button === 0) { same(active, chain(el)); const f = el.closest?.("button,input,textarea,[tabindex]"); if (f && !f.disabled) f.focus(); else if (on && !touch) document.activeElement?.blur?.(); if (f instanceof dom.Input_ && f.type === "range") { slides = f; slide(f, o.clientX); } }
}
function lifts(el, o) {
  note(`up ${o.button ?? 0} on ${who(el)}`);
  fires("pointerup", el, o); if (o.pointerType === "touch") fires("touchend", el, { ...o }); else fires("mouseup", el, o); const from = pressedOn.get(o.pointerId); pressedOn.delete(o.pointerId);
  if (o.button === 0) { same(active, []); slides = null; if (from) { const l = new Set(chain(from)); const both = chain(el).find((e) => l.has(e)); if (both && !both.closest?.("[disabled]")) fires("click", both, o); } }
}
const fingers = new Map();
/** What Spawn knows of a finger lacks what a browser adds: a finger presses the first button, and the first one down leads. */
const fingerly = (id, f, first) => ({ pointerType: "touch", pointerId: id, isPrimary: first, button: 0, clientX: f.x, clientY: f.y });
/** Whether a finger has pushed a list along. Then it has pressed nothing. */
const rolled = (f) => f.far > 12 && chain(f.el).some((e) => e.looks?.rolls && document.rolls(e) > e.clientHeight + 1);
/** p: Spawn's pointer. dx, dy: how far the mouse went, also while it is held. */
export function point(p, all, dx, dy) {
  if (document.pointerLockElement) { const el = document.pointerLockElement, o = { clientX: mx, clientY: my, movementX: dx, movementY: dy, buttons: p.buttons }; if (dx || dy) { fires("pointermove", el, o); fires("mousemove", el, o); } mice(p.buttons, el, o); wheel(p.wheel, el, o); return; }
  if (p.touch) {
    const seen = new Set();
    const on = [...all].filter((f) => f.down); if (!on.length && pushed()) on.push({ id: 1, x: p.x, y: p.y });
    for (const f of on) { const id = f.id ?? [...all].indexOf(f) + 2; seen.add(id); const was = fingers.get(id), o = { ...fingerly(id, f, was ? was.first : !fingers.size), buttons: 1 }; if (!was) { const el = under(f.x, f.y) ?? document.body; fingers.set(id, { el, x: f.x, y: f.y, x0: f.x, y0: f.y, far: 0, first: o.isPrimary }); lands(el, o); } else if (was.x !== f.x || was.y !== f.y) { o.movementX = f.x - was.x; o.movementY = f.y - was.y; was.x = f.x; was.y = f.y; was.far = Math.max(was.far, Math.hypot(f.x - was.x0, f.y - was.y0)); o.button = -1; fires("pointermove", was.el, o); if (slides) slide(slides, f.x); } }
    for (const [id, f] of fingers) if (!seen.has(id)) { fingers.delete(id); if (!slides && rolled(f)) pressedOn.delete(id); /* The page may move under a finger that stays: it still lets go of what it touched. */ lifts((f.far <= 12 && f.el.isConnected ? f.el : under(f.x, f.y)) ?? document.body, { ...fingerly(id, f, f.first), buttons: 0 }); }
    return;
  }
  const { x, y } = p, buttons = p.buttons || (pushed() ? 1 : 0), went = x !== mx || y !== my, el = under(x, y) ?? document.body, o = { clientX: x, clientY: y, movementX: x - mx, movementY: y - my, buttons }; mx = x; my = y;
  const was = [...hovered][0]; same(hovered, chain(el));
  if (went) { if (was !== el) fires("pointerover", el, o); fires("pointermove", el, o); fires("mousemove", el, o); if (slides) slide(slides, x); }
  mice(buttons, el, o); wheel(p.wheel, el, o);
}
function mice(buttons, el, o) { for (const [bit, button] of [[1, 0], [2, 2], [4, 1], [8, 3], [16, 4]]) { const is = buttons & bit, was = held & bit; if (is && !was) lands(el, { ...o, button }); else if (!is && was) lifts(el, { ...o, button }); } held = buttons; }
function wheel(w, el, o) { if (w) fires("wheel", el, { ...o, deltaY: w }); }
// ------------------------------------------------------------ Keys
const WORDS = { Space: " ", Minus: "-", Equal: "=", Comma: ",", Period: ".", Slash: "/" };
export const keyOf = (code) => WORDS[code] ?? (/^Key/.test(code) ? code[3].toLowerCase() : /^Digit/.test(code) ? code[5] : code.replace(/(Left|Right)$/, "").replace("NumpadEnter", "Enter"));
/** One key goes down or up. Buttons that have the cursor are pressed by Enter, as in a browser. */
export function key(code, down, repeat = false, told = false) {
  // The text field has told us already: one press is one Escape.
  if (code === "Escape" && down && !told && performance.now() - keyboard.said < 500) return;
  if (code === "Escape") keyboard.freed = performance.now();
  const el = document.activeElement ?? document.body; if (!repeat) note(`${down ? 'key' : 'let go'} ${code} on ${who(el)}`); const e = new Event_(down ? "keydown" : "keyup", { code, key: keyOf(code), repeat, isTrusted: true }), on = el.dispatchEvent(e);
  if (on && down && !repeat && document.activeElement === el && el instanceof dom.Button_ && /^(Enter|NumpadEnter|Space)$/.test(code)) el.click();
}
keyboard.says = (code) => { if (code === "Escape") keyboard.said = performance.now(); key(code, true, false, true); key(code, false, false, true); };
// ------------------------------------------------------------ Holding the mouse
export const mouse = { wants: false, is: false };
document.locks = (el) => { mouse.wants = el; return Promise.resolve(); };
document.frees = () => { mouse.wants = false; };
/** is: whether Spawn holds the mouse right now. */
export function grips(is) { if (is === mouse.is) return; mouse.is = is; document.pointerLockElement = is ? mouse.wants || document.getElementById("view") : null; document.dispatchEvent(new Event_("pointerlockchange", { bubbles: false })); }
window.innerWidth = 0; for (const [k, get] of Object.entries({ innerWidth: () => innerWidth, innerHeight: () => innerHeight, devicePixelRatio: () => devicePixelRatio })) Object.defineProperty(window, k, { get, configurable: true });
Object.assign(window, { document, localStorage, navigator, matchMedia, getComputedStyle, requestAnimationFrame, cancelAnimationFrame, location, history, screen });
