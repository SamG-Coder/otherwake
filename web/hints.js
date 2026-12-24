// How to play, one thing at a time, at the moment it is needed. A hint stays until it has been done.
import { kbd, onNames, padded, rich, touched } from './keys.js';
import { esc, icon } from './icons.js';
import { $ } from './parts.js';

export const WASD = () => (padded() || touched() ? kbd('W') : ['W', 'A', 'S', 'D'].map((k) => kbd(k)).join(''));
/**
 * keys: what is drawn. text: what it does. more: a second line, also for the list in the menu.
 * glass: the second line for people who play with their fingers, where it is another one. pad: the same for a gamepad.
 * when: is this the moment? did: has it been done? secs: goes by itself after so long, and counts as known.
 * fight: may appear while something is after us.
 */
const H = (id, keys, text, more, o) => ({ id, keys: typeof keys === 'function' ? keys : () => keys.map((k) => kbd(k)).join('<i>or</i>'), text, more, ...o });
export const HINTS = [
  H('move', () => `${WASD()}<b>Move</b>${kbd('Mouse')}`, 'Look', 'The mouse wheel brings the view closer or takes it back.', { pad: 'Push the stick a little to walk, and all the way to run.', glass: 'The stick comes to wherever your left thumb lands. Drag on the right to look, with two fingers to come closer.', when: (h) => h.b !== 'wake', did: (m) => m.walked > 1.1 && m.looked > 0.5 }),
  H('jump', ['Space'], 'Jump', 'Strike in the air and you come down sword first.', { when: (h, m) => m.walked > 6 && !h.near, did: (m) => m.did.jump, secs: 16 }),
  H('strike', ['LMB'], 'Strike', 'Again and again for a combo of four. Hold it for a heavy blow.', { fight: true, when: (h) => h.first < 11, did: (m) => m.did.attack >= 3 }),
  H('dodge', ['Shift'], 'Dodge', 'Move at the last moment and strike back at once: that is a counter.', { fight: true, slow: true, when: (h, m) => m.knows('strike') && h.coming < 0.42, did: (m) => m.did.dodge }),
  H('guard', ['RMB'], 'Guard', 'Raise it just before the blow lands and it is a parry, which stuns them. Never where the ground glows.', { fight: true, when: (h, m) => m.knows('dodge') && h.wards && h.coming < 0.75, did: (m) => m.did.guard, secs: 14 }),
  H('lock', ['X'], 'Lock on', 'Keeps one enemy in view. The same key lets go again.', { glass: 'Keeps one enemy in view. Tap it again to let go.', fight: true, when: (h, m) => m.knows('dodge') && h.near >= 2, did: (m) => m.did.lock, secs: 14 }),
  H('drink', ['H'], 'Drink a Red Draught', 'Heals almost half of you, and takes a moment.', { fight: true, when: (h) => h.hp < h.hpm * 0.55 && h.potions > 0 && h.pcd <= 0, did: (m) => m.did.potion, secs: 14 }),
  H('assist', ['Q'], 'Aldovic helps', 'At once: heals, shields or shoots, whatever is needed most.', { fight: true, when: (h, m) => h.met && m.knows('strike') && h.near && h.hp < h.hpm * 0.8 && h.assist <= 0, did: (m) => m.did.assist, secs: 14 }),
  H('ask', ['T'], 'Talk to Aldovic', 'Ask for the way, for advice, or for a spell in your own words. \u201cThree fire bolts that home in\u201d is a good first one.', { told: true, did: (m) => m.did.console }),
  H('cast', ['1'], 'Cast your spell', 'Spells need mana, the blue bar. It comes back by itself.', { fight: true, when: (h) => h.slots?.[0], did: (m) => m.did.spell1 }),
  H('focus', ['R'], 'Long Thought', 'Time slows down. Strike from inside the golden cone for heavy damage.', { told: true, fight: true, did: (m) => m.did.focus }),
  H('points', ['Tab'], 'Spend your points', 'The System raises Strength, Agility, Vitality, Intellect or Perception.', { when: (h) => h.points > 0 && !h.near, did: (m, h) => m.did.system || !h.points }),
  H('sprint', () => (touched() ? kbd('W') : `<b>Hold</b>${kbd('Shift')}`), 'Sprint', 'Outside of a fight it costs nothing.', { glass: 'Push the stick past its ring, or keep your thumb on the boot. Outside of a fight it costs nothing.', when: (h) => h.b === 'gate' && !h.near, did: (m) => m.sprinted > 0.8, secs: 18 }),
  H('map', ['M'], 'Map', 'Blue stones you have touched take you back to them.', { when: (h) => h.place === 'Lanternrest' && !h.near, did: (m) => m.did.map, secs: 18 }),
  H('echo', ['F'], 'Bind an Echo', 'Stand by what is left of a strong enemy. The same key calls it later, and sends it away.', { glass: 'Stand by what is left of a strong enemy. The same button calls it later, and sends it away.', told: true, did: (m) => m.did.echo }),
  H('twin', ['V'], 'Resonance', 'For twelve seconds you and Aldovic are one: every cut lands twice. Press it again to end it with a single blow.', { glass: 'For twelve seconds you and Aldovic are one: every cut lands twice. Tap it again to end it with a single blow.', told: true, fight: true, did: (m) => m.did.resonate }),
];
const more = (x) => (touched() && x.glass) || (padded() && x.pad) || x.more;
/** The names the core uses when it wants something taught. */
const TOLD = { T: 'ask', R: 'focus', F: 'echo', V: 'twin' };

