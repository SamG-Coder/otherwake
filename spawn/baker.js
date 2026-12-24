// Makes the land, the leaves and the people away from the game's own thread.
import { initSync, bake } from "./otherwake.js";
let ready = false;
onmessage = ({ data }) => {
  try {
    if (!ready) { initSync({ module: data.module }); ready = true; }
    if (data.i === undefined) { postMessage({ ready: true }); return; }
    const bytes = bake(data.i, 1);
    postMessage({ i: data.i, bytes }, [bytes.buffer]);
  } catch (e) { postMessage({ failed: String(e) }); }
};
