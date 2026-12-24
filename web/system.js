// The System: levels, spells, Echoes, pockets, and everything that was written down on the way.
import { icon, spark, esc } from './icons.js';
import { kbd, keyed, rich, touched } from './keys.js';
import { again, badge, feet, make, shut, stops, trim, upper } from './parts.js';

const PAGES = {
  status: ['Status', status, 'Strength for the blade, Intellect for spells. Aldovic has opinions, if you ask.'],
  spells: ['Spells', spells, 'To get a new spell, press T and describe it to Aldovic.'],
  echoes: ['Echoes', echoes, 'Press F to call the one at the top.'],
  items: ['Items', items, ''],
  notes: ['Field notes', notes, 'Aldovic writes down whatever we meet.'],
  quests: ['Quests', quests, ''],
  parcels: ['Parcels', parcels, 'Returned goods. What growls is cursed, what hums is not.'],
  titles: ['Titles', titles, 'The System hands them out for the strangest reasons.'],
  lines: ['Messages', lines, 'What was said lately, the oldest first.'],
};
/** What the commands call them. */
const ALIAS = { quest: 'quests' };

export function system(ui, tab) {
  const { app } = ui;
  if (tab) ui.tab = ALIAS[tab] ?? tab;
  const el = make('dim', `<div class="glass window system"><header><span>THE SYSTEM</span>${shut}</header><nav class="tabs"></nav><div class="page"></div><footer></footer></div>`);
  const [, nav, page, foot] = el.firstElementChild.children;
  const pick = { note: null, quest: null };
  let s = null;
  const fill = () => {
    s = ui.ask('sheet');
    nav.innerHTML = Object.entries(PAGES)
      .map(([k, p]) => `<button data-tab="${k}" tabindex="-1" class="${k === ui.tab ? 'sel' : ''}">${p[0]}${k === 'status' && s.points ? `<span class="dot">${s.points}</span>` : ''}</button>`)
      .join('');
    const y = page.scrollTop;
    page.innerHTML = PAGES[ui.tab][1](s, pick, ui);
    page.dataset.page = ui.tab;
    page.scrollTop = y;
    foot.innerHTML = `<span>${keyed(PAGES[ui.tab][2])}</span>${feet(['Q', 'LB', ''], ['E', 'RB', 'Page'], ['Enter', 'A', 'Choose'])}<span>${kbd('Tab', 'B')} Close</span>`;
    peek();
  };
  const draw = () => again(page, fill);
  /** What the point under the cursor would change. */
  const peek = () => {
    if (ui.tab !== 'status') return;
    const b = document.activeElement?.closest?.('[data-stat], [data-less]');
    const i = b && page.contains(b) ? +(b.dataset.stat ?? b.dataset.less) : -1;
    const to = i >= 0 && b.dataset.stat && s.points ? s.next[i] : null;
    for (const e of page.querySelectorAll('[data-n]')) {
      const [k, f] = [e.dataset.n, SHOW[e.dataset.n]];
      const up = to && f(to[k]) !== f(s.now[k]);
      e.innerHTML = up ? `${f(s.now[k])} <i>\u2192 ${f(to[k])}</i>` : f(s.now[k]);
      e.classList.toggle('up', !!up);
    }
  };
  const start = () => touched() || (page.querySelector('.list .sel') ?? stops(page)[0])?.focus({ preventScroll: true });
  const turn = (to) => {
    ui.tab = to;
    page.scrollTop = 0;
    fill();
    start();
    if (to === 'lines') page.scrollTop = page.scrollHeight;
  };
  fill();
  el.addEventListener('focusin', peek);
  el.addEventListener('click', (e) => {
    if (e.target === el) return ui.close();
    const b = e.target.closest('button');
    if (!b) return;
    const d = b.dataset;
    if (d.tab) {
      app.sound.play('pick', 0.5);
      return turn(d.tab);
    }
    if (d.stat) ui.ask(`stat ${d.stat}`);
    else if (d.less) ui.ask(`unstat ${d.less}`);
    else if (d.first) ui.ask(`first ${d.first}`);
    else if (d.swap) ui.ask(`swap ${d.swap}`);
    else if (d.note || d.quest) {
      app.sound.play('point', 0.4);
      Object.assign(pick, d.note ? { note: d.note } : { quest: +d.quest });
    } else if (d.map) return ui.show('map');
    else if (d.forget) {
      return ui.show('sure', {
        title: 'Forget this spell?',
        text: `${esc(s.spells[d.forget].n)} will be gone. Aldovic can always build another.`,
        yes: 'Forget it',
        go: () => {
          ui.ask(`forget ${d.forget}`);
          draw();
        },
      });
    } else return;
    draw();
  });
  return {
    el,
    also: ['system'],
    focus: () => {
      start();
      if (ui.tab === 'lines') page.scrollTop = page.scrollHeight;
    },
    close: () => ui.ask('settle'),
    key: (e) => {
      const step = { KeyE: 1, KeyQ: -1 }[e.code];
      if (!step) return false;
      const names = Object.keys(PAGES);
      app.sound.play('pick', 0.5);
      turn(names[(names.indexOf(ui.tab) + step + names.length) % names.length]);
      return true;
    },
  };
}

