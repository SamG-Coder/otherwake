<p align="center">
  <a href="https://samg-coder.github.io/otherwake/"><img src="docs/banner.jpg" width="100%" alt="Otherwake. The hero and the small flame called Aldovic stand above a green valley with a village, a lake and snowy mountains."></a>
</p>

<p align="center">
  <a href="https://samg-coder.github.io/otherwake/"><b>Play it in your browser</b></a>
  &nbsp;·&nbsp;
  <a href="https://samg-coder.github.io/otherwake/trailer.html"><b>Watch the trailer</b></a>
  &nbsp;·&nbsp;
  <a href="#controls">Controls</a>
  &nbsp;·&nbsp;
  <a href="#build-it-yourself">Build it yourself</a>
</p>

<p align="center">
  <a href="https://github.com/SamG-Coder/otherwake/actions/workflows/ci.yml"><img src="https://github.com/SamG-Coder/otherwake/actions/workflows/ci.yml/badge.svg" alt="Build, test, deploy"></a>
  <a href="https://samg-coder.github.io/otherwake/"><img src="https://img.shields.io/badge/play-in%20the%20browser-0c746d" alt="Play in the browser"></a>
  <img src="https://img.shields.io/badge/Rust-WebAssembly-3b4a6b" alt="Rust and WebAssembly">
  <img src="https://img.shields.io/badge/graphics-WebGPU-3b4a6b" alt="WebGPU">
  <img src="https://img.shields.io/badge/pictures%20and%20models-made%20by%20code-3b4a6b" alt="Pictures and models are made by code">
</p>

A rainy night, a phone, a truck. The truck stops in time. The parcel on it is addressed to you. At the
Reincarnation Desk you may pick one cheat skill, but the good ones are sold out. What is left is a small
flame called Aldovic. Then you wake up on a hill in another world, and it looks like an anime.

**Otherwake** is a third-person action RPG that runs in a browser tab. It is written in Rust, compiled to
WebAssembly and drawn with WebGPU. No picture, model or font is ever loaded: the landscape, the people and
the monsters are all worked out by code when the page opens. The music, the sounds and the voices are recordings
made with OpenAI's sound generation. No actor spoke them, and Aldovic is meant to be read.

<p align="center">
  <a href="https://samg-coder.github.io/otherwake/trailer.html"><img src="docs/preview.webp" width="100%" alt="Scenes from the game: a truck in the rain, a manga page, a run through poppies, a stone giant, sword fights, a small flame that is not for sale, a close-up of two eyes"></a>
  <br>
  <sub>Click the picture for the trailer, with sound. It was made before Aldovic had this name and this flame.</sub>
</p>

## What is in it

