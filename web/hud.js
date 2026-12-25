// Everything drawn over the picture while playing. The core says what there is
// to show (see `hud.rs`); panels are plain elements that change only when their
// value does, and whatever moves with the world goes onto one canvas.
import { icon, spark, esc } from './icons.js';
import { kbd, keyName, keyed, rich, touched } from './keys.js';
import { $, clamp, replay } from './parts.js';
import { Fates } from './fate.js';

const TAU = Math.PI * 2;
const ease = (a, b, x) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};

const text = (el, v) => {
  v = String(v);
  if (el.t !== v) el.textContent = el.t = v;
};
const vary = (el, name, v) => {
  const s = v.toFixed(3);
  el.v ??= {};
  if (el.v[name] !== s) el.style.setProperty(name, (el.v[name] = s));
};
const show = (el, on) => {
  if (el.hidden === !!on) el.hidden = !on;
};
const mark = (el, name, on) => {
  el.c ??= {};
  if (el.c[name] !== !!on) el.classList.toggle(name, (el.c[name] = !!on));
};
const data = (el, name, v) => {
  if (el.dataset[name] !== v) el.dataset[name] = v;
};

const SYS = '"Bahnschrift","DIN Alternate","Roboto Condensed","Segoe UI",sans-serif';
const BOOK = '"Sitka Text","Iowan Old Style","Palatino Linotype",Georgia,serif';
const GOAL = '#ffcf5a';
/** Danger, in the colour the player has chosen for it. */
const PERIL = ['255 74 58', '90 170 255', '255 214 60'];
const POPS = {
  hit: [1.3, '#ffffff', 600, SYS],
  crit: [2.05, '#ffd76a', 700, SYS],
  weak: [2.3, '#ff9d75', 700, SYS],
  faint: [1.0, '#c3cbd4', 500, SYS],
  hurt: [1.6, '#ff5a55', 700, SYS],
  heal: [1.45, '#8df0a4', 600, SYS],
  block: [1.15, '#a9d8ff', 600, SYS],
  word: [1.5, '#fff1d8', 600, `italic ${BOOK}`],
  alert: [2.6, '#ffd64a', 700, SYS],
  shout: [2.35, '#fff6ea', 800, `italic ${SYS}`, 'rgb(172 38 24 / .96)'],
};

/** Where Aldovic's line reaches while it is not in anybody's way. */
const NONE = { right: 0, bottom: 0 };

export class Hud {
  /** `heard` is told whatever Aldovic says. */
  constructor(sound, settings, heard) {
    Object.assign(this, { sound, settings, heard });
    this.over = $('over');
    this.g = this.over.getContext('2d');
    this.root = $('hud');
    this.old = {};
    /** What has been called out lately. */
    this.called = new Set();
    this.max = { assist: 1, pcd: 1 };
    this.fade = -1;
    this.stale = true;
    $('say').querySelector('.spark').innerHTML = spark;
    const put = (id, name) => $(id).insertAdjacentHTML('afterbegin', icon(name));
    put('s-potion', 'potion');
    put('s-assist', 'assist');
    put('s-focus', 'think');
    put('s-echo', 'echo');
    put('s-reso', 'twin');
    this.slots = [0, 1, 2, 3].map((i) => {
      const el = document.createElement('div');
      el.innerHTML = `${kbd(i + 1)}<em></em><b></b>`;
      el.className = 'skill none';
      el.dataset.do = `spell${i + 1}`;
      $('slots').append(el);
      return el;
    });
    this.fates = new Fates(sound);
    this.clear();
    this.resize();
  }

  resize() {
    const r = Math.min(devicePixelRatio || 1, 2);
    this.w = innerWidth;
    this.h = innerHeight;
    this.over.width = Math.round(this.w * r);
    this.over.height = Math.round(this.h * r);
    this.g.setTransform(r, 0, 0, r, 0, 0);
    this.u = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    // Where the skills and Aldovic's words don't fit next to each other, one goes above the other.
    const tight = this.w / this.u < 88;
    const { classList } = document.body;
    classList.toggle('tight', tight);
    // A phone on its side is wide enough, but not high.
    classList.toggle('low', this.h / this.u < 40);
    classList.toggle('small', this.w / this.u < 64);
    // What the panels in the upper corners take, and what is cut off by the edge of a phone.
    const { u } = this;
    const edge = getComputedStyle(this.root);
    this.sl = parseFloat(edge.paddingLeft) || 0;
    this.sr = parseFloat(edge.paddingRight) || 0;
    // The same widths as --pw and --qw in touch.css.
    const [pw, qw] = [Math.min(u * 16, this.w * 0.26), Math.min(u * 15, this.w * 0.25)];
    this.room = touched()
      ? { dial: this.sl + pw + u * 1.4, left: this.sl + pw + u * 2, right: this.sr + qw + u * 1.5, low: u * 10, name: u * 5, top: u * 5.6, bottom: u * 5 }
      : { dial: u * (tight ? 25 : 27), left: u * 26, right: u * 25, low: u * 9.4, name: u * 7, top: u * 7.5, bottom: u * 9.5 };
    this.stale = true;
  }

  /** The keys are called something else now. */
  relabel() {
    this.old = { ...this.old, task: undefined };
    this.pressing = undefined;
  }

  /** Forgets what was on screen, before another story begins. */
  clear() {
    this.old = {};
    this.lines = { say: -1, call: -1 };
    this.said = null;
    this.lid = NONE;
    this.hurt = 0;
    this.scared = false;
    /** What waits for the middle of the screen, and how long that is taken. */
    this.queue = [];
    this.taken = 0;
    this.fates.clear();
    this.had = { potion: false, spell: false };
    for (const id of ['toasts', 'notices']) $(id).replaceChildren();
    for (const id of ['region', 'card', 'gained']) show($(id), false);
    mark($('say'), 'gone', true);
    $('call').classList.remove('on');
  }

