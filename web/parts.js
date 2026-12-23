// Small pieces that several screens are made of.
import { esc, icon } from './icons.js';
import { fixed } from './keys.js';

export const $ = (id) => document.getElementById(id);
export const pick = (list) => list[Math.floor(Math.random() * list.length)];
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const make = (cls, html = '') => {
  const el = document.createElement('div');
  el.className = cls;
  el.innerHTML = html;
  return el;
};
export const upper = (t) => t.charAt(0).toUpperCase() + t.slice(1);
export const trim = (n) => String(Math.round(n * 10) / 10);
export const badge = (r) => `<div class="badge" data-rank="${esc(r)}"><b>${esc(r)}</b></div>`;
/** What the keys do in a window, for its last line: [key, button, word]. */
export const feet = (...list) => `<span class="feet">${list.map(([k, p, t]) => (t ? `<span>${fixed(k, p)} ${t}</span>` : `<span class="one">${fixed(k, p)}</span>`)).join('')}</span>`;

/** The way out of a window, for fingers. */
export const shut = `<button class="shut" data-shut tabindex="-1" aria-label="Close">${icon('cross')}</button>`;

/** Everything the cursor can stand on. */
export const STOPS = 'button:not(:disabled):not([tabindex="-1"]), input:not([tabindex="-1"]), textarea, [tabindex="0"]';
export const stops = (el) => [...el.querySelectorAll(STOPS)].filter((e) => e.offsetParent);
/** Draws a page again and leaves the cursor where it was, or close by. */
export function again(el, draw) {
  const now = document.activeElement;
  const at = stops(el).indexOf(now);
  const name = (b) => JSON.stringify(b.dataset);
  const id = at >= 0 && name(now);
  draw();
  if (at < 0) return;
  const all = stops(el);
  (all.find((b) => name(b) === id) ?? all[Math.min(at, all.length - 1)])?.focus({ preventScroll: true });
}

/** A number that runs to its new value. */
export function run(el, to, show = (v) => v) {
  const from = el.now ?? to;
  el.now = to;
  cancelAnimationFrame(el.runs);
  if (from === to) return void (el.textContent = show(to));
  const t0 = performance.now();
  const go = (t) => {
    const k = clamp((t - t0) / 500);
    el.textContent = show(Math.round(from + (to - from) * (1 - (1 - k) ** 3)));
    if (k < 1) el.runs = requestAnimationFrame(go);
  };
  el.runs = requestAnimationFrame(go);
}
/** Plays an element's animation from the start. */
export const replay = (el, name) => {
  el.classList.remove(name);
  void el.offsetWidth;
  el.classList.add(name);
};
