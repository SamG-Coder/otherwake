// The untouched otherwake wasm in Node: no page, no graphics card. A made-up device notes what it is told.
import { readFileSync } from 'node:fs';
const count = {}, frame = []; let inFrame = false;
const hit = (k) => (count[k] = (count[k] || 0) + 1);
class Window {} class GPU {} globalThis.Window = Window; Object.setPrototypeOf(globalThis, Window.prototype); globalThis.window = globalThis.self = globalThis;
const lim = { maxTextureDimension1D: 8192, maxTextureDimension2D: 8192, maxTextureDimension3D: 2048, maxTextureArrayLayers: 256, maxBindGroups: 4, maxBindGroupsPlusVertexBuffers: 24, maxBindingsPerBindGroup: 1000, maxDynamicUniformBuffersPerPipelineLayout: 8, maxDynamicStorageBuffersPerPipelineLayout: 4, maxSampledTexturesPerShaderStage: 16, maxSamplersPerShaderStage: 16, maxStorageBuffersPerShaderStage: 8, maxStorageTexturesPerShaderStage: 4, maxUniformBuffersPerShaderStage: 12, maxUniformBufferBindingSize: 65536, maxStorageBufferBindingSize: 134217728, minUniformBufferOffsetAlignment: 256, minStorageBufferOffsetAlignment: 256, maxVertexBuffers: 8, maxBufferSize: 268435456, maxVertexAttributes: 16, maxVertexBufferArrayStride: 2048, maxInterStageShaderVariables: 16, maxColorAttachments: 8, maxColorAttachmentBytesPerSample: 32, maxComputeWorkgroupStorageSize: 16384, maxComputeInvocationsPerWorkgroup: 256, maxComputeWorkgroupSizeX: 256, maxComputeWorkgroupSizeY: 256, maxComputeWorkgroupSizeZ: 256, maxComputeWorkgroupsPerDimension: 65535, maxImmediateSize: 0 };
const thing = (name, extra = {}) => new Proxy(Object.assign(function () {}, extra), { get(t, k) { if (k in t && k !== 'name' && k !== 'length') return t[k]; if (k === 'then' || typeof k === 'symbol') return undefined; return (...a) => { hit(`${name}.${k}`); if (inFrame) frame.push([name, k]); if (k === 'getMappedRange') return new ArrayBuffer(a[1] ?? extra.size ?? 0); if (k === 'mapAsync' || k === 'onSubmittedWorkDone' || k === 'popErrorScope') return Promise.resolve(null); if (/^create|^begin|^finish|^getCurrentTexture/.test(k)) return thing(k.replace(/^(create|begin|get)/, ''), a[0] && typeof a[0] === 'object' ? { size: a[0].size, label: a[0].label ?? '' } : {}); }; }, set: (t, k, v) => ((t[k] = v), true) });
const queue = thing('Queue');
const device = thing('Device', { queue, limits: lim, features: new Set(), lost: new Promise(() => {}), label: '' });
const adapter = thing('Adapter', { limits: lim, features: new Set(), info: { vendor: '', architecture: '', device: '', description: '' }, requestDevice: async () => device });
const gpu = Object.assign(new GPU(), { requestAdapter: async () => adapter, getPreferredCanvasFormat: () => 'bgra8unorm', wgslLanguageFeatures: new Set() });
Object.defineProperty(globalThis, 'navigator', { value: { gpu }, configurable: true });
const canvas = { width: 1280, height: 720, getContext: () => thing('Context') };
const core = await import('../dist/otherwake.js');
const t = performance.now(), ms = () => Math.round(performance.now() - t);
core.initSync({ module: new WebAssembly.Module(readFileSync(new URL('../dist/otherwake_bg.wasm', import.meta.url))) });
const l = await core.Loader.start(canvas, 1280, 720, 2, 1);
for (let i = 0; i < core.parts(); i++) l.part(i, core.bake(i, 1));
console.log('parts made', ms()); l.paint(); while (l.chore()); const g = l.finish(); console.log('ready', ms());
const setup = { ...count }; for (const k in count) delete count[k];
for (let i = 0; i < 60; i++) { g.update(1 / 60); inFrame = i === 59; g.draw(1 / 60); inFrame = false; }
const t1 = performance.now(); for (let i = 0; i < 300; i++) { g.update(1 / 60); g.draw(1 / 60); } 
console.log('ms a frame, logic and draw list', ((performance.now() - t1) / 300).toFixed(2));
console.log('hud', g.hud(1280, 720).slice(0, 220)); console.log('setup kinds', Object.keys(setup).length, 'calls in one frame', frame.length, [...new Set(frame.map((x) => x.join('.')))].join(' '));
process.exit(0);
