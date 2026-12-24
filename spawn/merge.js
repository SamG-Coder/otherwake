// Turns the many indexed mesh draws of a pass into one plain draw per pipeline: every "instance" is a
// piece of at most 384 indices, and the vertex shader fetches indices and vertices itself.
(() => {
  const N = 384, W = 65536; // indices a piece, pieces a frame
  const M = (window.MERGE = { on: false, check: 0, out: [], pieces: 0, err: [] });
  const bufs = new WeakMap(), bgl = new WeakMap(), pll = new WeakMap(), bgs = new WeakMap(), mods = new WeakMap(), pipes = new WeakMap(), views = new WeakMap();
  const P = (C, k) => C.prototype[k];
  const raw = {}; for (const [C, ks] of [[GPUDevice, ['createBuffer', 'createTexture', 'createShaderModule', 'createBindGroup', 'createBindGroupLayout', 'createPipelineLayout', 'createRenderPipeline', 'createRenderPipelineAsync']], [GPURenderPassEncoder, ['setPipeline', 'setBindGroup', 'setVertexBuffer', 'setIndexBuffer', 'drawIndexed', 'draw', 'drawIndirect', 'end']], [GPUCommandEncoder, ['beginRenderPass']], [GPUTexture, ['createView']], [GPUQueue, ['submit', 'writeBuffer']]]) for (const k of ks) raw[k] = P(C, k);
  let dev = null, ring = null; const data = new Uint32Array(W * 4); let used = 0;
  const own = /^(models|bodies|model idx|body idx)$/;
  GPUDevice.prototype.createBuffer = function (d) { dev = this; if (own.test(d.label)) d = { label: d.label, size: d.size, usage: d.usage | GPUBufferUsage.STORAGE, mappedAtCreation: d.mappedAtCreation }; const b = raw.createBuffer.call(this, d); bufs.set(b, d.label); return b; };
  GPUDevice.prototype.createTexture = function (d) { const c = { label: d.label, size: d.size, format: d.format, usage: d.usage, mipLevelCount: d.mipLevelCount ?? 1, sampleCount: d.sampleCount ?? 1, dimension: d.dimension ?? '2d', viewFormats: d.viewFormats ?? [] }; if (/^(albedo|normal|surface|velocity|depth|shadow map)$/.test(d.label)) c.usage |= GPUTextureUsage.COPY_SRC; return raw.createTexture.call(this, c); };
  GPUTexture.prototype.createView = function (d) { const v = raw.createView.call(this, d); views.set(v, { t: this, layer: d?.baseArrayLayer ?? 0 }); return v; };
  GPUDevice.prototype.createShaderModule = function (d) { const m = raw.createShaderModule.call(this, d); mods.set(m, { code: d.code, label: d.label }); return m; };
  GPUDevice.prototype.createBindGroupLayout = function (d) { const l = raw.createBindGroupLayout.call(this, d); bgl.set(l, [...d.entries]); return l; };
  GPUDevice.prototype.createPipelineLayout = function (d) { const l = raw.createPipelineLayout.call(this, d); pll.set(l, [...d.bindGroupLayouts]); return l; };
  GPUDevice.prototype.createBindGroup = function (d) { const g = raw.createBindGroup.call(this, d); bgs.set(g, [...d.entries]); return g; };

  const get = { float32x3: (o) => `vec3f(mg_f(o+${o}u),mg_f(o+${o + 1}u),mg_f(o+${o + 2}u))`, float32x2: (o) => `vec2f(mg_f(o+${o}u),mg_f(o+${o + 1}u))`, snorm16x4: (o) => `vec4f(unpack2x16snorm(mg_v[o+${o}u]),unpack2x16snorm(mg_v[o+${o + 1}u]))`, unorm8x4: (o) => `unpack4x8unorm(mg_v[o+${o}u])`, snorm8x4: (o) => `unpack4x8snorm(mg_v[o+${o}u])`, uint8x4: (o) => `vec4u(mg_v[o+${o}u]&255u,(mg_v[o+${o}u]>>8u)&255u,(mg_v[o+${o}u]>>16u)&255u,mg_v[o+${o}u]>>24u)` };
  const names = ['pos', 'uv', 'normal', 'color', 'mat', 'joints', 'weights', 'hull'];
  let lay3 = null; const twins = new Map();
  const good = /^(solid|leafy|skin|ink|aura|solid shadow|leafy shadow|skin shadow)$/;
  function twin(device, d) {
    if (!good.test(d.label)) return null;
    const src = mods.get(d.vertex.module).code, vs = d.vertex.entryPoint, vb = [...d.vertex.buffers][0];
    const m = src.match(new RegExp(`@vertex\\s+fn\\s+${vs}\\(\\s*\\w+\\s*:\\s*(\\w+)\\s*\\)\\s*->\\s*(\\w+)`));
    const key = vs; let mod = twins.get(key);
    if (!mod) {
      const body = [...vb.attributes].map((a) => `v.${names[a.shaderLocation]}=${get[a.format](a.offset / 4)};`).join('');
      const code = src.replace(`@vertex fn ${vs}(`, `fn ${vs}(`) + `
@group(3) @binding(11) var<storage, read> mg_v: array<u32>;
@group(3) @binding(12) var<storage, read> mg_i: array<u32>;
@group(3) @binding(13) var<storage, read> mg_c: array<vec4u>;
fn mg_f(i: u32) -> f32 { return bitcast<f32>(mg_v[i]); }
@vertex fn mg_main(@builtin(vertex_index) vi: u32, @builtin(instance_index) ci: u32) -> ${m[2]} {
  let c = mg_c[ci];
  if (vi >= c.w) { var none: ${m[2]}; none.pos = vec4f(-2.0, -2.0, -2.0, 1.0); return none; }
  let o = (mg_i[c.x + vi] + c.y) * ${vb.arrayStride / 4}u;
  var v: ${m[1]}; v.inst = c.z; ${body}
  return ${vs}(v);
}`;
      mod = raw.createShaderModule.call(device, { label: 'merged ' + vs, code }); twins.set(key, mod);
      mod.getCompilationInfo().then((i) => i.messages.forEach((x) => x.type === 'error' && M.err.push(x.message)));
    }
    const ls = pll.get(d.layout);
    lay3 ??= raw.createBindGroupLayout.call(device, { entries: [...bgl.get(ls[3] ?? cas)].map((e) => e).concat([11, 12, 13].map((binding) => ({ binding, visibility: GPUShaderStage.VERTEX, buffer: { type: 'read-only-storage' } }))) });
    const f = d.fragment && { module: d.fragment.module, entryPoint: d.fragment.entryPoint, constants: d.fragment.constants, targets: [...d.fragment.targets] };
    return { fp: { label: 'merged ' + d.label, layout: raw.createPipelineLayout.call(device, { bindGroupLayouts: [ls[0], ls[1], ls[2], lay3] }), vertex: { module: mod, entryPoint: 'mg_main' }, primitive: d.primitive, depthStencil: d.depthStencil, multisample: d.multisample, ...(f ? { fragment: f } : {}) }, get() { return (this.p ??= raw.createRenderPipeline.call(device, this.fp)); } };
  }
  let cas = null;
  const note = (device, d, p) => { try { const l = pll.get(d.layout); if (l?.[3]) cas = l[3]; const t = twin(device, d); if (t) pipes.set(p, t); } catch (e) { M.err.push(d.label + ': ' + e.message); } return p; };
  GPUDevice.prototype.createRenderPipeline = function (d) { return note(this, d, raw.createRenderPipeline.call(this, d)); };
  GPUDevice.prototype.createRenderPipelineAsync = function (d) { return raw.createRenderPipelineAsync.call(this, d).then((p) => note(this, d, p)); };

  const g3s = new Map();
  /** One pass, replayed through the merger. */
  function play(pass, cmds) {
    const s = { v: null, i: null, g3: null, tw: null, start: 0 };
    const flush = () => { if (s.tw && used > s.start) { raw.setPipeline.call(pass, s.tw.get()); let m = g3s.get(s.g3) ?? g3s.set(s.g3, new Map()).get(s.g3); let g = m.get(s.v); if (!g) m.set(s.v, (g = raw.createBindGroup.call(dev, { layout: lay3, entries: [...bgs.get(s.g3), { binding: 11, resource: { buffer: s.v } }, { binding: 12, resource: { buffer: s.i } }, { binding: 13, resource: { buffer: ring } }] }))); raw.setBindGroup.call(pass, 3, g); raw.draw.call(pass, N, used - s.start, 0, s.start); raw.setBindGroup.call(pass, 3, s.g3); } s.start = used; };
    let cur = null;
    for (const [k, a] of cmds) {
      if (k === 'setPipeline') { flush(); s.tw = pipes.get(a[0]); cur = a[0]; if (!s.tw) raw.setPipeline.apply(pass, a); continue; }
      if (k === 'setVertexBuffer' || k === 'setIndexBuffer' || k === 'setBindGroup') { flush(); if (k === 'setVertexBuffer' && a[0] === 0) s.v = a[1]; if (k === 'setIndexBuffer') s.i = a[0]; if (k === 'setBindGroup' && a[0] === 3) s.g3 = a[1]; raw[k].apply(pass, a); continue; }
      if (k === 'drawIndexed' && s.tw) { const [n, inst = 1, first = 0, base = 0, fi = 0] = a; for (let q = fi; q < fi + inst; q++) for (let o = 0; o < n; o += N) { if (used >= W) { M.err.push('ring full'); break; } data.set([first + o, base, q, Math.min(N, n - o)], used++ * 4); } continue; }
      raw[k].apply(pass, a);
    }
    flush();
  }
  const kinds = ['setPipeline', 'setBindGroup', 'setVertexBuffer', 'setIndexBuffer', 'drawIndexed', 'draw', 'drawIndirect'];
  GPUCommandEncoder.prototype.beginRenderPass = function (d) { const p = raw.beginRenderPass.call(this, d); if ((d.label === 'g-buffer' || d.label === 'shadow') && (M.on || M.check)) p.__m = { enc: this, d, cmds: [] }; return p; };
  for (const k of kinds) GPURenderPassEncoder.prototype[k] = function (...a) { if (this.__m) { this.__m.cmds.push([k, a]); if (M.check && !M.on) raw[k].apply(this, a); } else raw[k].apply(this, a); };
  const later = [];
  GPURenderPassEncoder.prototype.end = function () {
    const m = this.__m; if (m && m.d.label === 'g-buffer') M.lastG = m; ring ??= raw.createBuffer.call(dev, { size: W * 16, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST });
    if (m && M.on) play(this, m.cmds);
    raw.end.call(this);
    if (!m || M.on || !M.check) return;
    // The same pass once more, merged, into pictures of its own, and then both next to each other.
    const twinOf = (view) => { const { t, layer } = views.get(view); const c = raw.createTexture.call(dev, { size: [t.width, t.height], format: t.format, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC }); return { t, layer, c }; };
    const cols = [...m.d.colorAttachments].map((c) => ({ a: c, ...twinOf(c.view) })), z = m.d.depthStencilAttachment, zt = twinOf(z.view);
    const p2 = raw.beginRenderPass.call(m.enc, { label: 'again', colorAttachments: cols.map((c) => ({ view: raw.createView.call(c.c), loadOp: c.a.loadOp, storeOp: 'store', clearValue: c.a.clearValue })), depthStencilAttachment: { view: raw.createView.call(zt.c), depthLoadOp: z.depthLoadOp, depthStoreOp: 'store', depthClearValue: z.depthClearValue } });
    play(p2, m.cmds); raw.end.call(p2);
    const size = { 'rgba8unorm-srgb': 4, rgb10a2unorm: 4, rgba8unorm: 4, rg16float: 4, depth32float: 4 };
    for (const c of [...cols, zt]) { const w = c.t.width, h = c.t.height, bpr = Math.ceil((w * size[c.t.format]) / 256) * 256; const pair = [[c.t, c.layer], [c.c, 0]].map(([t, l]) => { const b = raw.createBuffer.call(dev, { size: bpr * h, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ }); m.enc.copyTextureToBuffer({ texture: t, origin: [0, 0, l] }, { buffer: b, bytesPerRow: bpr }, [w, h]); return b; }); later.push({ name: `${m.d.label} ${c.t.label || c.t.format}`, w, h, bpr, pair, old: c.c, calls: m.cmds.filter((x) => x[0].startsWith('draw')).length }); }
  };
  /** ms the card needs for the g-buffer pass, the old way and merged. */
  M.bench = async () => {
    const m = M.lastG, K = 5, res = { old: [], merged: [] };
    const mk = (v) => { const { t } = views.get(v); return raw.createView.call(raw.createTexture.call(dev, { size: [t.width, t.height], format: t.format, usage: GPUTextureUsage.RENDER_ATTACHMENT })); };
    const cs = [...m.d.colorAttachments].map((c) => ({ view: mk(c.view), loadOp: 'clear', storeOp: 'store' })), z = mk(m.d.depthStencilAttachment.view);
    for (let r = 0; r < 24; r++) for (const kind of ['old', 'merged']) {
      await dev.queue.onSubmittedWorkDone(); const t = performance.now(); const e = dev.createCommandEncoder();
      for (let k = 0; k < K; k++) { const p = raw.beginRenderPass.call(e, { colorAttachments: cs, depthStencilAttachment: { view: z, depthLoadOp: 'clear', depthStoreOp: 'store', depthClearValue: 0 } }); if (kind === 'old') for (const [c, a] of m.cmds) raw[c].apply(p, a); else play(p, m.cmds); raw.end.call(p); }
      if (used) raw.writeBuffer.call(dev.queue, ring, 0, data, 0, used * 4); used = 0; raw.submit.call(dev.queue, [e.finish()]); await dev.queue.onSubmittedWorkDone(); if (r > 3) res[kind].push((performance.now() - t) / K);
    }
    const med = (l) => +l.sort((a, b) => a - b)[l.length >> 1].toFixed(2); return { old: med(res.old), merged: med(res.merged) };
  };
  GPUQueue.prototype.submit = function (l) {
    if (used) { raw.writeBuffer.call(this, ring, 0, data, 0, used * 4); M.pieces = used; }
    const r = raw.submit.call(this, l); used = 0;
    if (later.length) { M.check--; const now = later.splice(0); Promise.all(now.flatMap((x) => x.pair.map((b) => b.mapAsync(GPUMapMode.READ)))).then(() => { for (const x of now) { const [a, b] = x.pair.map((p) => new Uint32Array(p.getMappedRange())); let bad = 0, drawn = 0, big = 0, worst = 0; const fa = new Float32Array(a.buffer), fb = new Float32Array(b.buffer), isZ = /depth|shadow/.test(x.name), eight = /albedo|surface/.test(x.name); const blank = a[0]; for (let y = 0; y < x.h; y++) for (let i = 0; i < x.w; i++) { const k = (y * x.bpr) / 4 + i; if (a[k] !== b[k]) { bad++; let e = 0; if (isZ) e = Math.abs(fa[k] - fb[k]) / Math.max(fa[k], fb[k], 1e-9); else if (eight) for (let q = 0; q < 32; q += 8) e = Math.max(e, Math.abs(((a[k] >>> q) & 255) - ((b[k] >>> q) & 255))); else e = 0; if (e > (isZ ? 1e-4 : 2)) big++; worst = Math.max(worst, e); } if (a[k] !== blank) drawn++; } M.out.push([x.name, `${x.w}x${x.h}`, 'draws', x.calls, 'differ', bad, 'covered', drawn, 'visible', big, 'worst', +worst.toPrecision(3)]); x.pair.forEach((p) => p.destroy()); x.old.destroy(); } }, (e) => M.err.push(String(e))); }
    return r;
  };
})();
