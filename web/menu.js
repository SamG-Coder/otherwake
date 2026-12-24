// The title, the pause menu with its settings and keys, and the shelf with the saves.
import { icon, esc } from './icons.js';
import { ACTIONS, barred, bind, cap, handheld, keysOf, padded, relabel, touched, useKeys } from './keys.js';
import { DEFAULTS, OPTIONS, rows, says, thing } from './options.js';
import { ago, lasted, pack, unpack } from './saves.js';
import { gamepad } from './pad.js';
import { lesson } from './touch.js';
import { logo } from './logo.js';
import { badge, feet, make, shut } from './parts.js';

export const VERSION = '1.2';

/** The level and what goes with it: the same letters as in the core. */
const rankOf = (lvl) => (lvl < 5 ? 'E' : lvl < 9 ? 'D' : lvl < 13 ? 'C' : lvl < 18 ? 'B' : lvl < 25 ? 'A' : 'S');

// ------------------------------------------------------------ Title

export function title(ui) {
  const { app } = ui;
  const last = app.saves.latest();
  const save = app.saves.get(last);
  const many = app.saves.all().filter(Boolean).length;
  const el = make('title');
  el.innerHTML = `<div class="in"><h1 aria-label="Otherwake">${logo()}</h1>
    <p class="sub">I Was Reincarnated in Another World<br>and My Only Cheat Skill Is Aldovic</p>
    <div class="menu">
      ${save ? `<button data-do="continue">Continue<small>${esc(save.name ?? 'Traveller')}, level ${save.lvl ?? 1}${save.quest ? `. ${esc(save.quest)}` : ''}</small></button>` : ''}
      <button data-do="new">New story</button>
      ${many ? '<button data-do="load">Load</button>' : ''}
      <button data-do="settings">Settings</button>
      <button data-do="controls">Controls</button>
      <button data-do="credits">Credits</button>
    </div></div>
    <div class="foot"><span>${handheld ? 'Best with sound.' : 'Best with sound, and at home with a gamepad.'} Aldovic is a character in this story: nothing you type leaves your ${thing}.</span><span>Version ${VERSION}</span></div>`;
  const go = {
    continue: () => app.resume(last),
    new: () => {
      const free = app.saves.free();
      if (free >= 0) app.begin(free);
      else ui.show('saves', 'new');
    },
    load: () => ui.show('saves', 'load'),
    settings: () => ui.show('pause', 'settings'),
    controls: () => ui.show('pause', 'controls'),
    credits: () => ui.show('credits'),
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('[data-do]');
    if (!b) return;
    app.sound.play('pick');
    go[b.dataset.do]();
  });
  return { el, stay: true };
}

/** Asks before something is lost. */
export function sure(ui, { title, text, yes, go }) {
  const el = make('dim', `<div class="glass askbox"><h3>${title}</h3><p>${text}</p><div class="btns"><button class="btn" data-no autofocus>Cancel</button><button class="btn main" data-yes>${yes}</button></div></div>`);
  el.querySelector('[data-no]').onclick = () => ui.close();
  el.querySelector('[data-yes]').onclick = () => {
    ui.close();
    go();
  };
  return { el, over: true };
}

// ------------------------------------------------------------ Saves