// ------------------------------------------------------------ The pages

const n = (v) => String(Math.round(v));
const SHOW = { hpm: n, mpm: n, spm: n, atk: n, mag: n, def: n, crit: (v) => `${n(v)}%`, cd: (v) => `${n(v)}%`, think: (v) => `${v.toFixed(1)} s`, tempo: (v) => `${n(v)}%` };
const card = (o) => `<div class="card${o.cls ? ` ${o.cls}` : ''}" ${o.el ? `data-el="${o.el}"` : ''}${o.s ? `data-s="${o.s}"` : ''}><div class="ico">${o.ico}</div><h3>${o.name}</h3>${o.act ? `<div class="act">${o.act}</div>` : ''}<div class="what">${o.text}</div></div>`;

function status(s) {
  const row = (t, i) => `<div class="stat"><b>${t.k}</b><span class="n">${t.n}</span><small>${esc(t.t)}. ${esc(t.x)}</small>
    <span class="give">${s.fresh[i] ? `<button class="plus" data-less="${i}" aria-label="Take a point back from ${esc(t.t)}">\u2212</button>` : ''}<button class="plus" data-stat="${i}" ${s.points ? '' : 'disabled'} aria-label="Raise ${esc(t.t)}">+</button></span></div>`;
  const num = (name, k) => `<span>${name}</span><b data-n="${k}"></b>`;
  const w = s.weapon;
  const spent = s.fresh.reduce((a, b) => a + b, 0);
  return `<div class="me">${badge(s.rank)}<div><h2>${esc(s.name)}</h2><div class="ttl">${esc(s.titles.at(-1) ?? 'No titles yet')}</div>
    <div class="bar"><i class="fill" style="--v:${s.xp / s.need}"></i></div><small>Level ${s.lvl}. ${s.xp} of ${s.need} experience</small></div></div>
    <div class="cols"><div><h4>Attributes${s.points ? `<em>${s.points} to spend</em>` : ''}</h4>${s.stats.map(row).join('')}
    <p class="aside">${spent ? 'Points can be taken back until this window closes.' : s.points ? touched() ? 'Tap + to spend one. It can be taken back until this window closes.' : 'The numbers on the right show what a point would do.' : 'Every level brings three points.'}</p></div>
    <div><h4>Combat stats</h4><div class="nums">${num('Health', 'hpm')}${num('Mana', 'mpm')}${num('Stamina', 'spm')}${num('Attack', 'atk')}${num('Magic', 'mag')}${num('Defence', 'def')}${num('Speed of strikes', 'tempo')}${num('Critical chance', 'crit')}${num('Critical damage', 'cd')}${s.thinking ? num('Long Thought', 'think') : ''}</div>
    <h4>Weapon</h4>${card({ ico: icon(w.k), name: `${esc(w.t)}${w.plus ? ` +${w.plus}` : ''}`, text: `<p>${esc(w.x)}</p>` })}</div></div>`;
}

