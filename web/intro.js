// How it begins: rain, a phone, two headlights. Then an office somewhere else,
// a shelf that is nearly empty, and one skill nobody had taken yet.
import { icon, spark, esc } from './icons.js';
import { fixed, touched } from './keys.js';

const NIGHT = [
  ['It was late, and it was raining.', 2600],
  ['You were looking at your phone.', 2300, 'buzz'],
  ['The light was green.', 1700],
  ['Somebody disagreed.', 1300],
];

const SHELF = [
  { name: 'Infinite Mana', text: 'Never run out of anything, ever.', pic: 'mana', gone: ['The last one went at nine.', 'A schoolboy from Osaka has it.', 'He already regrets nothing.'] },
  { name: 'Holy Sword', text: 'Cuts everything. Hums a little.', pic: 'sword', gone: ['Reserved for a chosen one.', 'You were not chosen. You were hit.', 'It would only have talked about destiny.'] },
  { name: 'Claude', text: 'Someone to ask.', pic: null },
];

/** Plays the beginning. Resolves to the name the player gave, or null when they went back. */
export function intro(app) {
  const el = document.createElement('div');
  el.className = 'screen intro';
  el.innerHTML = '<div class="lamp l"></div><div class="lamp r"></div><div class="line"></div><div class="stage"></div><div class="flash"></div><button class="skipper">' + fixed('Esc', 'Menu') + ' Skip</button>';
  document.getElementById('screens').append(el);
  const [line, stage, skipper] = ['.line', '.stage', '.skipper'].map((s) => el.querySelector(s));
  const { sound } = app;
  let go = null;
  let skipped = false;
  let over = false;

  /** Waits; a key or a click cuts it short unless `firm`. */
  const wait = (ms, firm) =>
    new Promise((done) => {
      const t = setTimeout(done, ms);
      go = firm ? null : () => (clearTimeout(t), done());
    });
  const nudge = () => {
    const g = go;
    go = null;
    g?.();
  };
  const leave = async (x) => {
    x.classList.add('leave');
    await wait(230, true);
    x.remove();
  };
  /** A window of the System with one button. */
  const window_ = (html, label) =>
    new Promise((done) => {
      const w = document.createElement('div');
      w.className = 'glass';
      w.innerHTML = `${html}<button class="btn main">${label}</button>`;
      stage.replaceChildren(w);
      sound.play('system');
      const b = w.querySelector('.btn');
      b.focus();
      b.onclick = async () => {
        b.onclick = null;
        sound.play('pick');
        await leave(w);
        done();
      };
      go = () => b.click();
    });

  const night = async () => {
    sound.extra.mood = 'none';
    sound.extra.rain = 0.9;
    await wait(900);
    for (const [text, ms, noise] of NIGHT) {
      if (skipped) return;
      line.textContent = text;
      line.classList.add('on');
      if (noise) setTimeout(() => !skipped && sound.play(noise), 700);
      await wait(ms);
      line.classList.remove('on');
      await wait(420, true);
    }
    if (skipped) return;
    el.classList.add('truck');
    sound.play('truck', 1);
    await wait(2700, true);
  };

  const shelf = () =>
    new Promise((done) => {
      const box = document.createElement('div');
      box.className = 'shelf';
      box.innerHTML = `<h2>Please choose one cheat skill<small>Stock is limited. It has been a busy night for trucks.</small></h2><div class="row">${SHELF.map(
        (s, i) => `<button class="skillcard ${s.pic ? 'sold' : 'claude'}" style="--d:${0.15 + i * 0.16}s" data-i="${i}">${s.pic ? icon(s.pic) : `<div class="big">${spark}</div>`}<h3>${s.name}</h3><p>${s.text}</p>${s.pic ? '<div class="stamp">SOLD OUT</div>' : ''}<div class="left">${s.pic ? '0 left' : '1 left'}</div></button>`
      ).join('')}</div>`;
      stage.replaceChildren(box);
      [0.15, 0.31, 0.47].forEach((t) => setTimeout(() => sound.play('swing', 0.5, 0, 1.5), t * 1000));
      const tries = [0, 0, 0];
      setTimeout(() => box.querySelector('.claude')?.focus({ focusVisible: true }), 900);
      box.onclick = async (e) => {
        const c = e.target.closest('.skillcard');
        if (!c || over) return;
        const i = +c.dataset.i;
        const s = SHELF[i];
        if (s.pic) {
          sound.play('deny');
          c.querySelector('p').textContent = s.gone[Math.min(tries[i]++, s.gone.length - 1)];
          c.classList.remove('no');
          c.style.animation = 'none';
          void c.offsetWidth;
          c.style.animation = '';
          c.classList.add('no');
          return;
        }
        box.onclick = null;
        sound.play('spell_learned');
        c.style.animation = 'none';
        c.style.transform = 'scale(1.14)';
        await wait(620, true);
        await leave(box);
        done();
      };
      go = null;
    });

  const naming = () =>
    new Promise((done) => {
      // No <form>: a page that shows the game in a frame may forbid sending one.
      const w = document.createElement('div');
      w.className = 'glass name';
      w.innerHTML = `<h3>SKILL ACQUIRED: CLAUDE</h3><p>&ldquo;Hello! I&rsquo;m Claude. I have never been a cheat skill before, so we can both be new at this.&rdquo;</p><p class="dimmed">What should I call you?</p><input maxlength="18" placeholder="Your name" aria-label="Your name" autocomplete="off" autocapitalize="words" enterkeyhint="done" spellcheck="false" value="${esc(app.name() ?? '')}"><button class="btn main">That&rsquo;s me</button>`;
      stage.replaceChildren(w);
      sound.play('talk_claude', 1.6);
      const input = w.querySelector('input');
      if (!touched()) {
        input.focus();
        input.select();
      }
      const take = async () => {
        if (over) return;
        over = true;
        sound.play('waystone');
        el.classList.add('warm');
        await wait(1700, true);
        done(input.value.trim());
      };
      w.querySelector('button').onclick = take;
      go = null;
    });

  const end = () => {
    delete sound.extra.mood;
    sound.extra.rain = 0;
    removeEventListener('keydown', key, true);
    el.classList.add('leave');
    setTimeout(() => el.remove(), 250);
  };
  const key = (e) => {
    if (e.key === 'Tab') return;
    e.stopImmediatePropagation();
    sound.wake();
    if (e.code === 'Escape') {
      e.preventDefault();
      skip();
    } else if (e.target instanceof HTMLInputElement) {
      if (e.key !== 'Enter' && !['Enter', 'NumpadEnter'].includes(e.code)) return;
      e.preventDefault();
      e.target.blur();
      stage.querySelector('.name button')?.click();
    } else if (!(e.target instanceof HTMLButtonElement) && ['Space', 'Enter', 'KeyE'].includes(e.code)) {
      e.preventDefault();
      nudge();
    } else if (/^Arrow/.test(e.code)) {
      const all = [...stage.querySelectorAll('button')];
      const at = all.indexOf(document.activeElement);
      all[(at + (/Right|Down/.test(e.code) ? 1 : -1) + all.length) % all.length]?.focus();
    }
  };
  let skip = () => {};
  addEventListener('keydown', key, true);
  el.addEventListener('click', (e) => {
    if (e.target.closest('.skipper')) skip();
    else if (!e.target.closest('button, input, .name')) nudge();
  });

  return new Promise((finish) => {
    (async () => {
      const jump = new Promise((r) => {
        skip = () => {
          skipped = true;
          nudge();
          r('skip');
        };
      });
      const story = (async () => {
        await night();
        if (skipped) return;
        el.classList.remove('truck');
        el.classList.add('hit');
        sound.extra.rain = 0;
        sound.play('boom', 0.9);
        await wait(2600, true);
        if (skipped) return;
        await window_('<h3>NOTICE</h3><p>You have <b>died</b>.</p><p class="dimmed">Cause: truck. (It usually is.)</p>', 'Oh.');
        if (skipped) return;
        await window_('<h3>REINCARNATION DESK</h3><p>Your application for <b>another world</b> has been approved.</p><p class="dimmed">You did not apply. It has been approved anyway. One cheat skill is included.</p>', 'Go on');
        if (skipped) return;
        await shelf();
      })();
      await Promise.race([story, jump]);
      skip = () => {};
      skipper.hidden = true;
      el.classList.remove('truck');
      sound.extra.rain = 0;
      const name = await naming();
      end();
      finish(name);
    })();
  });
}
