// Three places for three lives, in this browser. A save can also be taken along as a piece of text.
const PLACES = ['save', 'save2', 'save3'];
const SIGN = 'OTHERWAKE-';

const field = (text, k) => new RegExp(`^${k}=(.*)$`, 'm').exec(text)?.[1];
/** Only a text the core could go on from. */
const sound = (text) => typeof text === 'string' && field(text, 'v') === '1' && !!field(text, 'beat');

export class Saves {
  constructor(box) {
    this.box = box;
    const at = +box.get('slot');
    this.slot = at >= 0 && at < PLACES.length ? at : 0;
  }
  get(i) {
    const s = this.box.get(PLACES[i]);
    return s && sound(s.text) ? s : null;
  }
  all() {
    return PLACES.map((_, i) => this.get(i));
  }
  /** Where the last story was put down, or -1. */
  latest() {
    const all = this.all();
    let best = -1;
    all.forEach((s, i) => {
      if (s && (best < 0 || (s.when ?? 0) > (all[best].when ?? 0))) best = i;
    });
    return best;
  }
  /** The first empty place, or -1. */
  free() {
    return this.all().indexOf(null);
  }
  use(i) {
    this.slot = i;
    this.box.set('slot', i);
  }
  /** False if the browser keeps nothing. */
  put(text, more = {}, i = this.slot) {
    return this.box.set(PLACES[i], { text, name: field(text, 'name'), lvl: +field(text, 'lvl') || 1, ...more });
  }
  drop(i) {
    this.box.drop(PLACES[i]);
  }
}

/** A save as one long word. */
export function pack(s) {
  const bytes = new TextEncoder().encode(JSON.stringify([s.text, s.quest ?? '', s.at ?? '', Math.round(s.secs ?? 0)]));
  let out = '';
  for (const b of bytes) out += String.fromCharCode(b);
  return SIGN + btoa(out);
}
/** And back. Null if it is none. */
export function unpack(code) {
  try {
    const at = code.indexOf(SIGN);
    if (at < 0) return null;
    const raw = atob(code.slice(at + SIGN.length).replace(/[^A-Za-z0-9+/=]/g, ''));
    const [text, quest, place, secs] = JSON.parse(new TextDecoder().decode(Uint8Array.from(raw, (c) => c.charCodeAt(0))));
    if (!sound(text) || text.length > 20000) return null;
    return { text, more: { quest: String(quest ?? '').slice(0, 60), at: String(place ?? '').slice(0, 60), secs: +secs || 0 } };
  } catch {
    return null;
  }
}

export const lasted = (secs) => {
  const m = Math.floor((secs ?? 0) / 60);
  return m < 1 ? 'less than a minute' : m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')} min`;
};
export const ago = (when) => {
  if (!when) return '';
  const m = Math.round((Date.now() - when) / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m} ${m === 1 ? 'minute' : 'minutes'} ago`;
  const d = new Date(when);
  const time = `${d.getHours()}:${String(d.getMinutes()).padStart(2, '0')}`;
  if (d.toDateString() === new Date().toDateString()) return `today, ${time}`;
  return `${d.getDate()} ${['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'][d.getMonth()]}, ${time}`;
};
