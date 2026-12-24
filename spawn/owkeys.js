// Every key the game may ask for, and the mouse. On the player's thing.
const KEYS = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((c) => "Key" + c).concat([..."0123456789"].map((c) => "Digit" + c), [..."0123456789"].map((c) => "Numpad" + c),
  ["NumpadEnter", "Space", "Enter", "Escape", "Backspace", "Delete", "Insert", "Home", "End", "PageUp", "PageDown", "ShiftLeft", "ShiftRight", "ControlLeft", "AltLeft", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Comma", "Period", "Slash", "Backslash", "Semicolon", "Quote", "BracketLeft", "BracketRight", "Minus", "Equal", "Backquote"]);
export const codes = KEYS;
export const schema = { ...Object.fromEntries(KEYS.map((k) => [k, "button"])), aim: "aim" };
export const starts = Object.fromEntries(KEYS.map((k) => [k, k]));
