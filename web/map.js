// Aldovic's map of the valley, and the road signs that can be used as doors.
import { icon, esc } from './icons.js';
import { rich, touched } from './keys.js';
import { clamp, feet, make, shut } from './parts.js';

/** The drawing is made once. */
let drawn = null;
function paint(game) {
  if (!drawn) {
    const n = 1280;
    drawn = document.createElement('canvas');
    drawn.width = drawn.height = n;
    drawn.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(game.chart(n)), n, n), 0, 0);
  }
  return drawn;
}

const LEGEND = [['goal', 'goal', 'Where the quest goes'], ['stone on', 'stone', 'Waystone that knows you'], ['stone', 'stone', 'Waystone you have not touched'], ['rift', 'rift2', 'Rift'], ['camp', 'camp', 'Goblins'], ['chest', 'chest', 'Opened chest'], ['parcel', 'parcel', 'Parcel, unopened'], ['person', 'person', 'Somebody from our side']];

export function map(ui) {
  const { app } = ui;
  const m = ui.ask('map');
  const el = make('dim map', `<div class="chart"><div class="paper"><div class="land"></div><div class="zooms"><button tabindex="-1" data-zoom="1.5" aria-label="Closer">${icon('plus')}</button><button tabindex="-1" data-zoom="0.66" aria-label="Further away">${icon('minus')}</button></div></div><aside></aside>${shut}</div>`);
  const [paper, side] = el.firstElementChild.children;
  const land = paper.firstElementChild;
  land.append(paint(app.game));
  const at = (x, z) => [((x - m.x0) / m.side) * 100, ((z - m.z0) / m.side) * 100];
  const pos = (x, z) => {
    const [a, b] = at(x, z);
    return `left:${a.toFixed(2)}%;top:${b.toFixed(2)}%`;
  };
  const pic = { goal: 'goal', rift: 'rift2', camp: 'camp', chest: 'chest', parcel: 'parcel', person: 'person' };
  const free = m.travel;
  let html = '';
  if (m.trail.length > 1) {
    const pts = m.trail.map(([x, z]) => at(x, z).map((v) => v.toFixed(2)).join()).join(' ');
    html += `<svg class="trail" viewBox="0 0 100 100"><polyline points="${pts}"/></svg>`;
  }
  for (const k of m.marks) {
    if (k.k === 'name') html += k.on || k.t !== 'Goblin Camp' ? `<div class="mark name ${k.on ? '' : 'far'}" style="${pos(k.x, k.z + (k.t === 'Lanternrest' ? 70 : 34))}"><span>${k.on ? esc(k.t) : '?'}</span></div>` : '';
    else if (k.k === 'stone') html += `<div class="mark stone ${k.on ? 'on' : ''}" style="${pos(k.x, k.z)}"><button tabindex="-1" data-i="${k.i}" ${k.on && free ? '' : 'disabled'} aria-label="${esc(k.t)}">${icon('stone')}</button><span class="tip">${k.on ? esc(k.t) : 'A stone that does not know you yet'}</span></div>`;
    else html += `<div class="mark ${k.k}" style="${pos(k.x, k.z)}">${icon(pic[k.k])}<span class="tip">${esc(k.t)}</span></div>`;
  }
  html += `<div class="mark me" style="${pos(m.x, m.z)}"><svg viewBox="-12 -12 24 24" style="transform:translate(-50%,-50%) rotate(${(-m.yaw * 180) / Math.PI}deg)"><path d="M0-9 6.500 8 0 4.500-6.500 8Z"/></svg></div>`;
  land.insertAdjacentHTML('beforeend', html);

  const stones = m.marks.filter((k) => k.k === 'stone' && k.on);
  const kinds = new Set(m.marks.map((k) => (k.k === 'stone' && k.on ? 'stone on' : k.k)));
  side.innerHTML = `<h2>${esc(m.t)}</h2><p class="sub">${esc(m.sub)}</p>
    <h4>Quest</h4><p><b>${esc(m.quest)}</b><br>${rich(m.task)}</p>
    <h4>Waystones</h4>${stones.length ? `<div class="stones">${stones.map((k) => `<button data-i="${k.i}" ${free ? '' : 'disabled'}>${icon('stone')}${esc(k.t)}</button>`).join('')}</div>` : '<p class="sub">None that knows you yet. Touch a blue stone.</p>'}
    ${free || !stones.length ? '' : `<p class="sub">${m.inside ? 'No stone answers down here.' : 'No travelling while something wants to eat us.'}</p>`}
    <h4>Signs</h4><div class="legend"><span class="mark2 me2"><svg viewBox="-12 -12 24 24"><path d="M0-9 6.500 8 0 4.500-6.500 8Z"/></svg></span><span>${m.inside ? 'We are underneath this, somewhere' : 'You are here'}</span>${LEGEND.filter((l) => kinds.has(l[0])).map(([c, i, t]) => `<span class="mark2 ${c}">${icon(i)}</span><span>${t}</span>`).join('')}</div>
    <div class="foot"><i>Not to scale. The trees are.</i>${feet(['Q', 'LB', ''], ['E', 'RB', 'Zoom'], ['Enter', 'A', free && stones.length ? 'Travel' : 'Choose'], ['Esc', 'B', 'Close'])}</div>`;

  // Closer, and moved about.
  let z = 1;
  let [cx, cy] = [0.5, 0.5];
  const place = () => {
    const r = 0.5 / z;
    cx = clamp(cx, r, 1 - r);
    cy = clamp(cy, r, 1 - r);
    land.style.width = land.style.height = `${z * 100}%`;
    land.style.left = `${(0.5 - cx * z) * 100}%`;
    land.style.top = `${(0.5 - cy * z) * 100}%`;
    paper.classList.toggle('near', z > 1);
  };
  const zoom = (by, x = 0.5, y = 0.5) => {
    const to = clamp(z * by, 1, 3);
    // What is under the pointer stays there.
    cx += (x - 0.5) * (1 / z - 1 / to);
    cy += (y - 0.5) * (1 / z - 1 / to);
    z = to;
    place();
  };
  paper.addEventListener(
    'wheel',
    (e) => {
      const r = paper.getBoundingClientRect();
      zoom(e.deltaY < 0 ? 1.25 : 0.8, (e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height);
    },
    { passive: true }
  );
  /** Whoever holds the paper: one mouse, or a finger or two. */
  const holds = new Map();
  paper.addEventListener('pointerdown', (e) => e.button === 0 && holds.set(e.pointerId, [e.clientX, e.clientY]));
  el.addEventListener('pointermove', (e) => {
    const was = holds.get(e.pointerId);
    if (!was) return;
    if (!(e.buttons & 1)) return void holds.delete(e.pointerId);
    const now = [e.clientX, e.clientY];
    holds.set(e.pointerId, now);
    const other = [...holds].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      const r = paper.getBoundingClientRect();
      const far = (p) => Math.max(24, Math.hypot(p[0] - other[0], p[1] - other[1]));
      zoom(far(now) / far(was), ((now[0] + other[0]) / 2 - r.left) / r.width, ((now[1] + other[1]) / 2 - r.top) / r.height);
    }
    // Two fingers carry half of it each.
    const w = paper.clientWidth * z * (other ? 2 : 1);
    cx -= (now[0] - was[0]) / w;
    cy -= (now[1] - was[1]) / w;
    place();
  });
  for (const t of ['pointerup', 'pointercancel']) el.addEventListener(t, (e) => holds.delete(e.pointerId));
  place();

  // The stone in the list is the stone on the paper.
  let here = null;
  const point = (i) => {
    here = i;
    land.querySelectorAll('.mark.stone').forEach((s) => s.classList.toggle('sel', s.firstElementChild.dataset.i === i));
    const k = i !== undefined && z > 1 && stones.find((s) => String(s.i) === i);
    if (!k) return;
    const [a, b] = at(k.x, k.z);
    [cx, cy] = [a / 100, b / 100];
    place();
  };
  side.addEventListener('focusin', (e) => point(e.target.dataset.i));
  app.sound.play('step_grass', 0.7);
  el.addEventListener('click', (e) => {
    if (e.target === el) return ui.close();
    const by = e.target.closest('[data-zoom]');
    if (by) {
      if (z === 1) [cx, cy] = at(m.x, m.z).map((v) => v / 100);
      return zoom(+by.dataset.zoom);
    }
    const b = e.target.closest('[data-i]');
    // A finger covers what it touches: the first tap tells the name, the second goes there.
    if (b && touched() && land.contains(b) && here !== b.dataset.i) return point(b.dataset.i);
    if (b && ui.ask(`travel ${b.dataset.i}`)) ui.closeAll();
  });
  return {
    el,
    also: ['map', 'system'],
    key: (e) => {
      const by = { KeyE: 1.35, KeyQ: 1 / 1.35, Equal: 1.35, NumpadAdd: 1.35, Minus: 1 / 1.35, NumpadSubtract: 1 / 1.35 }[e.code];
      if (!by) return false;
      if (z === 1 && by > 1) [cx, cy] = at(m.x, m.z).map((v) => v / 100);
      zoom(by);
      return true;
    },
  };
}
