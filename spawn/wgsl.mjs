// Takes what is needed out of the game's own shaders and puts it into the words Spawn knows.
import { readFileSync } from 'node:fs';
const read = (f) => readFileSync(new URL(`../crates/render/shaders/${f}.wgsl`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
/** Everything at the top of a file: name -> text. */
function pieces(src) {
  src = src.replace(/\/\/[^\n]*/g, '');
  const out = new Map(); let i = 0;
  const head = /\s*((?:@\w+(?:\([^)]*\))?\s*)*)(fn|struct|const|var(?:<[^>]*>)?)\s+(\w+)/y;
  while (true) {
    head.lastIndex = i; const m = head.exec(src);
    if (!m) { const r = src.slice(i).trim(); if (r && r !== ';') { if (r[0] === ';') { i = src.indexOf(';', i) + 1; continue; } throw new Error('Do not understand: ' + r.slice(0, 80)); } break; }
    let j = head.lastIndex;
    if (m[2] === 'fn' || m[2] === 'struct') { j = src.indexOf('{', j); let d = 0; do { if (src[j] === '{') d++; if (src[j] === '}') d--; j++; } while (d); }
    else j = src.indexOf(';', j) + 1;
    const text = src.slice(m.index, j).trim().replace(/@(vertex|fragment|compute|workgroup_size\([^)]*\)|group\(\d+\)|binding\(\d+\)|location\(\d+\)|builtin\(\w+\)|interpolate\([^)]*\))\s*/g, '');
    out.set(m[3], { kind: m[2], text }); i = j;
  }
  return out;
}
const words = (t) => new Set(t.match(/[A-Za-z_]\w*/g));
/** The roots and all they need, every name with `ow_` before it. `own` replaces pieces of the game. */
export function carry(files, roots, own) {
  const all = new Map(); for (const [f, names] of files) {
    let src = read(f).replace(/textureSample\(leaf_albedo, samp_clamp, /g, 'leaf_a(').replace(/textureSample\(leaf_normal, samp_clamp, /g, 'leaf_n(')
      .replace('textureSampleGrad(imp_albedo, samp_clamp, uv, layer, dx, dy)', 'far_pic(uv, layer, dx, dy)').replace('textureSampleGrad(imp_normal, samp_clamp, uv, layer, dx, dy)', 'far_nor(uv, layer)')
      .replace('vec2f(x * turn * 0.5 + 0.5, 1.0 - y), i % 6, max(log2(px * 512.0 / w), 0.0)', 'sheet(vec2f(x * turn * 0.5 + 0.5, 1.0 - y), i % 6, 6.0), 0.0');
    // What the game reads from its own pictures of depth and colour, Spawn's picture has.
    if (f === 'fx' || f === 'water') src = src.replace(/textureLoad\(g_depth, vec2i\(v\.pos\.xy\), 0\)/g, 'depth_at(v.pos.xy * frame.size.zw)').replace(/textureLoad\(g_depth, vec2i\(([^;]*?) \* frame\.size\.xy\), 0\)/g, 'depth_at($1)')
      .replace(/textureLoad\(g_depth, px, 0\)/g, 'depth_at(v.uv)').replace(/textureLoad\(g_mat, [^;]*?, 0\)/g, 'vec4f(0.0)').replace('oct_dec(textureLoad(g_normal, px, 0).xy).y < 0.9', 'false')
      .replace(/textureSampleLevel\(scene, samp_clamp, (.*?), 0\.0\)\.rgb/g, 'seen($1)').replace('textureLoad(scene, px, 0).rgb', 'smoothed(v.uv)');
    // The lake looks through itself: what is under and around it has to be light again, not colours.
    if (f === 'water') { const i = src.indexOf('fn fs(v: VOut)'), j = src.indexOf('fn mirror('); if (i < 0 || j < i) throw new Error('water: no lake'); src = src.slice(0, i) + src.slice(i, j).replace('var under = seen(ruv)', 'var under = back(seen(ruv))').replace('refl = mix(refl, ssr.rgb,', 'refl = mix(refl, back(ssr.rgb),').replace(/return vec4f\(mix\(seen\(uv\), col, /, 'return vec4f(mix(seen(uv), onto(col), ') + src.slice(j); if (src.split('back(').length !== 3 || !src.includes('onto(col)')) throw new Error('water: the lake reads otherwise now'); }
    if (f === 'post') { src = src.replace(/\bseen\(/g, 'pen_at('); }
    // They come after the light has become the colours of the screen.
    if (f === 'water') src = src.replace('frame.fog_col.rgb * select(1.6, 1.0, still)', 'onto(frame.fog_col.rgb * select(1.6, 1.0, still))').replace('frame.ambient.rgb * 0.9', 'onto(frame.ambient.rgb) * 0.9')
      .replace('frame.ambient.rgb * 1.5 + min(behind, vec3f(on_screen() * 0.8))', 'onto(frame.ambient.rgb * 1.5) + min(behind, vec3f(0.8))').replace(/discard;/g, 'return vec4f(-1.0);');
    const must = (from, to) => { const was = src; src = src.replace(from, to); if (src === was) throw new Error(`${f}: not there: ${from}`); };
    if (f === 'scene' || f === 'impostor') { must(/frame\.shadow_mat\[cascade\.x\]/g, 'owSlices.mat[cast_c]'); src = src.replace(/(fn vs_(?:static|imp)_shadow\([^{]*\{\s*let i = )insts\[/g, '$1owCastInsts['); }
    // The light falls on each thing as it is drawn, so what is read from pictures of the screen has to go.
    if (f === 'lighting') {
      must(/let px = vec2i\(v\.pos\.xy\);[\s\S]*?let vdir = /, 'let ga = g.albedo; let gn = g.normal; let gm = g.mat; let ray = pos - frame.cam.xyz; let z = max(dot(ray, frame.cam_fwd.xyz), 0.01); let suv = clip_uv(frame.view_proj_clean * vec4f(pos, 1.0)); let spx = suv * frame.size.xy;\n  let vdir = ');
      must('fn fs(v: Full) -> @location(0) vec4f', 'fn fs(g: GBuf, pos: vec3f) -> vec4f'); must(/v\.uv/g, 'suv'); must(/v\.pos\.xy/g, 'spx'); must('ga.a * upsample_ao(px, z)', 'ga.a'); must('if (sh > 0.02 && !leaf) { sh *= contact(pos + n * 0.006, z, spx); }', ''); must('vec2u(suv * frame.tiles.xy)', 'vec2u(clamp(suv, vec2f(0.0), vec2f(0.999)) * frame.tiles.xy)');
    }
    if (f === 'cel') {
      must(/let q2 = clamp[\s\S]*?if \(over && near\) \{ lit \*= f\.extra; \}/, ''); must(/let far = view_z\([^;]*;/, 'let far = z;'); must('vec2u(uv * frame.tiles.xy)', 'vec2u(clamp(uv, vec2f(0.0), vec2f(0.999)) * frame.tiles.xy)');
    }
    // Every corner works out its own blade.
    if (f === 'grass') {
      must(/struct Args[^}]*\};/, ''); must(/@group[^;]*;/g, ''); must(/fn emit[\s\S]*?\n\}\n/, ''); must(/\bemit\((.*)\);/g, 'return $1;'); must(/return;/g, 'return Blade(vec4f(0.0), vec4f(0.0));');
      must(/fn (cs_\w+)\(@builtin\(global_invocation_id\) id: vec3u\)/g, 'fn $1(c: vec2f) -> Blade'); must(/ *if \(any\(vec2f\(id\.xy\)[^\n]*\n/g, ''); must(/ *let c = floor\(frame[^\n]*\n/g, '');
    }
    if (f === 'grass_draw') { must(/@group[^;]*;/g, ''); must(/blades\[ii\]/g, 'the_blade'); must(/o\.pos = frame\.view_proj \* /g, 'o.pos = '); }
    // Two files may use one name for different things.
    for (const [from, to] of Object.entries(names ?? {})) src = src.replace(new RegExp(`\\b${from}\\b`, 'g'), to);
    if (f === 'fx' || f === 'water') for (const [k, v] of pieces(src)) if (all.has(k) && all.get(k).text !== v.text) src = src.replace(new RegExp(`\\b${k}\\b`, 'g'), `${f}_${k}`);
    for (const [k, v] of pieces(src)) all.set(k, v);
  }
  for (const [k, v] of pieces(own)) all.set(k, v);
  const need = new Set(), go = (k) => { if (need.has(k)) return; need.add(k); const t = all.get(k).text; for (const w of words(t)) if (all.has(w) && w !== k && (all.get(w).kind !== 'fn' || new RegExp(`\\b${w}\\(`).test(t))) go(w); };
  for (const r of roots) { if (!all.has(r)) throw new Error('No such piece: ' + r); go(r); }
  need.delete('samp'); need.delete('samp_clamp'); need.delete('scene');
  let text = [...all].filter(([k]) => need.has(k)).map(([, v]) => (v.kind === 'fn' ? '@diagnostic(off, derivative_uniformity) ' : '') + v.text).filter((t) => !/^var [\w]+: texture/.test(t)).join('\n');
  text = text.replace(/\b[A-Za-z_]\w*\b/g, (w) => (w === 'samp' ? 'repeatSampler' : w === 'samp_clamp' ? 'linearSampler' : need.has(w) && !/^ow[A-Z]/.test(w) ? 'ow_' + w : w));
  return text;
}
