// Stands where the game's own loader stood: the world is built by Spawn's side, and handed over.
export class NoWebGPU extends Error {}
export const link = { raise: null, quality: 2, ease: 1, life: 0 };
export const boot = (canvas, quality, scale, progress, game) => { link.quality = quality; link.ease = scale; return game ? Promise.resolve({ game, buttons: link.names }) : link.raise(progress); };
