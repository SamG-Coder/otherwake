// A graphics card that is not there. The game talks to it as to the real one; it only counts what it is told.
export const told = { calls: 0, draws: 0, passes: 0, bytes: 0, shaders: 0, pipelines: 0, textures: 0, buffers: 0 };
export const limits = { maxTextureDimension1D: 8192, maxTextureDimension2D: 8192, maxTextureDimension3D: 2048, maxTextureArrayLayers: 256, maxBindGroups: 4, maxBindGroupsPlusVertexBuffers: 24, maxBindingsPerBindGroup: 1000, maxDynamicUniformBuffersPerPipelineLayout: 8, maxDynamicStorageBuffersPerPipelineLayout: 4, maxSampledTexturesPerShaderStage: 16, maxSamplersPerShaderStage: 16, maxStorageBuffersPerShaderStage: 8, maxStorageTexturesPerShaderStage: 4, maxUniformBuffersPerShaderStage: 12, maxUniformBufferBindingSize: 65536, maxStorageBufferBindingSize: 134217728, minUniformBufferOffsetAlignment: 256, minStorageBufferOffsetAlignment: 256, maxVertexBuffers: 8, maxBufferSize: 268435456, maxVertexAttributes: 16, maxVertexBufferArrayStride: 2048, maxInterStageShaderVariables: 16, maxColorAttachments: 8, maxColorAttachmentBytesPerSample: 32, maxComputeWorkgroupStorageSize: 16384, maxComputeInvocationsPerWorkgroup: 256, maxComputeWorkgroupSizeX: 256, maxComputeWorkgroupSizeY: 256, maxComputeWorkgroupSizeZ: 256, maxComputeWorkgroupsPerDimension: 65535, maxImmediateSize: 0 };

