// Aldovic's console: something is typed, or picked from what is offered, and Aldovic goes to work.
// All of it is played by the game itself; nothing is sent anywhere.
import { icon, spark, esc } from './icons.js';
import { keyed, touched } from './keys.js';
import { feet, make, shut, trim, upper } from './parts.js';

/** The first tab: what fits right now. */
const NOW = 'Now';
const SIGNS = '\u00b7\u2722\u2733\u2736\u273b\u273d\u273b\u2736\u2733\u2722';
/** What was said here last, and what was typed. */
let past = [];
const typed = [];

export function chat(ui) {
  const { app } = ui;
  const open = ui.ask('chat 1');
  if (!open) return null;
  const el = make('console');
  el.innerHTML = `<div class="sheet"><div class="top"><div class="spark">${spark}</div>Aldovic<span></span>${shut}</div><div class="log" aria-live="polite"></div><div class="themes"></div><div class="chips"></div><label class="line"><input autofocus maxlength="220" autocomplete="off" autocapitalize="sentences" enterkeyhint="send" spellcheck="false" aria-label="Say something to Aldovic"><button class="send" aria-label="Send">${icon('send')}</button></label><footer></footer></div>`;
  const [log, tabs, chips, input] = [el.querySelector('.log'), el.querySelector('.themes'), el.querySelector('.chips'), el.querySelector('input')];
  el.querySelector('.top span').textContent = open.fight ? 'The world waits. Mostly.' : '';
  el.querySelector('footer').innerHTML = feet(['Enter', 'A', 'Send'], ['Tab', '', 'Take the first suggestion'], ['Esc', 'B', 'Close']);
  input.placeholder = open.craft ? 'What should it be made of, and what should it do?' : open.ask ? 'Say anything.' : 'Ask, or describe a spell';
  if (open.ask) past = [];
  past.slice(-2).forEach((h) => log.append(h.cloneNode(true)));
  // While the story waits for one certain thing, there is nothing to leaf through.
  const book = open.ask || open.craft ? null : ui.ask('options');
  let all = book;
  let tab = NOW;
  let fresh = open.s;
  const draw = () => {
    const list = all && tab !== NOW ? all[tab] : [...new Set([...fresh, ...(all?.[NOW] ?? [])])];
    chips.innerHTML = list.map((t) => `<button data-say="${esc(t)}">${esc(keyed(t))}</button>`).join('');
    chips.scrollTop = 0;
    tabs.innerHTML = all ? Object.keys(all).map((k) => `<button data-tab="${esc(k)}" class="${k === tab ? 'sel' : ''}">${esc(k)}</button>`).join('') : '';
  };
  /** After an answer: what fits it comes first. The rest may have changed as well. */
  const offer = (list) => {
    fresh = list;
    if (book) all = ui.ask('options') || all;
    tab = NOW;
    draw();
  };
  /** Ready for the next words. On glass that would bring up the keyboard, in front of the answer. */
  const ready = () => touched() || input.focus();
  draw();
  const down = () => (log.scrollTop = log.scrollHeight);
  let at = typed.length;
  let job = null;
  const send = (t) => {
    t = t.trim();
    if (job) job.hurry = true;
    if (!t || job) return;
    typed.push(t);
    at = typed.length;
    input.value = '';
    if (touched()) input.blur();
    chips.innerHTML = '';
    const box = make('entry');
    box.append(make('you', esc(t)));
    log.append(box);
    app.sound.play('next', 0.5);
    const r = ui.ask(`ask ${t}`);
    r.t = keyed(r.t);
    ui.talk.note('hero', app.h.name ?? 'You', t);
    ui.talk.note('aldovic', 'Aldovic', r.t);
    const wait = make('wait', `<b>\u00b7</b>${esc(r.v)}\u2026`);
    if (r.t) box.append(wait);
    down();
    job = { r, box, wait, t: 0, step: 0, chars: 0, hurry: false, think: open.fight ? 0.25 : 0.45 + Math.min(0.6, t.length * 0.012) };
  };
  /** What a new spell looks like, and the key it goes to. */
  const card = (r) => {
    const s = r.spell;
    const c = make('spell', `<div class="ico">${icon(s.f)}</div><h3>${esc(s.n)}</h3><p>${esc(upper(s.x))}.</p><div class="meta"><span>Power ${s.pow}</span><span>Mana ${s.cost}</span><span>Cooldown ${trim(s.cool)} s</span><span class="place">${touched() ? 'Box' : 'Key'} ${[1, 2, 3, 4].map((k) => `<button data-k="${k - 1}" class="${r.slot === k ? 'sel' : ''}">${k}</button>`).join('')}</span></div>`);
    c.dataset.el = s.el;
    c.addEventListener('click', (e) => {
      const b = e.target.closest('[data-k]');
      if (b && ui.ask(`place ${b.dataset.k}`)) c.querySelectorAll('[data-k]').forEach((x) => x.classList.toggle('sel', x === b));
      ready();
    });
    return c;
  };
  const step = (dt) => {
    if (!job) return;
    const j = job;
    j.t += dt * (j.hurry ? 6 : 1);
    if (j.step === 0) {
      j.wait.firstElementChild.textContent = SIGNS[Math.floor(j.t * 11) % SIGNS.length];
      if (!j.r.t || j.t > j.think) {
        j.step = 1;
        j.t = 0;
      }
    } else if (j.step === 1) {
      // The tools, one after another.
      const n = j.tools ?? 0;
      if (n < j.r.c.length && j.t > 0.13 * n) {
        const [k, a] = j.r.c[n];
        j.box.insertBefore(make('tool', `<b>\u23fa</b> <u>${esc(k)}</u>${a ? `(${esc(a)})` : ''}`), j.wait);
        app.sound.play('point', 0.25);
        j.tools = n + 1;
        down();
      } else if (n >= j.r.c.length && j.t > 0.13 * n + 0.08) {
        j.wait.remove();
        j.step = 2;
        j.re = make('re');
        if (j.r.t) {
          j.box.append(j.re);
          app.sound.play('talk_aldovic');
        }
      }
    } else if (j.step === 2) {
      j.chars += dt * (j.hurry ? 600 : 75);
      const k = Math.min(j.r.t.length, Math.floor(j.chars));
      j.re.innerHTML = `${esc(j.r.t.slice(0, k))}<i>${esc(j.r.t.slice(k))}</i>`;
      if (k === j.r.t.length) {
        if (j.r.spell) j.box.append(card(j.r));
        past.push(j.box.cloneNode(true));
        while (past.length > 4) past.shift();
        j.step = 3;
        j.t = 0;
        j.hurry = false;
        offer(j.r.s);
      }
      down();
    } else if (!j.r.close || j.t > (j.r.t ? 0.9 + Math.min(6, Math.max(0, j.r.t.length - 90) * 0.025) : 0)) {
      job = null;
      if (j.r.close) {
        ui.close();
        if (j.r.open === 'settings') ui.show('pause', 'settings');
        else if (j.r.open) ui.show(j.r.open);
      }
    }
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('.chips button');
    const t = e.target.closest('.themes button');
    if (b) send(b.dataset.say);
    else if (t) {
      tab = t.dataset.tab;
      app.sound.play('point', 0.4);
      draw();
      tabs.querySelector('.sel')?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
    }
    else if (e.target.closest('.send')) {
      // The button lies inside the line, whose label would hand the cursor back to the input.
      e.preventDefault();
      send(input.value);
    }
    if (!getSelection()?.toString()) ready();
  });
  return {
    el,
    step,
    live: true,
    writes: true,
    close: () => ui.ask('chat 0'),
    // Whoever looks at the page may type a letter that means something else in the game.
    key: (e) => {
      if (e.code === 'Escape') return false;
      if (e.code === 'Tab') {
        e.preventDefault();
        const c = chips.querySelector('button');
        if (c && !input.value) input.value = c.dataset.say;
      } else if (e.key === 'Enter' || e.code === 'Enter' || e.code === 'NumpadEnter') {
        e.preventDefault();
        if (e.repeat) return true;
        if (!input.value.trim() && !job) ui.close();
        else send(input.value);
      } else if (e.code === 'ArrowUp' || e.code === 'ArrowDown') {
        at = Math.max(0, Math.min(typed.length, at + (e.code === 'ArrowUp' ? -1 : 1)));
        input.value = typed[at] ?? '';
        e.preventDefault();
      } else if (document.activeElement !== input && !e.ctrlKey && !e.metaKey) input.focus();
      return true;
    },
  };
}
export const forget = () => (past = []);