  draw(h, dt, quiet) {
    const play = h.m === 'play';
    // During a look into someone's eyes there is nothing else.
    const eyes = h.close !== undefined || h.ink;
    mark(this.root, 'off', !play || quiet || eyes);
    mark(this.root, 'cut', eyes);
    this.close(h, !quiet);
    show(this.root, h.m !== 'title');
    mark($('bars'), 'on', h.m === 'scene' || (h.m === 'talk' && !quiet));
    show($('skip'), h.m === 'scene' && !quiet);
    const f = h.fade ?? 0;
    if (f !== this.fade) {
      $('fade').style.opacity = this.fade = f;
      mark($('fade'), 'white', h.white);
    }
    if (h.m === 'title') {
      this.wipe();
      return;
    }
    this.plate(h, dt);
    this.quest(h);
    this.skills(h);
    this.boss(h);
    this.voice(h, dt);
    if (play) {
      this.fates.draw(h, dt);
      vary(this.root, '--rows', this.fates.rows);
    }
    mark($('say'), 'away', h.chat);
    const press = h.chat ? '' : h.strike ? 'strike' : h.plea ? 'plea' : '';
    if (press !== this.pressing) {
      this.pressing = press;
      $('press').innerHTML = press === 'strike' ? `${kbd('LMB')}Strike` : `${kbd('T')}Ask for help`;
      $('press').dataset.do = press === 'strike' ? 'attack' : 'console';
      $('press').classList.toggle('warm', press === 'plea');
      show($('press'), press);
    }
    show($('think'), h.think);
    if (h.think) text($('think').lastElementChild, `${h.thought.toFixed(1)} s`);
    if (play && !quiet && !eyes) this.next(h, dt);
    if (h.m === 'walk' && !quiet) this.stroll(h, dt);
    else this.canvas(h, dt, play && !quiet && !eyes);
    this.old = h;
  }

  // ------------------------------------------------------------ Panels

  plate(h, dt) {
    const o = this.old;
    data($('plate'), 'rank', h.rank);
    text($('p-rank'), h.rank);
    text($('p-name'), h.name);
    text($('p-lvl'), h.lvl);
    const bar = (name) => $('plate').querySelector(`.${name}`);
    this.bars ??= { hp: bar('hp'), mp: bar('mp'), sp: bar('sp'), xp: bar('xp') };
    const { hp, mp, sp, xp } = this.bars;
    const v = h.hp / h.hpm;
    if (o.hp > h.hp + 0.5 && o.hpm === h.hpm) this.hurt = Math.max(this.hurt, clamp(((o.hp - h.hp) / h.hpm) * 3, 0.25, 0.9));
    this.hurt = Math.max(0, this.hurt - dt * 1.4);
    const weak = v < 0.3 && v > 0;
    vary($('vignette'), '--hurt', Math.max(this.hurt, weak ? (0.3 - v) * 1.3 + 0.16 + 0.1 * Math.sin(performance.now() / 260) : 0));
    mark($('plate'), 'low', weak);
    // What helps now is easier to find now.
    mark($('s-potion'), 'help', weak && h.potions > 0 && h.pcd <= 0);
    mark($('s-assist'), 'help', weak && !(h.potions > 0 && h.pcd <= 0) && h.assist <= 0);
    if (v > 0.45) this.scared = false;
    else if (weak && !this.scared && h.m === 'play') {
      this.scared = true;
      this.sound.play('alarm', 0.8);
    }
    this.think = (this.think ?? 0) + ((h.think ? 0.8 : 0) - (this.think ?? 0)) * Math.min(1, dt * 7);
    vary($('vignette'), '--think', this.think < 0.004 ? 0 : this.think);
    this.lag = Math.max(v, (this.lag ?? v) - dt * 0.35);
    vary(hp.children[0], '--v', this.lag);
    vary(hp.children[1], '--v', v);
    vary(hp.children[2], '--v', h.ward ?? 0);
    if (h.wel) data(hp.children[2], 'el', h.wel);
    text($('p-hp'), `${Math.ceil(h.hp)} / ${Math.round(h.hpm)}`);
    vary(mp.children[0], '--v', h.mp / h.mpm);
    text($('p-mp'), `${Math.floor(h.mp)} / ${Math.round(h.mpm)}`);
    vary(sp.children[0], '--v', h.sp);
    mark(sp, 'full', h.sp > 0.995);
    mark(sp, 'low', h.sp < 0.2);
    vary(xp.children[0], '--v', h.xp);
    show($('p-edge'), h.edge);
    if (h.edge) {
      data($('p-edge'), 'el', h.eel);
      text($('p-edge'), `Blade of ${h.eel}, ${Math.ceil(h.edge)} s`);
    }
    show($('p-points'), h.points > 0);
    if (h.points) text($('p-points').lastElementChild, h.points === 1 ? '1 point to spend' : `${h.points} points to spend`);
    if (this.xp?.t > 0) {
      this.xp.t -= dt;
      text($('p-gain'), `+${this.xp.n} XP`);
      vary($('p-gain'), '--a', clamp(this.xp.t * 2));
    }
  }