// ---- What Spawn draws from: the game's own memory, kept where Spawn can read it.
const MB = 1 << 20;
export const kept = {
  models: new Uint32Array(48172656 / 4), 'model idx': new Uint32Array(14994576 / 4), bodies: new Uint32Array(60232272 / 4), 'body idx': new Uint32Array(40330704 / 4),
  instances: new Uint32Array(3 * MB / 4), joints: new Uint32Array(MB / 4), actors: new Uint32Array(MB / 8), nodes: new Uint32Array(192000 / 4), frame: new Float32Array(264), 'impostor info': new Float32Array(64), lights: new Float32Array(512), tiles: new Uint32Array(288),
  particles: new Float32Array(6000 * 16), ribbons: new Float32Array(24000 * 13), marks: new Float32Array(96 * 12), shapes: new Float32Array(160 * 20), 'shape verts': new Uint32Array(65536 * 9 / 4), 'shape idx': new Uint32Array(65536),
};
export const pics = {
  height: new Float32Array(2048 * 2048), 'terrain normal': new Uint16Array(2048 * 2048 * 2), biome: new Uint8Array(1024 * 1024 * 4),
  'leaf albedo 1': new Uint8Array(256 * 256 * 4 * 8), 'leaf albedo 4': new Uint8Array(32 * 32 * 4 * 8), 'leaf normal 1': new Uint8Array(256 * 256 * 4 * 8),
};
/** Pieces of 128 triangles: first index, first corner, whose, how many corners (and 65536 for ink). */
export const PIECE = 384;
export const props = new Uint32Array(4 * 24576), folk = new Uint32Array(4 * 16384);
/** Whose far picture stands where. */
/** Pieces of glowing shapes, as above. */
export const glows = new Uint32Array(4 * 6400);
export const distant = new Uint32Array(16384);
export const drawn = { props: 0, far: 0, folk: 0, land: 0, lost: 0, parts: 0, trails: 0, marks: 0, shapes: 0 };
/** What throws shadows, a part for each of the four pictures. A picture that is not made anew keeps its things as they were. */
export const SHADES = 4, REGION = { props: 12288, folk: 8192, far: 8192, land: 512, insts: 12288 };
export const casts = { props: new Uint32Array(4 * 4 * REGION.props), folk: new Uint32Array(4 * 4 * REGION.folk), far: new Uint32Array(4 * REGION.far), land: new Uint32Array(4 * 8 * REGION.land), insts: new Uint32Array(4 * 12 * REGION.insts) };
export const cast = Array.from({ length: 4 }, () => ({ props: 0, folk: 0, far: 0, land: 0, insts: 0, fresh: false }));
function copied(c, who) {
  const t = cast[c]; if (t.insts >= REGION.insts) { drawn.lost++; return -1; }
  const n = c * REGION.insts + t.insts++; casts.insts.set(kept.instances.subarray(who * 12, who * 12 + 12), n * 12); return n;
}
function keepShade(c, pipe, k, a) {
  const t = cast[c], pieces = (name, first, n, base, who, flag) => { for (let i = 0; i < n; i += PIECE) { if (t[name] >= REGION[name]) { drawn.lost++; return; } const o = (c * REGION[name] + t[name]++) * 4, l = casts[name]; l[o] = first + i; l[o + 1] = base; l[o + 2] = who; l[o + 3] = Math.min(PIECE, n - i) + flag; } };
  if (k === 'draw') { for (let i = 0; i < a[1]; i++) { const n = copied(c, (a[3] ?? 0) + i); if (n < 0 || t.far >= REGION.far) return; casts.far[c * REGION.far + t.far++] = n; } return; }
  const [n, many, first = 0, base = 0, from = 0] = a;
  if (pipe.label === 'terrain shadow') { const m = Math.min(many, REGION.land); casts.land.set(kept.nodes.subarray(from * 8, (from + m) * 8), c * REGION.land * 8); t.land = m; }
  else if (pipe.label === 'skin shadow') pieces('folk', first, n, base, from, 0);
  else for (let i = from; i < from + many; i++) { const w = copied(c, i); if (w >= 0) pieces('props', first, n, base, w, pipe.label === 'leafy shadow' ? 65536 : 0); }
}
const view8 = (a) => new Uint8Array(a.buffer, a.byteOffset, a.byteLength);
function keepBuffer(label, at, data, from, size) {
  const to = kept[label];
  if (!to) return;
  const src = ArrayBuffer.isView(data) ? view8(data).subarray((from ?? 0) * (data.BYTES_PER_ELEMENT ?? 1)) : new Uint8Array(data, from ?? 0), n = Math.min(size === undefined ? src.length : size * (data.BYTES_PER_ELEMENT ?? 1), to.byteLength - at);
  view8(to).set(src.subarray(0, n), at);
}
function keepPicture({ texture, mipLevel = 0, origin }, data, layout) {
  const to = pics[texture.label] ?? pics[`${texture.label} ${mipLevel}`];
  if (!to) return;
  const z = origin?.z ?? 0, src = view8(data).subarray(layout.offset ?? 0), one = to.byteLength / (texture.label.startsWith('leaf') ? 8 : 1);
  view8(to).set(src.subarray(0, one), z * one);
}
const put = (list, name, first, n, base, who, flag = 0) => {
  for (let i = 0; i < n; i += PIECE) {
    if (drawn[name] * 4 >= list.length) { drawn.lost++; return; }
    const o = drawn[name]++ * 4;
    list[o] = first + i; list[o + 1] = base; list[o + 2] = who; list[o + 3] = Math.min(PIECE, n - i) + flag;
  }
};
function keepDraw(pass, pipe, k, a) {
  if (pipe.label === 'fx') {
    if (k === 'drawIndexed') put(glows, 'shapes', a[2] ?? 0, a[0], a[3] ?? 0, a[4] ?? 0); else if (a[0] === 14) drawn.marks = a[1]; else if (a[0] === 4) drawn.parts = a[1]; else drawn.trails = a[0];
    return;
  }
  if (pass !== 'g-buffer') return;
  if (k === 'draw') {
    if (pipe.label !== 'impostor') return;
    for (let i = 0; i < a[1]; i++) if (drawn.far < distant.length) distant[drawn.far++] = (a[3] ?? 0) + i; else drawn.lost++;
    return;
  }
  const [n, many, first = 0, base = 0, from = 0] = a;
  if (pipe.label === 'terrain') drawn.land = many;
  else if (pipe.label === 'solid' || pipe.label === 'leafy') for (let i = from; i < from + many; i++) put(props, 'props', first, n, base, i);
  else if (pipe.label === 'skin' || pipe.label === 'ink') put(folk, 'folk', first, n, base, from, pipe.label === 'ink' ? 65536 : 0);
}