function spells(s) {
  return s.spells
    .map((x, i) => {
      if (!x) return card({ cls: 'none', ico: kbd(i + 1), name: 'Empty', text: '<p>\u201cThree spears of ice that go through everything\u201d would fit.</p>' });
      const act = `${i ? `<button class="btn" data-swap="${i} ${i - 1}" aria-label="Move up">\u25b2</button>` : ''}${i < 3 ? `<button class="btn" data-swap="${i} ${i + 1}" aria-label="Move down">\u25bc</button>` : ''}<button class="btn" data-forget="${i}">Forget</button>`;
      return card({ el: x.el, ico: icon(x.f), name: `${kbd(i + 1)}${esc(x.n)}`, act, text: `<p>${esc(upper(x.x))}.</p><p class="meta"><span>Power ${x.pow}</span><span>Mana ${x.cost}</span><span>Cooldown ${trim(x.cool)} s</span></p>` });
    })
    .join('');
}

function echoes(s) {
  if (!s.echoes.length) return `<p class="empty">${s.binding ? rich('Nobody yet. When something strong falls, stand by what is left of it and press F.') : 'This page is blank. The System says it will not be for long.'}</p>`;
  return `<h4>Echoes active at once<em>${s.window}</em></h4>${s.echoes
    .map((e, i) => card({ el: 'shade', ico: icon(e.k), name: esc(e.t), act: i ? `<button class="btn" data-first="${i}">Call first</button>` : '<span class="tag">Comes first</span>', text: `<p>Rank ${e.rank}, level ${e.n}. Remembered by Aldovic.</p>` }))
    .join('')}`;
}

function items(s) {
  const bag = s.bag.map((b) => card({ ico: icon(b.k), name: `${esc(b.t)}<em>\u00d7${b.n}</em>`, text: `<p>${esc(b.x)}</p>` })).join('');
  const worn = s.trinkets.map((b) => card({ ico: icon(b.k), name: esc(b.t), text: `<p>${esc(b.x)}</p>` })).join('');
  return `<h4>Purse</h4>${card({ ico: icon('coin'), name: `${s.gold} glims`, text: '<p>Small coins that glow a little when nobody counts them.</p>' })}
    <h4>In the bag</h4>${bag ? `<div class="grid">${bag}</div>` : '<p class="empty">Nothing in the pockets but your hands.</p>'}${worn ? `<h4>Worn</h4><div class="grid">${worn}</div>` : ''}`;
}

function notes(s, pick) {
  if (!s.notes.length) return '<div class="book one"><p class="by">A clean page. I sharpened a pencil for this.</p></div>';
  const x = s.notes.find((x) => x.k === pick.note) ?? s.notes[0];
  const sure = Math.round(x.known * 100);
  const tags = [x.weak && `Weak to ${x.weak}`, x.tough && `Shrugs off ${x.tough}`, x.kills && `Beaten ${x.kills} ${x.kills === 1 ? 'time' : 'times'}`].filter(Boolean);
  return `<div class="book"><div class="list">${s.notes.map((y) => `<button data-pick data-note="${y.k}" class="${x === y ? 'sel' : ''}">${icon(y.k)}<span>${esc(y.t)}</span><b>${y.rank}</b></button>`).join('')}<p class="by">${s.notes.length} of ${s.creatures} known</p></div>
    <div><h2>${esc(x.t)}</h2><div class="by">Rank ${x.rank}</div><div class="conf"><i style="width:${sure}%"></i></div><p class="by">Confidence: ${sure}%</p><ul>${x.x.map((l) => `<li>${esc(l)}</li>`).join('')}</ul><div class="tags">${tags.map((t) => `<span>${esc(t)}</span>`).join('')}</div></div></div>`;
}

