// The full checker, away from the page so that typing never waits for it. Everything is fetched from the folder this is
// in, once, and kept in the browser. The text comes from the page and goes nowhere else.
const FILES = ["checker-engine-972965b2e9.gz","checker-layers-835c977b2a.gz","checker-table-488130e9c2.gz","checker-words-85d0ae9592.gz"];
let engine;

async function file(name) {
  // A page without https has no such place to keep it, and then the browser's own memory has to do.
  const kept = globalThis.caches && await caches.open('checker').catch(() => null);
  let answer = await kept?.match(name);
  const had = Boolean(answer);
  answer ??= await fetch(name);
  if (!answer.ok) throw Error(name);
  const bytes = new Uint8Array(await answer.arrayBuffer());
  // Nobody waits for it to be kept.
  if (!had) kept?.put(name, new Response(bytes)).catch(() => {});
  // Some servers unpack it on the way.
  if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return bytes;
  return new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
}
async function forgetOld() {
  const kept = await globalThis.caches?.open('checker');
  for (const old of await kept?.keys() || []) if (!FILES.some(name => old.url.endsWith(name))) kept.delete(old);
}

function give(bytes) {
  const place = engine.room(bytes.length);
  new Uint8Array(engine.memory.buffer, place, bytes.length).set(bytes);
  return [place, bytes.length];
}
function take(place) {
  const long = new DataView(engine.memory.buffer).getUint32(place, true);
  const text = new TextDecoder().decode(new Uint8Array(engine.memory.buffer, place + 4, long));
  engine.done(place, long);
  return text;
}
const say = (what, text) => postMessage({ what, text });

async function start() {
  const module = await WebAssembly.compile(await file(FILES[0]));
  // Parts that a browser would need for time and chance. Nothing calls them.
  const none = {};
  for (const { module: from, name } of WebAssembly.Module.imports(module)) (none[from] ??= {})[name] = () => { throw Error(name); };
  engine = (await WebAssembly.instantiate(module, none)).exports;
  if (globalThis.location?.hash === '#small') return say('help', 'small');
  say('help', 'rules');
  try {
    const [layers, table, words] = await Promise.all(FILES.slice(1).map(file));
    const wrong = take(engine.open(...give(layers), ...give(table), ...give(words), globalThis.location?.hash === '#light'));
    say('help', wrong ? 'part' : 'all');
  } catch {
    say('help', 'part');
  }
  forgetOld().catch(() => {});
}
start().catch(() => say('help', 'failed'));

onmessage = event => {
  const [what, ...rest] = event.data.split('\n');
  const bytes = new TextEncoder().encode(rest.slice(what === 'names' ? 0 : 1).join('\n'));
  try {
    if (what === 'names') return engine.names(...give(bytes));
    say('found', `${rest[0]}\n${take(engine.check(...give(bytes), what === 'all'))}`);
  } catch {
    say('help', 'failed');
  }
};