  quest(h) {
    const el = $('quest');
    if (this.old.task !== h.task || this.old.q !== h.q) {
      text($('q-name'), h.q);
      $('q-task').innerHTML = rich(h.task);
      if (this.old.task !== undefined) replay(el, 'new');
    }
    const m = Math.floor((h.hour % 1) * 6) * 10;
    const night = h.night > 0.5;
    const t = `${Math.floor(h.hour)}:${String(m).padStart(2, '0')}`;
    if (this.clock !== t + night) {
      this.clock = t + night;
      $('q-hour').innerHTML = icon(night ? 'moon' : 'clock') + t;
    }
    if (this.gold !== h.gold) {
      this.gold = h.gold;
      $('q-gold').innerHTML = icon('coin') + h.gold;
    }
  }

  skills(h) {
    const o = this.old;
    // Boxes for things nobody has yet would only be riddles.
    this.had.potion ||= h.potions > 0 || h.lvl >= 3;
    this.had.spell ||= h.slots.some(Boolean) || h.lvl >= 3;
    show($('s-potion'), this.had.potion);
    show($('slots'), this.had.spell);
    show($('s-assist'), h.b !== 'wake');
    h.slots.forEach((s, i) => {
      const el = this.slots[i];
      const key = s ? s.n + s.f + s.el : '';
      if (el.key !== key) {
        el.key = key;
        el.querySelector('svg.i')?.remove();
        mark(el, 'none', !s);
        if (s) {
          el.dataset.el = s.el;
          el.insertAdjacentHTML('afterbegin', icon(s.f));
        } else delete el.dataset.el;
      }
      const b = el.lastElementChild;
      text(b, s ? (s.cd > 0.999 ? '' : Math.round(s.c)) : '');
      vary(el.querySelector('em'), '--cd', s?.cd ?? 0);
      mark(el, 'poor', s && !s.ok);
      const was = o.slots?.[i];
      if (s && was && s.cd > was.cd + 0.3) replay(el, 'go');
    });
    const dial = (id, left, key) => {
      if (left <= 0) this.max[key] = 0;
      else this.max[key] = Math.max(this.max[key], left);
      vary($(id).querySelector('em'), '--cd', left > 0 ? left / this.max[key] : 0);
    };
    dial('s-potion', h.pcd, 'pcd');
    text($('s-potion').lastElementChild, `\u00d7${h.potions}`);
    mark($('s-potion'), 'poor', !h.potions);
    dial('s-assist', h.assist, 'assist');
    text($('s-assist').lastElementChild, h.assist > 0 ? `${Math.ceil(h.assist)} s` : 'Aldo');
    show($('s-focus'), h.focus !== undefined);
    if (h.focus !== undefined) {
      vary($('s-focus').querySelector('em'), '--cd', 1 - h.focus);
      mark($('s-focus'), 'on', h.think);
    }
    show($('s-echo'), h.echo);
    if (h.echo) {
      text($('s-echo').lastElementChild, ['', 'Call', 'Dismiss', 'Bind'][h.echo]);
      mark($('s-echo'), 'call', h.echo === 3);
      mark($('s-echo'), 'on', h.echo === 2);
    }
    this.twin(h);
  }

  /** Two in step: a gauge that fills in two colours, and runs out again once they are one. */
  twin(h) {
    const el = $('s-reso');
    show(el, h.sync !== undefined);
    if (h.sync === undefined) return;
    const ready = !h.reso && h.sync >= 0.999;
    vary(el, '--v', h.sync);
    text(el.lastElementChild, h.reso ? `${(h.sync * 12).toFixed(0)} s` : ready ? 'In step' : `${Math.floor(h.sync * 100)}%`);
    mark(el, 'one', h.reso);
    mark(el, 'call', ready);
    if (ready && !this.old.reso && this.old.sync < 0.999) replay(el, 'go');
  }

  /** The strip of picture that is left when someone looks at us. */
  close(h, on) {
    const el = $('close');
    on &&= h.close !== undefined;
    show(el, on);
    if (!on) return;
    const k = h.close;
    if (el.who !== h.cn || el.hidden) {
      el.who = h.cn;
      el.className = ['', 'foe', 'person'][h.cf];
      const [small, name] = el.lastElementChild.children;
      small.textContent = h.cf ? (h.cf === 1 && h.boss ? `Rank ${h.boss.r}` : '') : 'You and Aldovic';
      name.textContent = h.cn;
    }
    vary(el, '--o', ease(0, 0.1, k) * (1 - ease(0.94, 1, k)));
    vary(el, '--n', 1 - (1 - (h.cf ? ease(0.12, 0.34, k) : ease(0.3, 0.5, k))) ** 2);
    vary(el, '--k', k);
  }

  boss(h) {
    const el = $('boss');
    const b = h.boss;
    show(el, b);
    if (!b) return;
    data($('b-rank'), 'rank', b.r);
    text($('b-rank'), `RANK ${b.r}`);
    text($('b-name'), b.n);
    const bar = el.children[1];
    vary(bar.children[0], '--v', b.lag);
    vary(bar.children[1], '--v', b.hp);
    vary(el.querySelector('.poise i'), '--v', b.po);
    mark(el, 'open', b.st);
  }

