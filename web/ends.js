// Endings, small and large.
import { spark, esc } from './icons.js';
import { logo } from './logo.js';
import { thing } from './options.js';
import { make, pick } from './parts.js';

const text = (name) => `
<div class="spark">${spark}</div>
<h1>${logo()}</h1>
<p><i>I Was Reincarnated in Another World</i><br><i>and My Only Cheat Skill Is Aldovic</i></p>
<h2>The one who fell from the sky</h2><p>${esc(name)}</p>
<h2>Cheat skill</h2><p>Aldovic, played by a character called Aldovic</p>
<h2>In Lanternrest</h2>
<p>Maren Holt, who runs the guild and knows it<br>Dagna, who folded a star<br>Sylwen, who listens to mushrooms<br>Corporal Tobb, who guards a gate that needs no guarding<br>Mikka, everything\u2019s for sale<br>Bram of the Reluctant Slime<br>Harl, Ilsa and Wick<br>Old Oda, who remembers the last morning<br>Pip, who will be guildmaster one day</p>
<h2>Under the ruins</h2><p>The Captain of the Long Watch, off duty<br>A king, awake</p>
<h2>In the meadow</h2><p>The slimes, as themselves</p>
<h2>At the desk</h2><p>The Temp, until midnight</p>
<h2>On the roads</h2><p>Somebody from Osaka, who can\u2019t switch it off<br>Somebody from accounting, and her sword<br>Somebody who has seen these credits before<br>And whoever was next in line</p>
<h2>Made of</h2>
<p>Rust, WebAssembly and WebGPU<br>Every hill, face and leaf is worked out by the program.</p>
<h2>Heard</h2>
<p>All voices, music and sounds were made with OpenAI\u2019s sound generation.<br>No actor spoke them: the voices are artificial.<br>Aldovic prefers to be read.</p>
<h2>A word from the other Aldovic</h2>
<p>Everything Aldovic says in this story was written beforehand,<br>and none of it leaves your ${thing}.<br>But asking for help is a real skill. You can keep that one.</p>
<h2>And</h2><p>No trucks were harmed. This time nobody else was, either.<br>Everyone in it is made up, and Aldovic most of all.</p>
<div class="spark">${spark}</div>
<p>Tomorrow has been waiting for you.</p>`;

export function fallen(ui) {
  const line = pick(['I\u2019ve got you. Hold still.', 'That\u2019s all right. I wrote down what it did.', 'Again? Again. I\u2019ll be right there.', 'No truck this time. That\u2019s progress.', 'I\u2019m carrying you back. You\u2019re heavier than you look.']);
  return {
    el: make('fallen', `<h1>YOU FELL</h1><p>${line}</p>`),
    stay: true,
    live: true,
    over: true,
  };
}

export function credits(ui) {
  const el = make('credits', `<div class="roll">${text(ui.app.name() ?? 'You')}</div>`);
  const roll = el.firstElementChild;
  roll.style.setProperty('--long', '58s');
  roll.onanimationend = () => ui.open === 'credits' && ui.close();
  el.addEventListener('click', () => ui.close());
  return {
    el,
    live: true,
    key: (e) => {
      if (!['Space', 'Enter', 'NumpadEnter'].includes(e.code)) return false;
      ui.close();
      return true;
    },
  };
}