<table>
  <tr>
    <td width="50%"><img src="docs/opening.jpg" alt="A manga page in black, white and orange: a truck brakes in the rain, an eye opens wide, a red umbrella flies away. It says: It stopped. They usually don't."></td>
    <td width="50%"><img src="docs/parcel.jpg" alt="A violet gate with wolves around it stands in a meadow. The delivery slip next to it reads Torn Gate, somebody else's bad dream, folded up very small"></td>
  </tr>
  <tr>
    <td valign="top"><b>It begins with the last walk home.</b> Neon in the rain, a cat in a box, and a chat with Aldovic about superpowers. Then a manga page turns, and there is a queue.</td>
    <td valign="top"><b>Parcels from the Reincarnation Desk.</b> Returned cheat skills come down on small umbrellas. Shake one, listen, and decide whether to open it. There are 28 curses, gifts and events, and every curse has a bright side and a way out.</td>
  </tr>
  <tr>
    <td><img src="docs/others.jpg" alt="Five people stand and sit together on the village square in the evening, under strings of lanterns"></td>
    <td><img src="docs/collector.jpg" alt="A fight at night in which the whole world has turned black and white. A tall figure in a mask swings a sword"></td>
  </tr>
  <tr>
    <td valign="top"><b>You are not the only one.</b> Others were sent here too, and they did get the good skills: infinite mana without any aim, a holy sword that does not let go, a day that starts over. They wander through the valley and could use some help, and two of them will come along.</td>
    <td valign="top"><b>And one who got nothing.</b> The Collector borrows what others were given, very politely, and always returns it. One night he asks for Aldovic, and without Aldovic the colours are gone.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/fight.jpg" alt="A sword fight with goblins at night, with the path of the blade drawn as a bright crescent"></td>
    <td width="50%"><img src="docs/aldovic.jpg" alt="The window in which Aldovic turns a typed sentence into a spell"></td>
  </tr>
  <tr>
    <td valign="top"><b>Sword fights with timing.</b> Chains of blows, heavy strikes, parries, and dodges at the last moment that are answered with a counter. Blows land like drawn key frames.</td>
    <td valign="top"><b>A companion who writes spells.</b> Say what you want in your own words, such as "three ice lances that home in on them". Any mix of element, shape and behaviour becomes magic.</td>
  </tr>
  <tr>
    <td><img src="docs/resonance.jpg" alt="A close-up of the hero's eyes, one blue and one orange, above the word Resonance"></td>
    <td><img src="docs/king.jpg" alt="The Unwaking King stands before his throne, with his name in large letters"></td>
  </tr>
  <tr>
    <td valign="top"><b>Resonance.</b> Every clean blow, parry and late dodge brings you and Aldovic more into step. When the rings meet, you fight as one for twelve seconds.</td>
    <td valign="top"><b>A story in eight chapters.</b> Slimes, wolves, a stone warden, and a castle under the mountain with a king who has slept for four hundred years.</td>
  </tr>
  <tr>
    <td><img src="docs/village.jpg" alt="The square of the village of Lanternrest, with a fountain, market stalls and lanterns"></td>
    <td><img src="docs/spell.jpg" alt="Lances of ice fly across a forest path into a pack of wolves"></td>
  </tr>
  <tr>
    <td valign="top"><b>A valley to walk through.</b> A village with people to talk to, a forest, ruins and a lake, with day and night, weather, shops, a guild and a map.</td>
    <td valign="top"><b>Magic with a grammar.</b> Eight elements, twelve shapes and a handful of adjectives: bolts, lances, blasts, rain from the sky, chain lightning, wards, burning blades.</td>
  </tr>
</table>

The story should take about an hour. Around it there are levels and stats, titles, chests and bounties, and
fallen bosses that rise again as Echoes and fight for you. When it is over, rifts open in the valley. The game
saves by itself, in your browser. Everything that was ever in a parcel is listed in the System.

## Aldovic is a character, not a service

Aldovic is part of the story, and no AI service is behind the small flame. Everything it says and does is written into the game: there is
no network traffic, no account and no key, and it works offline. It still reads the situation, answers
typed questions, warns you of attacks and turns descriptions into spells.

Some things to say to it (press T, or tap the speech bubble):

- `three spears of ice that pierce everything`, `a storm around me that heals`, `make it bigger`
- `how do I beat this one?`, `what is it weak to?`, `where do I go?`, `show me the nearest chest`
- `what should I put my points into?`, `put them into strength`, `what should I buy?`, `call it Gerald`
- `who is the king?`, `what does the inscription say?`, `write a haiku`, `how many r's in strawberry?`

## Play

