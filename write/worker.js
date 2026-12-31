// The full checker, away from the page so that typing never waits for it. Everything is fetched from the folder this is
// in, once, and kept in the browser. The text comes from the page and goes nowhere else.
const FILES = ["checker-engine-eb96c7529e.gz","checker-layers-835c977b2a.gz","checker-table-488130e9c2.gz","checker-words-85d0ae9592.gz"];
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
const told = text => give(new TextEncoder().encode(text));

// Two of these run side by side, so that the rules never wait for the model. 'rules' answers the page. 'model'
// only reads what the first one sends. 'small' is the rules alone.
const PART = globalThis.name;
// How many pieces of words the model reads at once: some four sentences. With 256 it is no better, and a long
// paragraph is slow to write on; with 64 it begins to miss things.
const AT_ONCE = 96;
let other;

async function start(module) {
  // Parts that a browser would need for time and chance. Nothing calls them.
  const none = {};
  for (const { module: from, name } of WebAssembly.Module.imports(module)) (none[from] ??= {})[name] = () => { throw Error(name); };
  engine = (await WebAssembly.instantiate(module, none)).exports;
}

async function model() {
  const port = await met;
  const module = new Promise(done => { port.onmessage = event => done(event.data); });
  let next = null;
  // Only the newest is read: whatever waited while this was reading has been written over since.
  const read = () => {
    const { about, line, texts } = next;
    next = null;
    port.postMessage({ about, line, read: take(engine.read_all(...told(texts))) });
  };
  try {
    const [ready, layers, table, words] = await Promise.all([module, ...FILES.slice(1).map(file)]);
    await start(ready);
    if (take(engine.open(...give(layers), ...give(table), ...give(words), AT_ONCE))) throw Error('open');
    port.onmessage = event => {
      if (!next) setTimeout(() => { try { read(); } catch { port.postMessage({ help: 'part' }); } });
      next = event.data;
    };
    port.postMessage({ help: 'all' });
  } catch {
    port.postMessage({ help: 'part' });
  }
  forgetOld().catch(() => {});
}

async function rules() {
  const module = await WebAssembly.compile(await file(FILES[0]));
  await start(module);
  if (PART === 'small') return say('help', 'small');
  say('help', 'rules');
  other = await met;
  other.onmessage = ({ data }) => {
    if (data.help) return say('help', data.help);
    answer(() => `${data.about}\n${take(engine.check_all(...told(data.line), ...told(data.read)))}`);
  };
  // The same engine, made ready once for both.
  other.postMessage(module);
}

function answer(found) {
  try {
    say('found', found());
  } catch {
    say('help', 'failed');
  }
}

// The page gives each of the two one end of a line between them, and after that sends the rules its questions.
let meet;
const met = new Promise(done => { meet = done; });
onmessage = event => {
  if (typeof event.data !== 'string') return meet(event.data);
  const [what, ...rest] = event.data.split('\n');
  if (what === 'names') return engine.names(...told(rest.join('\n')));
  // "The window was broken", with who did it. When it fails, that is no reason to stop checking.
  if (what === 'turn') {
    let turned = '';
    try { turned = take(engine.turned(...told(rest.join('\n')))); } catch {}
    return say('turned', `${rest[1]}\n${turned}`);
  }
  if (what === 'passive') {
    let found = '';
    try { found = take(engine.passives(...told(rest.slice(1).join('\n')))); } catch {}
    return say('passives', `${rest[0]}\n${found}`);
  }
  const about = rest[0], line = rest.slice(1).join('\n');
  if (what === 'all') return other.postMessage({ about, line, texts: take(engine.texts(...told(line))) });
  answer(() => `${about}\n${take(engine.check(...told(line)))}`);
};

if (PART === 'model') model();
else rules().catch(() => say('help', 'failed'));