  voice(h, dt) {
    const s = h.say;
    const el = $('say');
    // Where somebody always had an answer there is nothing now.
    if (!h.lost !== !this.old.lost) {
      this.said = null;
      this.lid = NONE;
      mark(this.root, 'lost', h.lost);
      el.lastElementChild.innerHTML = h.lost ? '\u2026' : '';
      show(el, true);
      mark(el, 'gone', !h.lost);
      mark(el, 'talking', false);
    }
    if (s && s.c) {
      if (this.lines.call !== s.n) {
        this.lines.call = s.n;
        text($('call'), keyed(s.t));
        this.sound.play('talk_aldovic', 0.9);
        this.heard(s.t);
        replay($('call'), 'on');
      }
    } else if (s && this.lines.say !== s.n) {
      this.lines.say = s.n;
      this.said = { all: keyed(s.t), n: 0 };
      this.sound.play('talk_aldovic', 0.7);
      this.heard(s.t);
      show(el, true);
      mark(el, 'gone', false);
      mark(el, 'talking', true);
    }
    if (this.said) {
      const l = this.said;
      l.n += dt * 52;
      const k = Math.min(l.all.length, Math.floor(l.n));
      if (k !== l.k) {
        l.k = k;
        el.lastElementChild.innerHTML = `${esc(l.all.slice(0, k))}<i>${esc(l.all.slice(k))}</i>`;
        // On a phone this hangs from the top, and whoever else is speaking keeps below it.
        l.lid ??= touched() ? el.getBoundingClientRect() : NONE;
        this.lid = l.lid;
      }
      if (k === l.all.length) mark(el, 'talking', false);
      if (!s || (s.c && l.n > l.all.length + 60)) {
        this.said = null;
        this.lid = NONE;
        mark(el, 'gone', true);
      }
    }
  }

  // ------------------------------------------------------------ Things that happened

  event(e) {
    switch (e.e) {
      case 'toast': {
        const k = { quest: ['note', ''], note: ['note', 'warm'], title: ['title', 'gold'], rift: ['rift2', 'rift'], stone: ['stone', ''], lore: ['note', 'warm'], parcel: ['parcel', 'box'], person: ['person', ''] }[e.k] ?? ['star', ''];
        return this.toast(k[0], e.t, e.x, k[1]);
      }
      case 'item': {
        const [, name, n] = e.t.match(/^(.*?)(?: x(\d+))?$/);
        return this.toast(e.k, name, '', 'gold', +(n ?? 1));
      }
      case 'gold':
        return this.toast('coin', 'glims', '', 'gold', e.n);
      case 'xp':
        this.xp = { n: (this.xp?.t > 0 ? this.xp.n : 0) + e.n, t: 2 };
        return;
      case 'window':
        return this.later(3 + e.l.join('').length * 0.045, () => this.notice(`<h3>${esc(e.t)}</h3>${e.l.map((l) => `<p>${esc(l)}</p>`).join('')}`));
      case 'level':
        return this.level(e);
      case 'fate':
        return this.fates.event(e);
      case 'thought':
        return this.toast('think', `Thought for ${e.t.toFixed(1)} seconds`, '', 'warm');
      case 'boss':
        return this.card(e.n, e.s, e.r, e.d, e.k);
      case 'region':
        return this.later(e.new ? 5.2 : 3, () => this.banner(e.t, e.x, !e.new));
      case 'tool':
        if (e.k !== 'path') this.toast('assist', { ward: 'Aldovic used Ward', heal: 'Aldovic used Mend', bolt: 'Aldovic used Spark', scan: 'Aldovic used Scan' }[e.k] ?? 'Aldovic helped', '', 'warm');
    }
  }

  /** The middle of the screen belongs to one thing at a time, and to nothing while there is a fight. */
  later(secs, go) {
    this.queue.push({ secs, go });
    if (this.queue.length > 4) this.queue.shift();
  }
  next(h, dt) {
    if (this.taken > 0) {
      this.taken -= dt;
      if (this.taken < 0.4) $('notices').firstElementChild?.classList.add('leave');
    } else if (this.queue.length && !h.danger && !h.boss && $('card').hidden) {
      const q = this.queue.shift();
      this.taken = q.secs + 0.4;
      $('notices').replaceChildren();
      q.go();
    }
  }

  toast(pic, title, sub, kind, n = 1) {
    const box = $('toasts');
    // The same thing again just counts up.
    let el = [...box.children].find((x) => x.key === title + sub && !x.classList.contains('leave'));
    if (el) {
      el.n += n;
      clearTimeout(el.timer);
      replay(el.lastElementChild, 'bump');
    } else {
      el = document.createElement('div');
      el.className = `toast ${kind}`;
      el.key = title + sub;
      el.n = n;
      el.innerHTML = `${icon(pic)}<div><span></span>${sub ? `<small>${esc(sub)}</small>` : ''}</div>`;
      box.append(el);
      while (box.children.length > (touched() ? 3 : 5)) box.firstElementChild.remove();
    }
    el.querySelector('span').textContent = pic === 'coin' ? `+${el.n} ${title}` : el.n > 1 ? `${title} \u00d7${el.n}` : title;
    el.timer = setTimeout(() => {
      el.classList.add('leave');
      setTimeout(() => el.remove(), 450);
    }, 4200);
  }

  notice(html) {
    const el = document.createElement('div');
    el.className = 'glass notice';
    el.innerHTML = html;
    $('notices').replaceChildren(el);
  }

  /** In a fight there is only a small word about it. */
  level(e) {
    const now = this.old;
    const line = e.up ? `Rank ${esc(e.rank)}` : `Level ${e.n}`;
    if (now.danger || now.boss) {
      const el = $('gained');
      el.innerHTML = `<b>${line}</b><span>Three points to spend, when there is time.</span>`;
      show(el, true);
      replay(el, 'on');
      clearTimeout(this.gone);
      this.gone = setTimeout(() => show(el, false), 4200);
      return;
    }
    this.later(3.2, () => this.notice(`<h3>${e.up ? 'Rank up' : 'Level up'}</h3><div class="big">${line}</div><p>${e.up ? `Level ${e.n}. ` : ''}Three points to spend. ${rich('Press Tab')}</p>`));
  }