function quests(s, pick) {
  const last = s.quests.findLastIndex((q) => q.known);
  const at = pick.quest !== null && s.quests[pick.quest]?.known ? pick.quest : last;
  const q = s.quests[at];
  const now = at === last && !q.done;
  return `<div class="log2"><div class="list">${s.quests.map((x, i) => `<button data-pick data-quest="${i}" ${x.known ? '' : 'disabled'} class="${i === at ? 'sel' : ''} ${x.done ? 'done' : ''}"><i>${x.done ? icon('tick') : x.known ? icon('goal') : i + 1}</i>${x.known ? esc(x.t) : 'Not yet'}</button>`).join('')}</div>
    <div class="one"><h2>${esc(q.t)}</h2><div class="quote">${spark}<p>${esc(q.x)}</p></div>
    <h4>${now ? 'What to do' : 'What was done'}</h4><ul class="steps">${q.steps.map((t) => `<li class="${t.done ? 'done' : 'now'}">${icon(t.done ? 'tick' : 'goal')}<span>${rich(t.t)}</span></li>`).join('')}</ul>
    ${now ? '<button class="btn" data-map="1">Show on map</button>' : ''}</div></div>`;
}

/** What was in them, and first of all what has not worn off yet. */
function parcels(s, pick, ui) {
  if (!s.lots.length) return '<p class="empty">Nothing signed for yet. They come down outside the village, and they are hard to miss.</p>';
  const on = new Map((ui.app.h.fate ?? []).map((a) => [a.k, a]));
  const one = (l) => {
    const a = on.get(l.k);
    const how = a?.of > 1 ? ` ${a.n} of ${a.of}` : '';
    const now = a ? '<em>Now</em>' : l.broke ? '<em>Broken</em>' : '';
    const text = `<p>${esc(l.what)}${l.but ? ` ${esc(l.but)}` : ''}</p>${l.out ? `<p class="out"><b>${l.s === 'curse' ? 'Way out' : 'What to do'}</b>${esc(l.out)}.${how}</p>` : ''}<p class="why"><b>Returned</b>${esc(l.why)}</p>`;
    return card({ s: l.s, ico: icon(`lot-${l.k}`), name: `${esc(l.t)}${now}`, text });
  };
  const part = (title, list) => (list.length ? `<h4>${title}</h4><div class="grid">${list.map(one).join('')}</div>` : '');
  const rest = (sort) => s.lots.filter((l) => l.s === sort && !on.has(l.k));
  return `<p class="empty">Opened ${s.opened}. Curses broken ${s.broken}. ${s.lots.length} of ${s.lotn} things the Desk has had back.</p>${part('Right now', s.lots.filter((l) => on.has(l.k)))}${part('Curses', rest('curse'))}${part('Gifts', rest('gift'))}${part('Events', rest('event'))}`;
}

function titles(s) {
  if (!s.titles.length) return '<p class="empty">None yet. The System hands them out for the strangest reasons.</p>';
  return `<div class="grid">${s.titles.map((t, i) => card({ ico: icon('title'), name: esc(t), text: `<p>${esc(s.why[i] ?? '')}</p>` })).join('')}</div>`;
}

function lines(s, pick, ui) {
  const all = ui.talk.lines;
  if (!all.length) return '<p class="empty">Nobody has said anything yet. It will not stay that way.</p>';
  return `<div class="lines">${all.map((l) => `<div class="${l.who === 'aldovic' ? 'aldovic' : l.who === 'hero' ? 'hero' : ''}"><b>${esc(l.name)}</b><p>${esc(keyed(l.text))}</p></div>`).join('')}</div>`;
}