const count = (k, a) => {
  told.calls++;
  if (k.startsWith('draw')) told.draws++;
  else if (k === 'beginRenderPass' || k === 'beginComputePass') told.passes++;
  else if (k === 'writeBuffer') told.bytes += a[4] ?? a[2].byteLength;
  else if (k === 'createShaderModule') told.shaders++;
  else if (k === 'createRenderPipeline' || k === 'createComputePipeline') told.pipelines++;
  else if (k === 'createTexture') told.textures++;
  else if (k === 'createBuffer') told.buffers++;
};
/** Answers to every method; what is made by one is another such thing. */
function thing(own = {}) {
  const made = new Map();
  return new Proxy(own, {
    get(t, k) {
      if (k in t) return t[k];
      if (k === 'then' || typeof k === 'symbol') return undefined;
      let f = made.get(k);
      if (!f) made.set(k, (f = (...a) => {
        count(k, a);
        if (k === 'writeBuffer') { keepBuffer(a[0].label, a[1], a[2], a[3], a[4]); return; }
        if (k === 'writeTexture') { keepPicture(a[0], a[1], a[2]); return; }
        if (k === 'beginRenderPass' && a[0].label === 'g-buffer') drawn.props = drawn.far = drawn.folk = drawn.land = drawn.lost = drawn.parts = drawn.trails = drawn.marks = drawn.shapes = 0;
        if (k === 'beginRenderPass' && a[0].label === 'shadow') { const c = a[0].depthStencilAttachment.view.layer; Object.assign(cast[c], { props: 0, folk: 0, far: 0, land: 0, insts: 0, fresh: true }); return thing({ label: 'shadow', shade: c }); }
        if (k === 'createView') return thing({ label: t.label, layer: a[0]?.baseArrayLayer ?? 0 });
        if (k === 'setPipeline') { t.pipe = a[0]; return; }
        if ((k === 'draw' || k === 'drawIndexed') && t.shade >= 0) { keepShade(t.shade, t.pipe, k, a); return; }
        if (k === 'draw' || k === 'drawIndexed') { keepDraw(t.label, t.pipe, k, a); return; }
        if (k === 'getMappedRange') return new ArrayBuffer(a[1] ?? t.size ?? 0);
        if (k === 'mapAsync' || k === 'onSubmittedWorkDone' || k === 'popErrorScope') return Promise.resolve(null);
        if (/^(create|begin|finish|getCurrentTexture)/.test(k)) return thing({ size: a[0]?.size, label: a[0]?.label ?? '' });
      }));
      return f;
    },
  });
}
const device = thing({ queue: thing(), limits, features: new Set(), lost: new Promise(() => {}), label: '' });
const adapter = thing({ limits, features: new Set(), info: { vendor: '', architecture: '', device: '', description: '' }, requestDevice: async () => device });
const gpu = { requestAdapter: async () => adapter, getPreferredCanvasFormat: () => 'bgra8unorm', wgslLanguageFeatures: new Set() };
/** What the game takes for the browser. */
export const page = { Window: class {}, navigator: { gpu } };
export const canvas = (width, height) => ({ width, height, getContext: () => thing() });