  /** Someone with a name of their own: to fight, or, as a `person`, to talk to. */
  card(name, sub, rank, secs, kind = '') {
    const el = $('card');
    el.className = kind;
    el.style.setProperty('--d', `${secs}s`);
    const [r, h, p] = el.firstElementChild.children;
    data(r, 'rank', rank);
    r.textContent = `Rank ${rank}`;
    h.innerHTML = [...name].map((c, i) => `<b style="--i:${i}">${c === ' ' ? '&nbsp;' : esc(c)}</b>`).join('');
    h.setAttribute('aria-label', name);
    el.firstElementChild.dataset.name = name;
    p.textContent = sub;
    el.hidden = true;
    void el.offsetWidth;
    el.hidden = false;
    clearTimeout(this.carded);
    this.carded = setTimeout(() => (el.hidden = true), secs * 1000);
  }

  banner(title, sub, short) {
    const el = $('region');
    el.children[0].textContent = title;
    el.children[1].textContent = sub;
    el.hidden = true;
    void el.offsetWidth;
    el.classList.toggle('short', short);
    el.hidden = false;
    el.onanimationend = () => (el.hidden = true);
  }

  // ------------------------------------------------------------ The canvas

  wipe() {
    if (this.stale) this.g.clearRect(0, 0, this.w, this.h);
    this.stale = false;
  }

  words(t, x, y, size, color, weight = 600, face = SYS, outline = 'rgb(0 0 0 / .8)', align = 'center') {
    const g = this.g;
    const italic = face.startsWith('italic ');
    g.font = `${italic ? 'italic ' : ''}${weight} ${size.toFixed(1)}px ${italic ? face.slice(7) : face}`;
    g.textAlign = align;
    g.textBaseline = 'middle';
    g.lineJoin = 'round';
    if (outline) {
      g.lineWidth = Math.max(2, size * 0.17);
      g.strokeStyle = outline;
      g.strokeText(t, x, y);
    }
    g.fillStyle = color;
    g.fillText(t, x, y);
  }

  canvas(h, dt, on) {
    this.wipe();
    if (!on) return;
    this.stale = true;
    const { g, u } = this;
    // The name of a boss needs the room, and says well enough where to go.
    if (!h.boss) this.compass(h);
    for (const [x, y, a, name] of h.tags ?? []) {
      g.globalAlpha = a;
      this.words(name, x, y, u * 0.98, '#fff6e6', 500, BOOK, 'rgb(20 12 6 / .75)');
    }
    g.globalAlpha = 1;
    if (h.goal && !h.boss) this.goal(h.goal, h.near);
    for (const f of h.foes ?? []) this.foe(f);
    if (h.lock) this.reticle(h.lock);
    for (const b of h.behind ?? []) this.behind(b);
    if (h.use) touched() ? this.spot(h.use) : this.prompt(h.use);
    for (const p of h.pops ?? []) this.pop(p);
  }

  /** Before all this there is nothing to see but what is in reach, and the way for whoever has lost it. */
  stroll(h, dt) {
    this.wipe();
    this.stale = true;
    const { goal, use } = h;
    if (!this.far || !goal || Math.abs(goal[2] - this.far) > 1.5) [this.far, this.lost] = [goal?.[2], 0];
    this.lost += dt;
    if (goal && this.lost > 7) this.goal(goal);
    if (use) touched() ? this.spot(use) : this.prompt(use);
  }

  /** Gold with a white edge: where the quest goes. */
  diamond(x, y, r) {
    const { g } = this;
    const path = (k) => {
      g.beginPath();
      g.moveTo(x, y - r * 1.3 * k);
      g.lineTo(x + r * k, y);
      g.lineTo(x, y + r * 1.3 * k);
      g.lineTo(x - r * k, y);
      g.closePath();
    };
    path(1.42);
    g.fillStyle = 'rgb(20 12 2 / .62)';
    g.fill();
    path(1.18);
    g.fillStyle = '#fff';
    g.fill();
    path(0.86);
    g.fillStyle = GOAL;
    g.fill();
  }

