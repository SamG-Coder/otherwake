// Makes characters away from the main thread.
import init, { bake } from './otherwake.js';

onmessage = async ({ data }) => {
  if (data.module) {
    await init({ module_or_path: data.module });
    postMessage({ ready: true });
  } else {
    const bytes = bake(data.i, data.rough);
    postMessage({ i: data.i, bytes }, [bytes.buffer]);
  }
};
