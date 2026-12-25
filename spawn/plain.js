/** Base64 back into bytes. */
export function plain(text) {
  const of = new Uint8Array(256).fill(255), out = new Uint8Array((text.length * 3) >> 2);
  [..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"].forEach((c, i) => (of[c.charCodeAt(0)] = i));
  let n = 0, have = 0, bits = 0;
  for (let i = 0; i < text.length; i++) {
    const v = of[text[i]];
    if (v === 255) continue;
    bits = ((bits << 6) | v) & 0xffffff; have += 6;
    if (have >= 8) { have -= 8; out[n++] = (bits >> have) & 255; }
  }
  return out.subarray(0, n);
}
