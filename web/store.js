// Where the recordings lie. Spawn has another place for them, see spawn/build.mjs.

/** One file of web/audio, as bytes. */
export async function read(name) {
  const r = await fetch(new URL(`./audio/${name}`, import.meta.url));
  if (!r.ok) throw new Error(`${name}: ${r.status}`);
  return new Uint8Array(await r.arrayBuffer());
}
