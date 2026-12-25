// A counter. Whoever stands behind it stays in the picture, so the panel keeps to the right.
import { icon, esc } from './icons.js';
import { again, feet, make, replay, run } from './parts.js';

const KEEPER = { forge: 'dagna', brew: 'sylwen', mikka: 'mikka' };
const YES = { forge: 'Forge', brew: 'Buy', mikka: 'Buy' };

export function shop(ui, kind) {
  const { app } = ui;
  const el = make('counter', '<div class="wood"><header><h2></h2><b class="purse"><span></span></b></header><p class="said"></p><nav class="subtabs"></nav><div class="goods page"></div><footer></footer></div>');
  const [head, said, nav, goods, foot] = el.firstElementChild.children;
  const purse = head.querySelector('.purse');
  purse.insertAdjacentHTML('afterbegin', icon('coin'));
  let tab = 'buy';
  /** How many of each the player is about to sell. */
  const many = {};
  let s = null;
  const price = (r) => r.cost.map(([k, name, need, have]) => `<span class="${have >= need ? '' : 'no'}">${icon(k)}${k === 'coin' ? `${need} glims` : `${Math.min(have, 999)} / ${need} ${esc(name)}`}</span>`).join('');
  const missing = (r) => {
    const [, name, need, have] = r.cost.find((c) => c[3] < c[2]) ?? [];
    return name === undefined ? '' : `Missing ${need - have} ${esc(name)}`;
  };
  const offer = (r) => `<div class="ware${r.done ? ' owned' : ''}" data-row="${r.id}"><div class="ico">${icon(r.p)}</div><div><h3>${esc(r.t)}${r.own ? `<em>You have ${r.own}</em>` : ''}</h3><p>${esc(r.x)}</p>${r.done ? '' : `<div class="cost">${price(r)}</div>`}</div>
    <div class="do"><button class="btn ${r.ok ? 'main' : 'grey'}" data-buy="${r.id}" ${r.ok ? '' : 'aria-disabled="true"'}>${r.done ? (kind === 'forge' ? 'Finished' : 'Owned') : YES[kind]}</button>${r.ok || r.done ? '' : `<small>${missing(r)}</small>`}</div></div>`;
  const heap = (r) => {
    const n = (many[r.k] = Math.max(1, Math.min(many[r.k] ?? 1, r.n)));
    return `<div class="ware" data-row="${r.k}"><div class="ico">${icon(r.k)}</div><div><h3>${esc(r.t)}<em>\u00d7${r.n}</em></h3><p>${esc(r.note || r.x)}</p><div class="cost"><span>${icon('coin')}${r.pays} glims each</span></div></div>
      <div class="do"><div class="count"><button data-less="${r.k}" aria-label="Fewer">\u2212</button><b>${n}</b><button data-more="${r.k}" aria-label="More">+</button></div><button class="btn main" data-sell="${r.k}">Sell for ${n * r.pays}</button><button class="btn" data-all="${r.k}">Sell all</button></div></div>`;
  };
  const back = (r) => `<div class="ware" data-row="back-${r.k}"><div class="ico">${icon(r.k)}</div><div><h3>${esc(r.t)}<em>\u00d7${r.n}</em></h3><div class="cost"><span class="${s.gold >= r.pays ? '' : 'no'}">${icon('coin')}${r.pays} glims each</span></div></div><div class="do"><button class="btn ${s.gold >= r.pays ? '' : 'grey'}" data-back="${r.k}" ${s.gold >= r.pays ? '' : 'aria-disabled="true"'}>Buy back</button></div></div>`;
  const fill = () => {
    s = ui.ask(`shop ${kind}`);
    head.firstElementChild.textContent = s.t;
    run(purse.lastElementChild, s.gold, (v) => `${v} glims`);
    if (said.now !== s.x) {
      said.textContent = said.now = s.x;
      app.sound.voice.say(s.x, { who: KEEPER[kind] });
      replay(said, 'new');
    }
    nav.hidden = !s.trades;
    if (s.trades) nav.innerHTML = ['buy', 'sell'].map((k) => `<button tabindex="-1" data-tab="${k}" class="${k === tab ? 'sel' : ''}">${k === 'buy' ? 'Buy' : 'Sell'}</button>`).join('');
    goods.innerHTML = tab === 'buy' ? s.rows.map(offer).join('') : `${s.sells.length ? s.sells.map(heap).join('') : '<p class="empty">Nothing here that anybody would pay for. Yet.</p>'}${s.back.length ? `<h4>Buy back</h4>${s.back.map(back).join('')}` : ''}`;
    foot.innerHTML = `${s.trades ? feet(['Q', 'LB', ''], ['E', 'RB', 'Buy or sell'], ['Enter', 'A', 'Choose']) : feet(['Enter', 'A', 'Choose'])}<button class="btn" data-leave>Leave</button>${feet(['Esc', 'B', ''])}`;
  };
  const draw = () => again(el, fill);
  const turn = () => {
    tab = tab === 'buy' ? 'sell' : 'buy';
    goods.scrollTop = 0;
    app.sound.play('pick', 0.5);
    fill();
    ui.first(goods);
  };
  fill();
  el.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (!b) return;
    const d = b.dataset;
    if ('leave' in d) return ui.close();
    if (d.tab) return d.tab !== tab && turn();
    if (b.getAttribute('aria-disabled')) {
      replay(b.closest('.ware'), 'shake');
      return app.sound.play('deny', 0.6);
    }
    const step = d.more ? 1 : d.less ? -1 : 0;
    if (step) {
      const k = d.more ?? d.less;
      const n = s.sells.find((r) => r.k === k).n;
      many[k] = ((many[k] - 1 + step + n) % n) + 1;
      app.sound.play('point', 0.3);
      return draw();
    }
    const row = b.closest('.ware')?.dataset.row;
    if (d.buy) ui.ask(`buy ${d.buy}`);
    else if (d.sell) ui.ask(`sell ${d.sell} ${many[d.sell]}`);
    else if (d.all) ui.ask(`sell ${d.all} ${s.sells.find((r) => r.k === d.all).n}`);
    else if (d.back) ui.ask(`back ${d.back} 1`);
    else return;
    draw();
    const w = goods.querySelector(`[data-row="${row}"]`);
    if (w) replay(w, 'sold');
  });
  return {
    el,
    live: true,
    focus: () => ui.first(goods),
    close: () => {
      app.sound.voice.hush('talk');
      return ui.ask('leave');
    },
    key: (e) => {
      if (!s.trades || !['KeyQ', 'KeyE'].includes(e.code)) return false;
      turn();
      return true;
    },
  };
}