  compass(h) {
    const { g, u } = this;
    const cx = this.w / 2;
    const y = u * 2;
    const half = Math.min(u * 14.5, cx - this.room.dial);
    const span = 1.3;
    const at = (a) => cx + (a / span) * half;
    const seen = (a) => 1 - ease(0.74, 1, Math.abs(a) / span);
    const fade = (color, a) => {
      const l = g.createLinearGradient(cx - half * 1.12, 0, cx + half * 1.12, 0);
      l.addColorStop(0, `rgb(${color} / 0)`);
      l.addColorStop(0.24, `rgb(${color} / ${a})`);
      l.addColorStop(0.76, `rgb(${color} / ${a})`);
      l.addColorStop(1, `rgb(${color} / 0)`);
      return l;
    };
    g.fillStyle = fade('6 14 30', 0.62);
    g.fillRect(cx - half * 1.12, y - u * 0.95, half * 2.24, u * 1.86);
    g.fillStyle = fade('140 205 255', 0.6);
    g.fillRect(cx - half * 1.12, y + u * 0.88, half * 2.24, Math.max(1, u * 0.06));
    for (let k = 0; k < 24; k++) {
      let a = (k / 24) * TAU - h.head;
      a = ((((a + Math.PI) % TAU) + TAU) % TAU) - Math.PI;
      const s = seen(a);
      if (s <= 0) continue;
      g.globalAlpha = s;
      if (k % 3 === 0) {
        const big = k % 6 === 0;
        this.words(['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'][k / 3], at(a), y, u * (big ? 1.2 : 0.92), big ? '#fff' : '#bcd3e6', big ? 700 : 500, SYS, null);
      } else {
        g.fillStyle = 'rgb(200 226 250 / .65)';
        g.fillRect(at(a) - 0.5, y + u * 0.38, Math.max(1, u * 0.06), u * 0.4);
      }
    }
    // Quest last, so that nothing covers it.
    const signs = [...(h.dial ?? [])].sort((a, b) => (a[0] === 'goal') - (b[0] === 'goal'));
    for (const [kind, a, d] of signs) {
      // Whatever is behind waits at the edge.
      const x = at(clamp(a, -span * 0.88, span * 0.88));
      const my = y + u * 1.0;
      g.globalAlpha = kind === 'goal' ? 1 : seen(a);
      if (g.globalAlpha <= 0.01) continue;
      if (kind === 'goal') {
        this.diamond(x, my, u * 0.42);
        this.words(d < 1000 ? `${d} m` : `${(d / 1000).toFixed(1)} km`, x, my + u * 1.3, u * 0.95, '#ffe9b4', 600, SYS, 'rgb(0 0 0 / .7)');
        continue;
      }
      if (kind === 'event') {
        this.star(x, my, u * 0.62);
        continue;
      }
      g.fillStyle = { stone: '#8fd0ff', rift: '#b58cff', parcel: '#e6b577', person: '#d9ecff', foe: `rgb(${PERIL[this.settings.peril] ?? PERIL[0]})` }[kind];
      g.strokeStyle = 'rgb(4 8 18 / .8)';
      g.lineWidth = 2;
      g.beginPath();
      if (kind === 'foe') g.arc(x, my, u * 0.24, 0, TAU);
      else if (kind === 'parcel') g.rect(x - u * 0.34, my - u * 0.26, u * 0.68, u * 0.56);
      else if (kind === 'person') {
        // A head, and shoulders below it.
        g.arc(x, my - u * 0.22, u * 0.21, 0, TAU);
        g.moveTo(x + u * 0.38, my + u * 0.44);
        g.arc(x, my + u * 0.44, u * 0.38, 0, Math.PI, true);
      }
      else {
        const w = u * (kind === 'stone' ? 0.24 : 0.3);
        g.moveTo(x, my - u * 0.46);
        g.lineTo(x + w, my - u * 0.1);
        g.lineTo(x + w * (kind === 'stone' ? 1 : 0), my + u * 0.42);
        g.lineTo(x - w * (kind === 'stone' ? 1 : 0), my + u * 0.42);
        g.lineTo(x - w, my - u * 0.1);
        g.closePath();
      }
      g.stroke();
      g.fill();
    }
    g.globalAlpha = 1;
  }

  /** Four points, for things that happen now and not for long. */
  star(x, y, r) {
    const { g } = this;
    g.beginPath();
    for (let k = 0; k < 8; k++) {
      const [a, d] = [(k * TAU) / 8, k % 2 ? r * 0.36 : r];
      g.lineTo(x + Math.sin(a) * d, y - Math.cos(a) * d);
    }
    g.closePath();
    g.stroke();
    g.fillStyle = '#ffe08a';
    g.fill();
  }

  /** A sign over the place itself, on a thin stalk. */
  goal([x, y, d, gx, gy], near) {
    const { g, u } = this;
    const mid = Math.hypot(x - this.w / 2, y - this.h / 2) / u;
    // Not in the way of whoever is being fought, and not over what we are looking at.
    const a = (0.4 + 0.6 * ease(3, 12, mid)) * (near ? 0.45 : 1);
    const px = clamp(x, u * 3, this.w - u * 3);
    const py = clamp(y, this.room.top, this.h - this.room.bottom);
    if (px === x && py === y && gy > y) {
      const l = g.createLinearGradient(x, y, gx, gy);
      l.addColorStop(0, `rgb(255 224 150 / ${0.8 * a})`);
      l.addColorStop(1, 'rgb(255 224 150 / 0)');
      g.strokeStyle = l;
      g.lineWidth = Math.max(1.5, u * 0.1);
      g.beginPath();
      g.moveTo(x, y + u * 0.9);
      g.lineTo(gx, gy);
      g.stroke();
    }
    g.globalAlpha = a;
    this.diamond(px, py, u * 0.56);
    this.words(d < 1000 ? `${d} m` : `${(d / 1000).toFixed(1)} km`, px, py - u * 1.5, u, '#fff1c9', 600);
    g.globalAlpha = 1;
  }

  foe(f) {
    const { g, u } = this;
    const s = clamp(8.5 / f.d, 0.55, 1.15);
    const w = u * 5.4 * s;
    const hh = Math.max(4, u * 0.34 * s);
    const { x } = f;
    const y = f.y - u * 1.1 * s;
    // The panels at the top keep their places.
    const { room } = this;
    if (y < room.low && (x < room.left || x > this.w - room.right)) return;
    if (this.old.boss && y < room.name && Math.abs(x - this.w / 2) < u * 23) return;
    g.fillStyle = 'rgb(4 6 12 / .72)';
    g.fillRect(x - w / 2 - 2, y - hh / 2 - 2, w + 4, hh + 4);
    g.fillStyle = '#ffd9a8';
    g.fillRect(x - w / 2, y - hh / 2, w * f.lag, hh);
    g.fillStyle = f.e ? '#b084ff' : f.s ? '#ffcf5e' : '#e2434a';
    g.fillRect(x - w / 2, y - hh / 2, w * f.hp, hh);
    if (f.t || f.e || f.s) {
      const label = f.s ? 'Open!' : f.e ? f.n : `Lv ${f.l}  ${f.n}`;
      this.words(label, x, y - u * 0.95, u * 0.95, f.s ? '#ffe39a' : f.e ? '#dcc8ff' : '#fff', 600);
    }
    if (f.w) {
      // Something is coming.
      const k = 0.5 + 0.5 * Math.sin(performance.now() / 45);
      const yy = y - u * (f.t || f.s ? 2.25 : 1.25);
      const r = u * (0.5 + 0.12 * k);
      g.fillStyle = `rgb(${PERIL[this.settings.peril] ?? PERIL[0]})`;
      g.strokeStyle = '#fff';
      g.globalAlpha = 0.75 + 0.25 * k;
      g.lineWidth = Math.max(1.5, u * 0.1);
      g.beginPath();
      g.moveTo(x, yy - r * 1.3);
      g.lineTo(x + r * 0.62, yy);
      g.lineTo(x, yy + r * 1.3);
      g.lineTo(x - r * 0.62, yy);
      g.closePath();
      g.fill();
      g.stroke();
      g.globalAlpha = 1;
    }
  }