export function saves(ui, mode) {
  const { app } = ui;
  const el = make('dim solid', '<div class="glass saves"><header></header><div class="shelf"></div><footer></footer></div>');
  const [head, box, foot] = el.firstElementChild.children;
  const begin = mode === 'new';
  head.innerHTML = `<span>${begin ? 'Where should the new story go?' : 'Your stories'}</span>${shut}`;
  const draw = () => {
    box.innerHTML = app.saves
      .all()
      .map((s, i) =>
        s
          ? `<div class="save"><div class="top">${badge(rankOf(s.lvl))}<div><h3>${esc(s.name ?? 'Traveller')}</h3><p>Level ${s.lvl}</p></div></div>
              <p class="where">${esc(s.at || 'Somewhere in the valley')}</p><p class="quest">${esc(s.quest || '')}</p><p class="when">${s.secs ? `Played ${lasted(s.secs)}` : ''}<br>${s.when ? esc(ago(s.when)) : ''}</p>
              <button class="btn main" data-go="${i}">${begin ? 'Replace this one' : 'Go on'}</button><div class="more"><button class="btn" data-copy="${i}">Copy code</button><button class="btn" data-drop="${i}">Delete</button></div></div>`
          : `<div class="save empty"><div class="hole">${icon('note')}</div><h3>Empty</h3><p class="where">A story could go here.</p>
              ${begin ? `<button class="btn main" data-go="${i}">Start here</button>` : ''}<div class="more"><button class="btn" data-paste="${i}">Paste code</button></div></div>`
      )
      .join('');
    foot.innerHTML = `<span>A save code is the whole story as text. Keep it anywhere, paste it into any browser.</span>${feet(['Enter', 'A', 'Choose'], ['Esc', 'B', 'Back'])}`;
  };
  draw();
  el.addEventListener('click', (e) => {
    const d = e.target.closest('button')?.dataset;
    if (!d) return;
    app.sound.play('pick', 0.6);
    if (d.go) {
      const i = +d.go;
      const s = app.saves.get(i);
      if (!begin) return app.resume(i);
      if (!s) return app.begin(i);
      ui.show('sure', { title: 'Replace this story?', text: `${esc(s.name ?? 'Traveller')}, level ${s.lvl}, will be gone as soon as the new story is saved for the first time.`, yes: 'Replace it', go: () => app.begin(i) });
    } else if (d.copy) ui.show('code', { save: app.saves.get(+d.copy) });
    else if (d.paste) ui.show('code', { done: (s) => (app.saves.put(s.text, { ...s.more, when: Date.now() }, +d.paste), draw()) });
    else if (d.drop) {
      const s = app.saves.get(+d.drop);
      ui.show('sure', { title: 'Delete this story?', text: `${esc(s.name ?? 'Traveller')}, level ${s.lvl}. There is no way back, unless you have copied its code.`, yes: 'Delete it', go: () => (app.saves.drop(+d.drop), draw()) });
    }
  });
  return { el };
}

/** A save as text: to take along, or to bring in. */
export function code(ui, { save, done }) {
  const out = !!save;
  const el = make('dim', `<div class="glass askbox codebox"><h3>${out ? 'Save code' : 'Paste a save code'}</h3><p>${out ? `${esc(save.name ?? 'Traveller')}, level ${save.lvl}. Copy it and keep it somewhere safe.` : 'It begins with OTHERWAKE.'}</p><textarea spellcheck="false" autofocus ${out ? 'readonly' : ''}></textarea><p class="word"></p><div class="btns"><button class="btn" data-no>${out ? 'Close' : 'Cancel'}</button><button class="btn main" data-yes>${out ? 'Copy' : 'Load it'}</button></div></div>`);
  const area = el.querySelector('textarea');
  const word = el.querySelector('.word');
  if (out) area.value = pack(save);
  el.querySelector('[data-no]').onclick = () => ui.close();
  el.querySelector('[data-yes]').onclick = async () => {
    if (out) {
      area.select();
      let ok = false;
      try {
        await navigator.clipboard.writeText(area.value);
        ok = true;
      } catch {
        ok = document.execCommand?.('copy');
      }
      word.textContent = ok ? 'Copied.' : `The browser would not copy it. It is selected: press ${/Mac/.test(navigator.platform) ? '\u2318' : 'Ctrl+'}C.`;
      return ui.app.sound.play(ok ? 'coin' : 'deny');
    }
    const s = unpack(area.value.trim());
    if (!s) {
      word.textContent = 'That is not a save code, or a piece of it is missing.';
      return ui.app.sound.play('deny');
    }
    ui.close();
    ui.app.sound.play('waystone');
    done(s);
  };
  return { el, over: true, writes: true };
}

// ------------------------------------------------------------ Pause

