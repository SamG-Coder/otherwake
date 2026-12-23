// Works out sounds beside the game. Gets [first, step], sends one sound after another.
import { jobs, make } from './synth.js';

onmessage = ({ data: [first, step] }) => {
  const list = jobs();
  for (let i = first; i < list.length; i += step) {
    const r = make(list[i]);
    postMessage(r, r.data.map((d) => d.buffer));
  }
  postMessage(null);
};