export class Hints {
  constructor(app) {
    this.app = app;
    this.el = document.getElementById('hint');
    this.forget(app.box.get('hints'));
    onNames(() => this.now && this.write(this.now));
  }
  /** Begins with what is already known. */
  forget(known = null) {
    this.known = known ?? {};
    this.did = {};
    this.walked = this.looked = this.sprinted = 0;
    this.want = new Set();
    this.now = null;
    this.gone = 0;
    this.el.className = '';
    this.el.hidden = true;
  }
  knows(id) {
    return !!this.known[id];
  }
  learn(id) {
    if (this.known[id]) return;
    this.known[id] = 1;
    this.app.box.set('hints', this.known);
  }
  /** The core has shown something new. */
  tell(key) {
    const id = TOLD[key];
    if (id && !this.known[id]) this.want.add(id);
    return !!id;
  }
  /** Something was pressed. */
  press(id) {
    this.did[id] = (this.did[id] ?? 0) + 1;
  }
  write(x) {
    this.el.innerHTML = `<div class="in"><span class="keys">${x.keys()}</span><b>${esc(x.text)}</b><span class="ok">${icon('tick')}</span></div>${x.more ? `<p>${rich(more(x))}</p>` : ''}`;
  }
  put(x, h) {
    this.now = x;
    this.t = 0;
    this.write(x);
    this.el.className = 'on';
    this.el.hidden = false;
    this.app.sound.play('point', 0.5);
    if (x.slow && h.near) this.lull(true);
  }
  lull(on) {
    if (on === !!this.slow) return;
    this.slow = on;
    this.app.command(`lull ${on ? 1 : 0}`);
  }
  /** Takes it away without calling it known. */
  hush() {
    this.now = null;
    this.gone = 0;
    this.lull(false);
    this.el.className = '';
    this.el.hidden = true;
  }
  end(done) {
    if (!this.now) return;
    this.learn(this.now.id);
    this.want.delete(this.now.id);
    this.now = null;
    this.gone = done ? 0.9 : 0.35;
    this.lull(false);
    this.el.className = done ? 'on done' : 'leave';
    if (done) this.app.sound.play('pick', 0.7);
  }
  step(h, dt, quiet) {
    const play = h.m === 'play' && !quiet;
    if (this.gone > 0 && (this.gone -= dt) <= 0) {
      if (this.el.className === 'on done') {
        this.el.className = 'leave';
        this.gone = 0.35;
      } else this.el.hidden = true;
    }
    // On glass the name of a place needs the room. One thing after the other.
    const named = touched() && !$('region').hidden && !this.slow;
    this.el.classList.toggle('away', !play || !!h.chat || !this.app.settings.hints || named);
    if (!play || h.chat) return this.lull(false);
    if (this.now) {
      if (!named) this.t += dt;
      if (this.now.did(this, h)) return this.end(true);
      if (this.now.secs && this.t > this.now.secs) return this.end(false);
      if (this.slow && this.t > 4.5) this.lull(false);
      // Whoever is being chewed on does not want to hear about maps.
      if (h.near && !this.now.fight) {
        if (this.now.told) this.want.add(this.now.id);
        this.now = null;
        this.gone = 0.35;
        this.el.className = 'leave';
      }
      return;
    }
    if (this.gone > 0 || !this.app.settings.hints || named) return;
    const x = HINTS.find((x) => !this.known[x.id] && (x.fight || !h.near) && (this.want.has(x.id) || (!x.told && x.when(h, this))));
    // Whoever has found out alone needs nobody to say it.
    if (x) x.did(this, h) ? this.learn(x.id) : this.put(x, h);
  }
  /** All of them, for the menu. */
  list() {
    return HINTS.map((x) => `<div class="tip${this.known[x.id] ? ' known' : ''}"><span class="keys">${x.keys()}</span><div><h3>${x.id === 'move' ? 'Move and look' : esc(x.text)}</h3><p>${rich(more(x))}</p></div></div>`).join('');
  }
}
