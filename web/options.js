// Everything the player can choose: what it is called, what it can be, and what it does.
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;

export const DEFAULTS = {
  ease: 1, hints: 1, eyes: 1, patience: 0,
  quality: 2, adapt: 1, fov: 1, light: 1, fps: 0,
  master: 0.8, music: 0.7, effects: 0.8,
  sense: 1, invert: 0, stick: 1, flip: 0, rumble: 1, sprint: 0, block: 0,
  text: 0, shake: calm ? 0.3 : 1, flash: calm ? 0 : 1, peril: 0,
};

/** Numbers behind the steps. */
export const PATIENCE = [1, 1.5, 2];
export const TEXT = [1, 1.15, 1.3];

const pct = (v) => `${Math.round(v * 100)}%`;
const times = (v) => `\u00d7${(+v).toFixed(2)}`;
const pick = (key, name, choices, text) => ({ key, name, choices, text });
const slide = (key, name, min, max, step, show, text) => ({ key, name, min, max, step, show, text });

/** Tabs, each with its rows. */
export const OPTIONS = {
  Game: [
    pick('ease', 'Difficulty', ['Story', 'Normal', 'Hard'], ['Enemies hit half as hard and give you more time.', 'The way it is meant to be played.', 'Enemies hit harder and wait for nobody.']),
    pick('hints', 'Hints', ['Off', 'On'], 'Shows a key at the moment you first need it. All of them are listed under Hints.'),
    pick('eyes', 'Look at bosses', ['Off', 'On'], 'Locks on by itself when a boss appears.'),
    pick('patience', 'Time for Claude\u2019s lines', ['\u00d71', '\u00d71.5', '\u00d72'], 'How long a speech bubble stays before it goes.'),
  ],
  Graphics: [
    pick('quality', 'Graphics quality', ['Low', 'Medium', 'High', 'Ultra'], 'Changing this takes a few seconds.'),
    pick('adapt', 'Dynamic resolution', ['Off', 'On'], 'Draws fewer pixels for a moment when the picture would stutter.'),
    { key: 'full', name: 'Full screen', choices: ['Off', 'On'], text: 'The game fills the whole screen.' },
    slide('fov', 'Field of view', 0.8, 1.25, 0.05, (v) => `${Math.round((2 * Math.atan(Math.tan(0.5) * v * (innerWidth / innerHeight)) * 180) / Math.PI)}\u00b0`, 'How much you see to the left and right.'),
    slide('light', 'Brightness', 0.7, 1.4, 0.05, pct, 'For dark rooms and bright windows.'),
    pick('fps', 'Frame counter', ['Off', 'On'], 'Frames per second in the lower right corner.'),
  ],
  Sound: [
    slide('master', 'Master volume', 0, 1, 0.05, pct, 'Everything together.'),
    slide('music', 'Music', 0, 1, 0.05, pct, 'The score. It changes with where you are and what is after you.'),
    slide('effects', 'Effects', 0, 1, 0.05, pct, 'Swords, spells, steps, wind and voices.'),
  ],
  Controls: [
    slide('sense', 'Mouse sensitivity', 0.2, 3, 0.05, times, 'How far the view turns when the mouse moves.'),
    pick('invert', 'Invert vertical look', ['Off', 'On'], 'Mouse up looks down.'),
    slide('stick', 'Stick sensitivity', 0.4, 2, 0.05, times, 'How fast the right stick turns the view.'),
    pick('flip', 'Invert stick', ['Off', 'On'], 'Right stick up looks down.'),
    pick('rumble', 'Vibration', ['Off', 'On'], 'The gamepad shakes along with heavy blows.'),
    pick('sprint', 'Sprint', ['Hold', 'Toggle'], ['Runs as long as the key is held.', 'Hold the key for a moment and you keep running until you stop.']),
    pick('block', 'Guard', ['Hold', 'Toggle'], ['Guards as long as the button is held.', 'Press once to guard, again to stop.']),
  ],
  Accessibility: [
    pick('text', 'Text size', ['100%', '115%', '130%'], 'Everything written on the screen, menus included.'),
    slide('shake', 'Camera shake', 0, 1, 0.1, pct, 'How much the picture trembles with heavy blows.'),
    pick('flash', 'Flashes', ['Off', 'On'], 'Black and white drawings for an instant when a heavy blow lands.'),
    pick('peril', 'Danger colour', ['Red', 'Blue', 'Yellow'], 'The colour of the marks on the ground where it is about to hurt.'),
  ],
};
/** The explanation of one row, for what it is set to. */
export const says = (o, v) => (Array.isArray(o.text) ? o.text[+v] : o.text);
/** What the core has to know, in its own words. */
export const CORE = {
  ease: (v) => `ease ${v}`,
  eyes: (v) => `eyes ${v}`,
  patience: (v) => `patience ${PATIENCE[v] ?? 1}`,
  fov: (v) => `fov ${v}`,
  light: (v) => `light ${v}`,
  shake: (v) => `shake ${v}`,
  flash: (v) => `flash ${v}`,
  peril: (v) => `peril ${v}`,
};