**[samg-coder.github.io/otherwake](https://samg-coder.github.io/otherwake/)**, in a browser with WebGPU:
on a computer with a reasonably modern graphics card, or on a recent phone or tablet. The download is about
2 MB; after that it takes a few seconds until the world is worked out.

- **On a computer** the whole story was tested in Edge and in Firefox on Windows. Chrome has the same engine
  as Edge. Safari has WebGPU too, but nobody has tried the game there yet.
- **On a phone or a tablet** the game notices by itself that it is played with fingers: there is an analog
  stick under the left thumb and everything else under the right one, and the graphics are lighter. It takes
  Safari on iOS 26 or iPadOS 26, or Chrome on Android 12 and later. So far that has been tested with phones
  imitated on a computer, not with a real one, so please [say so](https://github.com/SamG-Coder/otherwake/issues)
  if something is off on yours.

### Controls

| Key | What it does |
| --- | --- |
| W A S D, mouse | Walk, look around (the wheel zooms) |
| Left mouse | Strike, four times in a row; hold for a heavy blow, in the air for a plunge |
| Right mouse | Guard; just before a hit lands, it is a parry |
| Shift | Dodge, at the last moment for a counter; hold to sprint (C dodges too) |
| Space | Jump |
| X or middle mouse | Lock on to an enemy |
| E | Talk, take, open, touch |
| **T or Enter** | **Talk to Aldovic in your own words** |
| Q | Aldovic helps at once: heals, shields or shoots |
| R | Long Thought: time slows and weak points show |
| F | Bind what is left of a strong enemy, call it, send it back |
| **V** | **Resonance, once you and Aldovic are in step; V again ends it with one blow** |
| 1 2 3 4 | Cast a spell |
| H, Tab, M, Esc | Red Draught, the System, the map, pause |

All of these can be changed under Esc, Controls.

<details>
<summary>On a phone or a tablet</summary>

<p align="center"><img src="docs/touch.jpg" width="100%" alt="The game on a phone: an analog stick on the left, and on the right a large sword button with guard, dodge, jump and spells around it"></p>

| On the screen | What it does |
| --- | --- |
| Left thumb, anywhere on the left | The analog stick comes to it. A little is walking, more is running, past the ring is sprinting |
| Drag on the right | Look around; two fingers bring the view closer |
| Sword | Strike, four times in a row; hold for a heavy blow, in the air for a plunge |
| Shield, boot, arrow | Guard, dodge (hold to sprint), jump |
| Crosshair | Lock on to an enemy |
| The four squares | Cast a spell |
| Blue button | Talk, take, open, touch; it appears when there is something to do |
| Speech bubble, hexagon, map, bars | Talk to Aldovic in your own words, the System, the map, pause |
| The row at the bottom | Red Draught, Aldovic helps, Long Thought, Echo, Resonance |

Under Settings, Controls there are the size of the buttons, the speed of the view, and the stick for the
right thumb. From the home screen the game opens without the bars of the browser.

</details>

<details>
<summary>With a gamepad</summary>

A gamepad with the usual layout works too, menus included, and the labels on the screen change with it.
So far that has only been tried with a simulated gamepad, not with a real one.

| Button | What it does |
| --- | --- |
| Sticks | Walk, look around; left stick pressed: Resonance, right stick pressed: lock on |
| A, B, X, Y | Jump, dodge (hold to sprint), use, Red Draught |
| RT, LT, RB | Strike, guard, Aldovic helps |
| LB with A, B, X, Y | The four spells |
| D-pad | Up: Aldovic, with things to ask. Down: Echoes. Left: the System. Right: Long Thought |
| View, Menu | The map, pause |

</details>

## How it is made

```mermaid
flowchart LR
  subgraph wasm["Rust, compiled to WebAssembly"]
    core["<b>core</b><br>world, bodies, animation,<br>fights, story, Aldovic"]
    render["<b>render</b><br>wgpu and WGSL"]
    bridge["<b>web</b><br>the thin layer between"]
    core --> bridge
    core --> render --> bridge
  end
  subgraph page["Plain JavaScript"]
    ui["windows, HUD,<br>keys, touch, gamepad"]
    sound["sounds, music,<br>voices"]
  end
  bridge <--> ui
  bridge --> sound
  render ==> gpu(["WebGPU"])
  sound ==> audio(["Web Audio"])
```

| Part | What it holds |
| --- | --- |
| `crates/core` | The game itself, without any graphics API: terrain, meshes, bodies, animation, fights, story, Aldovic |
| `crates/render` | The renderer (wgpu): shadows, sky and clouds, ambient light, water, grass, fog, exposure |
| `crates/web` | The thin layer between the two and the page |
| `web` | The page: windows, HUD, touch controls, gamepad, sound and music, all of it plain JavaScript |
| `crates/serve` | The local server, reachable from this computer only |
| `crates/shot` | A tool that plays scripted scenes without a window and saves pictures |
| `site` | The trailer and its page, added when the game goes online |
| `spawn` | The bridge that runs the same game [on Spawn](https://www.spawn.co/@samgcoder/otherwake). After `./build.sh`, `node spawn/build.mjs <folder>` writes it into the clone of a Spawn game |

**The drawn look** comes from a few places in `crates/render/shaders`: `cel.wgsl` (flat light and shade on
figures), `face.wgsl` (eyes, brows and mouths, drawn anew for every pixel), `scene.wgsl` (ink lines and
auras), `fx.wgsl` (blasts, bolts and magic circles) and `lighting.wgsl` (the painted world).

**Aldovic** lives in `crates/core/src/game/aldovic`: `words.rs` reads what was typed, `mind.rs` and `extra.rs`
decide what it means and answer, `wits.rs` adds plans, memory, reminders, standing orders and games, `lore.rs` holds what Aldovic knows, and `../spell.rs` turns words into
magic.

**The opening** is in `crates/core/src/city.rs` (the street, the truck, the desk), `game/past.rs` (what happens
there) and `web/past.js` (the chat, the manga page, the form). Curses, gifts and events are in `game/fate.rs`, the
other reincarnated in `game/others.rs`, and what everybody says is in `game/script.txt`.

**The sound** is played by `web/sound.js` (effects and surroundings), `web/music.js` (the score, which changes with
what happens) and `web/voice.js` (who speaks). The recordings lie in `web/audio`. `tools/sound` holds the
descriptions they were made from, the cast, and `pack.mjs`, which cuts and packs them.

## Build it yourself

You need [Rust](https://rustup.rs) with the WebAssembly target, and wasm-bindgen in exactly this version:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
```

On Windows, double-click `play.cmd` or run it. It builds the game the first time, starts a tiny local
server and opens the browser. `.\play.cmd build` builds again after a change, `.\play.cmd --port 9000`
uses another port, and `.\play.cmd --no-open` leaves the browser alone.

Anywhere else:

```sh
sh build.sh
cargo run --release
```

`sh build.sh quick` makes a faster build for working on the game. For changes to the files in `web/`
alone, copying them to `dist/` is enough. `dist/` is the whole game: any web server with https can hand it
out (browsers allow WebGPU only there and on localhost).

### Tests

```sh
cargo test -p otherwake-core -p otherwake-render -p otherwake-serve
```

Among them are a test player who finishes the whole story, opens every parcel and wins every duel, hundreds of
questions for Aldovic, and a check of every shader. [GitHub Actions](.github/workflows/ci.yml) runs them for every change, together with Clippy
and the browser build. When all of it passes on `main`, the game goes online on GitHub Pages by itself.

## If something is wrong

- **"WebGPU is not available"**: update the browser and the graphics driver. On Linux, WebGPU may have to
  be switched on in the browser's flags. An iPhone or iPad needs version 26 of its system.
- **It is slow**: choose a lower picture quality under Esc, Settings, Graphics. The game also lowers its resolution
  by itself when it has to. On a laptop with two graphics chips, make sure that the browser uses the fast
  one (Windows: Settings, System, Display, Graphics).
- **The flashes are too much**: heavy blows show two black and white drawings for a moment, and the last
  blow of a Resonance a black picture with lines of light. Switch them off under Esc, Settings,
  Accessibility, "Flashes". They start switched off if your system asks for less motion.

## About

A fan project: the game is a bow to the isekai genre and its long titles. Its people, monsters, places and pictures are its own.