  /** A blow from somewhere we are not looking: an arrowhead around the middle, brighter as it comes. */
  behind([a, k]) {
    const { g, u } = this;
    const r = Math.min(this.w, this.h) * 0.27;
    const s = u * (1 + 0.5 * k);
    g.save();
    g.translate(this.w / 2 + Math.sin(a) * r * 1.25, this.h / 2 - Math.cos(a) * r);
    g.rotate(a);
    g.globalAlpha = 0.35 + 0.65 * k;
    g.beginPath();
    g.moveTo(0, -s);
    g.lineTo(s * 1.15, s * 0.6);
    g.lineTo(0, s * 0.12);
    g.lineTo(-s * 1.15, s * 0.6);
    g.closePath();
    g.lineJoin = 'round';
    g.lineWidth = u * 0.28;
    g.strokeStyle = 'rgb(10 2 2 / .75)';
    g.stroke();
    g.fillStyle = `rgb(${PERIL[this.settings.peril] ?? PERIL[0]})`;
    g.fill();
    g.restore();
  }

  reticle([x, y]) {
    const { g, u } = this;
    const t = performance.now() / 1000;
    const r = u * 1.15;
    for (const [w, c] of [
      [4.5, 'rgb(0 0 0 / .5)'],
      [2.2, '#e9f6ff'],
    ]) {
      g.lineWidth = w;
      g.strokeStyle = c;
      for (let k = 0; k < 4; k++) {
        const a = t * 0.8 + (k * TAU) / 4;
        g.beginPath();
        g.arc(x, y, r, a, a + 0.75);
        g.stroke();
      }
    }
    g.fillStyle = '#ffffff';
    g.beginPath();
    g.arc(x, y, u * 0.14, 0, TAU);
    g.fill();
  }

  /** On glass a button says what can be done. This shows with what. */
  spot([x, y]) {
    const { g, u } = this;
    const r = u * (0.62 + 0.07 * Math.sin(performance.now() / 260));
    g.beginPath();
    g.arc(x, y, r, 0, TAU);
    g.fillStyle = 'rgb(52 132 236 / .9)';
    g.fill();
    g.lineWidth = Math.max(1.5, u * 0.14);
    g.strokeStyle = '#fff';
    g.stroke();
    g.beginPath();
    g.arc(x, y, r * 1.75, 0, TAU);
    g.lineWidth = Math.max(1, u * 0.09);
    g.strokeStyle = 'rgb(255 255 255 / .55)';
    g.stroke();
  }

  prompt([x, y, verb, what]) {
    const { g, u } = this;
    const t = `${verb} ${what}`;
    const key = keyName('E');
    g.font = `700 ${u}px ${SYS}`;
    const kw = Math.max(u * 1.55, g.measureText(key).width + u * 0.8);
    g.font = `500 ${u * 1.12}px ${SYS}`;
    const w = g.measureText(t).width + kw + u * 1.75;
    const hh = u * 2.3;
    const px = clamp(x, w / 2 + u, this.w - w / 2 - u);
    const py = clamp(y, u * 8, this.h - u * 11);
    const left = px - w / 2;
    g.fillStyle = 'rgb(7 16 32 / .84)';
    g.strokeStyle = 'rgb(140 205 255 / .7)';
    g.lineWidth = Math.max(1, u * 0.07);
    g.beginPath();
    g.roundRect(left, py - hh / 2, w, hh, u * 0.25);
    g.fill();
    g.stroke();
    g.fillStyle = '#e9f6ff';
    g.beginPath();
    g.roundRect(left + u * 0.42, py - u * 0.76, kw, u * 1.52, u * 0.22);
    g.fill();
    this.words(key, left + u * 0.42 + kw / 2, py + u * 0.05, u, '#0b1830', 700, SYS, null);
    this.words(t, left + kw + u, py + u * 0.05, u * 1.12, '#ffffff', 500, SYS, null, 'left');
  }