/** The three ways to play. */
const SHEETS = [['keys', 'Keyboard and mouse'], ['pad', 'Gamepad'], ['glass', 'Touch']];

export function pause(ui, part) {
  const { app } = ui;
  const alone = !!part;
  const el = make('dim blur', '<div class="glass pausebox"><header></header><nav class="menu"></nav><div class="page"></div><footer></footer></div>');
  const [head, nav, page, foot] = el.firstElementChild.children;
  let tab = Object.keys(OPTIONS)[0];
  let keys = touched() ? 'glass' : padded() ? 'pad' : 'keys';
  let listen = null;
  const names = { settings: 'Settings', controls: 'Controls', hints: 'Hints' };

  const summary = () => {
    if (app.h.past) return '<div class="sum"><h2>Tuesday</h2><p>It is raining. Nothing much is going to happen tonight.</p><p class="by">The story saves itself, but only once there is one.</p></div>';
    const s = ui.ask('sheet');
    const save = app.saves.get(app.saves.slot);
    return `<div class="sum"><div class="me">${badge(s.rank)}<div><h2>${esc(s.name)}</h2><p>Level ${s.lvl}</p></div></div>
      <dl><dt>Place</dt><dd>${esc(s.place)}</dd><dt>Quest</dt><dd>${esc(s.quest)}<small>${esc(s.task)}</small></dd><dt>Played</dt><dd>${lasted(app.secs)}</dd><dt>Last save</dt><dd>${save ? esc(ago(save.when)) : 'not yet'}</dd></dl>
      <p class="by">The story saves itself: after every quest, at every waystone, and when you leave.</p></div>`;
  };

  /** What a setting does. The screen cannot always be filled. */
  const what = (o) => (o.key === 'full' && !document.fullscreenEnabled ? (handheld ? 'This browser has no such mode. From the home screen, the game has the whole screen to itself.' : 'This page may not fill the screen. F11 may help.') : says(o, app.settings[o.key]));
  const row = (o) => {
    const v = o.key === 'full' ? +!!document.fullscreenElement : app.settings[o.key];
    const off = o.key === 'full' && !document.fullscreenEnabled;
    const how = o.choices
      ? `<div class="seg">${o.choices.map((n, i) => `<button tabindex="-1" data-v="${i}" class="${+v === i ? 'sel' : ''}" ${off ? 'disabled' : ''}>${n}</button>`).join('')}</div>`
      : `<input type="range" tabindex="-1" min="${o.min}" max="${o.max}" step="${o.step}" value="${v}" style="--p:${(v - o.min) / (o.max - o.min)}" aria-label="${o.name}"><output>${o.show(v)}</output>`;
    return `<div class="set ${o.choices ? '' : 'slide'}" tabindex="0" role="group" aria-label="${o.name}" data-key="${o.key}"><span>${o.name}<small>${what(o)}</small></span>${how}</div>`;
  };
  const settings = () => `<div class="subtabs">${Object.keys(OPTIONS).map((k) => `<button tabindex="-1" data-tab="${k}" class="${k === tab ? 'sel' : ''}">${k}</button>`).join('')}</div><div class="rows">${rows(tab).map(row).join('')}</div><button class="btn reset" data-reset>Reset ${tab === 'Accessibility' ? 'these' : tab.toLowerCase()} to defaults</button>`;

  const controls = () => {
    const tabs = `<div class="subtabs">${SHEETS.map(([k, n]) => `<button tabindex="-1" data-keys="${k}" class="${k === keys ? 'sel' : ''}">${n}</button>`).join('')}</div>`;
    if (keys === 'pad') return tabs + gamepad();
    if (keys === 'glass') return tabs + lesson();
    const groups = [...new Set(ACTIONS.map((a) => a.group))];
    const line = (a) => {
      const two = keysOf(a.id);
      const fixed = a.id === 'pause';
      return `<div class="bind"><span>${a.name}</span>${[0, 1].map((i) => (fixed && i === 0 ? `<b>${cap('Escape')}</b>` : `<button data-bind="${a.id} ${i}" aria-label="${a.name}, ${i ? 'second' : 'first'} key">${two[i] ? cap(two[i]) : '<i>+</i>'}</button>`)).join('')}</div>`;
    };
    return `${tabs}<div class="binds">${groups.map((g) => `<div><h4>${g}</h4>${ACTIONS.filter((a) => a.group === g).map(line).join('')}</div>`).join('')}</div><p class="word"></p><button class="btn reset" data-reset>Reset keys to defaults</button>`;
  };

  const explain = (r) => {
    const o = r && OPTIONS[tab].find((x) => x.key === r.dataset.key);
    const t = part === 'settings' && o ? what(o) : part === 'controls' && keys === 'keys' ? 'Choose a key, then press the new one. Backspace leaves the place empty.' : '';
    const turn = part === 'settings' || part === 'controls' ? [['Q', 'LB', ''], ['E', 'RB', 'Page']] : [];
    foot.innerHTML = `<span>${t}</span>${feet(...turn, ['Enter', 'A', 'Choose'], ['Esc', 'B', alone || part ? 'Back' : 'Resume'])}`;
  };
  const draw = () => {
    head.innerHTML = `<span>${part ? names[part].toUpperCase() : 'PAUSED'}</span>${shut.replace('data-shut', 'data-do="go"')}`;
    const pages = Object.entries(names).map(([k, n]) => `<button data-do="${k}" class="${k === part ? 'open' : ''}">${n}</button>`).join('');
    nav.innerHTML = alone ? `${pages}<button data-do="go">Back</button>` : `<button data-do="go">Resume</button>${app.h.past ? '<button data-do="skip">Skip the opening</button>' : ''}${pages}<button data-do="quit">${app.h.past ? 'Quit to title' : 'Save and quit to title'}</button>`;
    page.innerHTML = part === 'settings' ? settings() : part === 'controls' ? controls() : part === 'hints' ? `<div class="tips">${app.hints.list()}</div>` : summary();
    page.querySelector('.subtabs .sel')?.scrollIntoView({ block: 'nearest', inline: 'center' });
    explain(null);
  };
  draw();

  const change = (r, v) => {
    const o = OPTIONS[tab].find((x) => x.key === r.dataset.key);
    if (o.choices) {
      const n = o.choices.length;
      v = ((v % n) + n) % n;
      if (o.key === 'full') app.full(!!v);
      else app.set(o.key, v);
      r.querySelectorAll('[data-v]').forEach((b) => b.classList.toggle('sel', +b.dataset.v === v));
    } else {
      v = Math.min(o.max, Math.max(o.min, Math.round(v / o.step) * o.step));
      v = +v.toFixed(3);
      if (v === app.settings[o.key]) return;
      app.set(o.key, v);
      const i = r.querySelector('input');
      i.value = v;
      i.style.setProperty('--p', (v - o.min) / (o.max - o.min));
      r.querySelector('output').textContent = o.show(v);
    }
    r.querySelector('small').textContent = what(o);
    explain(r);
  };
  const flip = (step) => {
    app.sound.play('pick', 0.5);
    if (part === 'settings') {
      const all = Object.keys(OPTIONS);
      tab = all[(all.indexOf(tab) + step + all.length) % all.length];
    } else {
      const all = SHEETS.map(([k]) => k);
      keys = all[(all.indexOf(keys) + step + all.length) % all.length];
    }
    draw();
    ui.first(page);
  };
  /** Waits for the next key and makes it this one. */
  const ask = (b) => {
    const [id, slot] = b.dataset.bind.split(' ');
    listen = (codeOf, e) => {
      e?.preventDefault();
      e?.stopImmediatePropagation();
      if (codeOf !== 'Escape' && codeOf !== 'Backspace' && barred(codeOf)) return void (el.querySelector('.word').textContent = 'The browser keeps that key for itself. Another one, please.');
      removeEventListener('keydown', onKey, true);
      removeEventListener('mousedown', onMouse, true);
      setTimeout(() => (listen = null), 60);
      let other = null;
      if (codeOf !== 'Escape') other = bind(id, +slot, codeOf === 'Backspace' ? null : codeOf);
      app.keepKeys();
      draw();
      el.querySelector(`[data-bind="${id} ${slot}"]`)?.focus();
      el.querySelector('.word').textContent = other ? `That key was \u201c${other.name}\u201d. The two have changed places.` : '';
      app.sound.play(codeOf === 'Escape' ? 'next' : 'pick');
    };
    const onKey = (e) => listen?.(e.code, e);
    // A finger that taps somewhere is no mouse button.
    const onMouse = (e) => listen?.(touched() ? 'Escape' : `Mouse${e.button}`, e);
    b.classList.add('listen');
    b.innerHTML = '<i>Press a key</i>';
    setTimeout(() => {
      addEventListener('keydown', onKey, true);
      addEventListener('mousedown', onMouse, true);
    }, 0);
  };

  el.addEventListener('click', (e) => {
    if (listen) return;
    const b = e.target.closest('button');
    if (!b) return;
    const d = b.dataset;
    if (d.v !== undefined) {
      app.sound.play('pick', 0.6);
      b.closest('.set').focus({ preventScroll: true });
      return change(b.closest('.set'), +d.v);
    }
    app.sound.play('pick', 0.6);
    if (d.do === 'go') ui.close();
    else if (d.do === 'quit') app.leave();
    else if (d.do === 'skip') app.ask(true);
    else if (d.do) {
      part = d.do;
      draw();
      if (part !== 'hints') ui.first(page);
      else if (!touched()) nav.querySelector('[data-do="hints"]').focus();
    } else if (d.tab) {
      tab = d.tab;
      draw();
      ui.first(page);
    } else if (d.keys) {
      keys = d.keys;
      draw();
    } else if (d.bind) ask(b);
    else if ('reset' in d) {
      if (part === 'settings') for (const o of OPTIONS[tab]) o.key in DEFAULTS && app.set(o.key, DEFAULTS[o.key]);
      else {
        useKeys(null);
        relabel();
        app.keepKeys();
      }
      draw();
      el.querySelector('[data-reset]')?.focus();
    }
  });
  el.addEventListener('input', (e) => e.target.type === 'range' && change(e.target.closest('.set'), +e.target.value));
  el.addEventListener('focusin', (e) => {
    if (part === 'settings') explain(e.target.closest('.set'));
  });
  const full = () => part === 'settings' && tab === 'Graphics' && draw();
  document.addEventListener('fullscreenchange', full);
  return {
    el,
    focus: () => (alone && part !== 'hints' ? ui.first(page) : nav.querySelector(alone ? '.open' : 'button')?.focus()),
    close: () => document.removeEventListener('fullscreenchange', full),
    key: (e) => {
      if (listen) return true;
      const r = document.activeElement?.closest?.('.set');
      const step = { ArrowRight: 1, ArrowLeft: -1 }[e.code];
      if (r && (step || ['Enter', 'Space', 'NumpadEnter'].includes(e.code))) {
        e.preventDefault();
        const o = OPTIONS[tab].find((x) => x.key === r.dataset.key);
        const now = o.key === 'full' ? +!!document.fullscreenElement : +app.settings[o.key];
        if (o.choices) {
          app.sound.play('pick', 0.5);
          change(r, now + (step ?? 1));
        } else if (step) change(r, now + step * o.step);
        return true;
      }
      const turn = { KeyQ: -1, KeyE: 1 }[e.code];
      if (turn && (part === 'settings' || part === 'controls')) {
        flip(turn);
        return true;
      }
      // One step back at a time.
      if (e.code === 'Escape' && part && !alone) {
        e.preventDefault();
        app.sound.play('next');
        const was = part;
        part = null;
        draw();
        nav.querySelector(`[data-do="${was}"]`)?.focus();
        return true;
      }
      return false;
    },
  };
}