  /**
   * What somebody calls out: a bubble with its tail at the mouth it came from. The sword has edges
   * even here, and hangs below, so that both can be read at once.
   */
  bubble(x, y, d, t, sharp, age) {
    const { g, u } = this;
    const phone = touched();
    const k = clamp(12 / d, 0.74, 1.12) * (phone ? 0.88 : 1);
    const size = u * (sharp ? 1.08 : 1.22) * k;
    g.font = `${sharp ? 'italic 700' : '600'} ${size.toFixed(1)}px ${SYS}`;
    const lines = [''];
    // A slip is in the way at the left, or on a phone at the top, where Aldovic's line hangs as well.
    const slip = this.fates.edge;
    const [lid, edge] = phone ? [Math.max(this.lid.bottom, slip?.bottom ?? 0), Math.max(this.lid.right, slip?.right ?? 0)] : [0, 0];
    const long = g.measureText(t).width;
    const pad = size * (sharp ? 1.5 : 1.15);
    const free = this.w - this.sr - edge - u * 1.2;
    const most = Math.min(Math.max(size * 13, long * 0.56), phone && !sharp ? Math.max(free - 2 * pad, size * 9) : 1e9);
    for (const w of t.split(' ')) {
      const l = lines[lines.length - 1];
      if (l && g.measureText(`${l} ${w}`).width > most) lines.push(w);
      else lines[lines.length - 1] = l ? `${l} ${w}` : w;
    }
    const a = Math.max(...lines.map((l) => g.measureText(l).width)) / 2 + pad;
    const b = lines.length * size * 0.6 + size * (sharp ? 0.85 : 0.62);
    const side = sharp ? 1 : -1;
    let top = Math.max(this.room.top, lid) + b;
    let low = this.h - this.room.bottom - b;
    let cx = x + side * size * 1.6;
    let cy = y + side * (b + size * 1.15);
    if (cy < top) {
      // No room above the head, so beside it, away from the middle.
      cx = x + (phone || x > this.w / 2 ? 1 : -1) * (a + size * 1.6);
      cy = y - b * 0.4;
      if (phone && 2 * a <= free + 1) {
        // On a phone between the quest and the spells.
        cx = Math.max(cx, edge + a + u * 0.6);
        [top, low] = [u * 8.6 + b, Math.max(u * 8.6 + b, u * 13.4 - b)];
      }
    }
    cx = clamp(cx, ((!phone && slip?.right) || 0) + a + u, this.w - (phone ? this.sr - u * 0.6 : 0) - a - u);
    cy = clamp(cy, top, low);
    // Bursts in, and is gone when the breath is.
    const go = clamp(age / 0.13);
    const grow = go < 1 ? 0.55 + 0.53 * go : 1 + 0.08 * (1 - ease(0.13, 0.24, age));
    g.save();
    g.globalAlpha = Math.min(1, go * 2) * (1 - ease(2.5, 2.85, age));
    g.translate(cx, cy);
    g.scale(grow, grow);
    // Where the tail leaves, and where it points.
    const [tx, ty] = [x - cx, y - cy];
    const far = Math.hypot(tx, ty) || 1;
    const reach = Math.min(1, Math.max(0, far - size * 0.5) / far);
    const root = Math.min(0.72 / Math.max(Math.abs(tx) / a, Math.abs(ty) / b, 1e-3), reach);
    const [nx, ny] = [(-ty / far) * size * 0.46, (tx / far) * size * 0.46];
    const tail = new Path2D();
    tail.moveTo(tx * root - nx, ty * root - ny);
    tail.lineTo(tx * reach, ty * reach);
    tail.lineTo(tx * root + nx, ty * root + ny);
    const body = new Path2D();
    if (sharp) {
      // Always as many points for the same words, and always the same ones.
      const n = 26;
      for (let i = 0; i < n; i++) {
        const w = (i * TAU) / n;
        const r = i % 2 ? 1 : 1.17 + 0.13 * Math.sin(i * 12.9898 + t.length * 3.7);
        // Between an oval and a box: words are wide.
        const [c, s] = [Math.cos(w), Math.sin(w)];
        const fit = 1 / (Math.abs(c) ** 3 + Math.abs(s) ** 3) ** (1 / 3);
        body.lineTo(c * fit * r * a, s * fit * r * b);
      }
      body.closePath();
    } else body.roundRect(-a, -b, a * 2, b * 2, Math.min(b, size * 1.35));
    g.lineJoin = 'miter';
    g.lineWidth = Math.max(2.5, size * 0.24);
    g.strokeStyle = sharp ? '#ffd257' : '#141722';
    g.fillStyle = sharp ? '#17131f' : '#fffdf6';
    // The line around both of them, and then no line between them.
    for (const p of [body, tail]) g.stroke(p);
    for (const p of [body, tail]) g.fill(p);
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillStyle = sharp ? '#ffe9ad' : '#171a26';
    lines.forEach((l, i) => g.fillText(l, 0, (i - (lines.length - 1) / 2) * size * 1.2 + size * 0.05));
    g.restore();
  }

  /** Somebody out in the world says something, once. The sword and whoever holds it may do so together. */
  speaks(id, t, pan, d, kind) {
    if (this.called.has(id)) return;
    this.called.add(id);
    if (this.called.size > 60) this.called.delete(this.called.values().next().value);
    const { voice } = this.sound;
    if (!voice.lanes.has('talk')) voice.say(t, { who: kind === 'sword' ? kind : null, lane: kind, pan: pan * 0.7, gain: clamp(9 / d, 0.25, 1) });
  }

  pop([x, y, d, t, kind, age, seed]) {
    const { g, u } = this;
    if (kind === 'voice' || kind === 'sword') {
      this.speaks(`${t}${seed}`, t, clamp((x / innerWidth) * 2 - 1, -1, 1), d, kind);
      return this.bubble(x, y, d, t, kind === 'sword', age);
    }
    const [size, color, weight, face, outline] = POPS[kind] ?? POPS.hit;
    const far = clamp(11 / d, 0.6, 1.2);
    const k = 1 - Math.pow(1 - clamp(age / 0.9), 2.2);
    // Numbers fly off to a side, words stay where they are.
    const loud = kind === 'shout';
    const still = kind === 'word' || kind === 'alert' || loud;
    const shake = loud ? u * 0.5 * Math.pow(1 - clamp(age / 0.35), 2) : 0;
    const px = x + (still ? shake * Math.sin(age * 130) : (seed - 0.5) * u * 5 * k);
    const py = y - u * (still ? 1 : 1.6 + seed) * k;
    const punch = 1 + (still ? 0.35 : 0.7) * Math.pow(1 - clamp(age / 0.16), 2);
    g.globalAlpha = 1 - ease(0.72, 1.08, age);
    this.words(t, px, py, u * size * far * punch, color, weight, face, outline);
    g.globalAlpha = 1;
  }
}
