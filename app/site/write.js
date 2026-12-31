// What Blood cannot reach by itself: the text box, the light behind the words, places on the screen, the voice, files,
// and the worker the checker runs in. Nothing is decided here.

const at = id => document.getElementById(id);
const touch = matchMedia('(pointer: coarse)');
const smooth = matchMedia('(prefers-reduced-motion: no-preference)');
// Every element that Blood drew sends to the same place.
let tell = () => {};

// Light behind the words: what may be wrong, what is looked for, and what is read aloud.
// An older browser has none. Then a tap on the word still helps.
const lights = {};
if ('highlights' in CSS) for (const name of ['hit', 'now', 'sentence', 'spoken', 'spelling', 'grammar', 'marks', 'doubt', 'passive', 'open']) CSS.highlights.set(name, lights[name] = new Highlight());
const lit = new WeakMap();
const part = (line, start, end) => ({ startContainer: line.firstChild, startOffset: +start, endContainer: line.firstChild, endOffset: +end });
function unlight(line) { for (const [name, range] of lit.get(line) || []) lights[name].delete(range); }
function light(line) {
  unlight(line);
  if (!lights.spelling) return;
  const marks = line.dataset.marks.split('\n').filter(Boolean).map(mark => mark.split(' '));
  const before = lit.get(line)?.length;
  const ranges = marks.map(([start, end, name]) => [name, new StaticRange(part(line, start, end))]);
  for (const [name, range] of ranges) lights[name].add(range);
  lit.set(line, ranges);
  if (opened?.line === line) openWord(line, opened.start, opened.end);
  if (ranges.length && !before && smooth.matches) line.animate({ opacity: [0, 1] }, 400);
}
// The word that the help is about has a thicker wave, in place of its own.
let opened = null;
function openWord(line, start, end) {
  closeWord();
  opened = { line, start, end };
  lightOnly('open', line, start, end);
  opened.own = (lit.get(line) || []).find(([, range]) => range.startOffset === +start && range.endOffset === +end);
  if (opened.own) lights[opened.own[0]].delete(opened.own[1]);
}
// A word that is right, or can be, is lit, but gets no wave.
function colourOpen(hue) {
  const { style } = at('under');
  style.setProperty('--open', `var(--${hue})`);
  style.setProperty('--wave', hue === 'ask' || hue === 'doubt' ? 'transparent' : `var(--${hue})`);
}
function closeWord() {
  // Drawn again since, the line has other marks.
  if (opened?.own && lit.get(opened.line)?.includes(opened.own)) lights[opened.own[0]].add(opened.own[1]);
  opened = null;
  lightOnly('open');
}
function lightOnly(name, line, start, end) {
  lights[name]?.clear();
  if (line) lights[name]?.add(new StaticRange(part(line, start, end)));
}

// Where a part of a line is on the screen.
function rectOf(line, start, end) {
  if (!line.firstChild) return line.getBoundingClientRect();
  const range = new Range(), all = line.firstChild.length;
  range.setStart(line.firstChild, Math.min(start, all));
  range.setEnd(line.firstChild, Math.min(end, all));
  const rects = range.getClientRects();
  return rects.length ? rects[rects.length - 1] : line.getBoundingClientRect();
}
// The line that has this place in the whole text, and the place in it.
function lineAt(place) {
  for (const line of at('under').children) {
    if (place <= line.textContent.length) return [line, place];
    place -= line.textContent.length + 1;
  }
  return [at('under').lastElementChild, 0];
}
// The part of the screen that is free: not under the keyboard, and not under the tools.
function free() {
  const view = visualViewport, bar = at('tools').getBoundingClientRect(), checks = at('checks')?.getBoundingClientRect();
  // At the top the checks are part of the tools, and at the foot they lie over the text.
  const over = checks?.top > innerHeight / 2 ? checks.height + 12 : 0;
  return { top: Math.max(view.offsetTop, bar.bottom) + 8, bottom: view.offsetTop + view.height - 8 - over, height: view.height };
}
// What was found stands in the margin where there is one, with the help under it.
function placeSide() {
  const sheet = at('sheet').getBoundingClientRect(), side = document.documentElement.clientWidth - sheet.right;
  document.documentElement.toggleAttribute('data-side', side >= MARGIN);
  document.documentElement.style.setProperty('--side', `${Math.round(sheet.right + 14)}px`);
  return side;
}
const MARGIN = 308;
// How much of the page is behind the keyboard.
function placeFoot() {
  const view = visualViewport, foot = Math.max(0, document.documentElement.clientHeight - view.offsetTop - view.height);
  document.documentElement.style.setProperty('--foot', `${foot}px`);
  return foot;
}
function bringIn(rect) {
  const room = free();
  if (rect.top < room.top || rect.bottom > room.bottom) scrollBy(0, rect.top - room.top - (room.bottom - room.top) / 3);
}

// The line that is written stays at one height, with room under it.
let resting = 0;
function follow(line, place) {
  const rect = rectOf(line, place, place), height = visualViewport.height;
  const most = Math.min(height * 0.85, free().bottom - visualViewport.offsetTop, Math.max(height * 0.62, resting));
  if (rect.bottom > most) scrollBy(0, rect.bottom - most);
  else if (rect.top < free().top) scrollBy(0, rect.top - free().top);
}
// The text before the last step, the text that a row of undos began with, and one that was left for another.
let before = '', tip = null, left = null;
let writing = null;
function dim() {
  if (!writing?.isConnected || !at('desk').classList.contains('focus')) return;
  at('sheet').style.setProperty('--from', `${writing.offsetTop}px`);
  at('sheet').style.setProperty('--to', `${writing.offsetTop + writing.offsetHeight}px`);
}

// The help stands in the margin beside its word, or under it, or over it. On a small window it is a sheet above the keyboard.
function placeHelp() {
  const help = at('help'), line = help && at(`line-${help.dataset.line}`);
  if (!line) return;
  const { start, end, hue } = help.dataset;
  openWord(line, start, end);
  colourOpen(hue);
  const view = visualViewport, sheet = at('sheet').getBoundingClientRect();
  const low = view.width < 600 || view.height < 520;
  help.toggleAttribute('data-low', low);
  help.style.cssText = '';
  if (low) {
    help.style.maxHeight = `${view.height * 0.6}px`;
    help.style.bottom = `${placeFoot()}px`;
    const word = rectOf(line, start, end), top = help.getBoundingClientRect().top - 12;
    if (word.bottom > top) scrollBy(0, word.bottom - top);
    else if (word.top < free().top) scrollBy(0, word.top - free().top);
    return;
  }
  bringIn(rectOf(line, start, end));
  const word = rectOf(line, start, end), room = free(), top = at('sheet').getBoundingClientRect().top;
  const side = placeSide();
  if (side >= MARGIN) help.style.width = `${Math.min(312, side - 28)}px`;
  const high = help.offsetHeight, wide = help.offsetWidth;
  if (side >= MARGIN) {
    const under = at('checks')?.getBoundingClientRect().bottom + 12 || 0;
    help.style.left = `${sheet.width + 14}px`;
    help.style.top = `${Math.max(room.top, under, Math.min(word.top - 12, room.bottom - high)) - top}px`;
    return;
  }
  const under = word.bottom + 12, over = word.top - 12 - high;
  const y = under + high <= room.bottom ? under : over >= room.top ? over : under;
  help.style.top = `${y - top}px`;
  help.style.left = `${Math.max(12, Math.min(word.left - sheet.left - 12, sheet.width - wide - 12))}px`;
  if (y === under && under + high > room.bottom) scrollBy(0, under + high - room.bottom);
}

// The button for other words: beside its word where there is a margin, and else at the foot, over the keyboard.
function placeNear() {
  const near = at('near'), line = near && at(`line-${near.dataset.line}`);
  if (!line) return;
  placeFoot();
  if (placeSide() < MARGIN) return void (near.style.top = '');
  const word = rectOf(line, near.dataset.start, near.dataset.end), high = near.offsetHeight;
  const under = at('checks')?.getBoundingClientRect().bottom + 12 || 0;
  near.style.top = `${Math.max(under, (word.top + word.bottom - high) / 2) + scrollY}px`;
}

// The list of all that was found: the open one is at its top, and the text shows the same place.
function placeReview() {
  const list = at('review'), { line: id, start, end, hue } = list.dataset, line = id && at(`line-${id}`);
  if (!line) return closeWord();
  openWord(line, start, end);
  colourOpen(hue);
  placeFoot();
  const word = `${id} ${start}`;
  if (list.open === word) return;
  list.open = word;
  const now = list.querySelector('.now'), all = list.querySelector('ol');
  if (now) all.scrollTo({ top: now.offsetTop - all.offsetTop, behavior: smooth.matches ? 'smooth' : 'auto' });
  const rect = rectOf(line, start, end), room = free();
  // On a small window the list is at the foot, and the text is read above it.
  const foot = list.getBoundingClientRect(), low = foot.width > innerWidth / 2;
  if (low) room.bottom = foot.top - 12;
  if (rect.top < room.top || rect.bottom > room.bottom) scrollBy({ top: rect.top - (room.top + room.bottom) / 2, behavior: smooth.matches ? 'smooth' : 'auto' });
}

// Where the caret was once the changed parts are as long as they are now.
function moved(caret, moves) {
  let shift = 0;
  const numbers = moves.split(' ').map(Number);
  for (let i = 0; i + 2 < numbers.length; i += 3) {
    const [start, end, long] = numbers.slice(i, i + 3);
    if (caret < start || (caret === start && start !== end)) break;
    // In a word that was changed: after it, so that what is written next does not land inside it.
    if (caret < end) return start + shift + long;
    shift += long - (end - start);
  }
  return caret + shift;
}

let told = '', putting = false;
function tellPlace(box, what = 'at') {
  const place = `${box.selectionStart} ${box.selectionEnd} ${Math.round(scrollY)} ${document.activeElement === box ? 'text' : 'away'}`;
  if (what === 'at' && place === told) return;
  told = place;
  tell(what, place);
}
// Which lines can be seen: they are read before the rest. Halving finds them, also among thousands.
function tellSeen() {
  const lines = at('under').children, room = free();
  const firstBelow = height => {
    let low = 0, high = lines.length;
    while (low < high) {
      const middle = (low + high) >> 1;
      if (lines[middle].getBoundingClientRect().bottom > height) high = middle; else low = middle + 1;
    }
    return low;
  };
  const first = firstBelow(room.top), last = Math.min(firstBelow(room.bottom), lines.length - 1);
  if (lines[first]) tell('seen', `${lines[first].id.slice(5)} ${last - first + 1}`);
}
// Two fingers make the text bigger or smaller, not the whole page. The line between them stays between them.
let apart = 0, held = null;
function pinch(event) {
  if (event.touches.length !== 2) return void (apart = 0);
  const [one, two] = event.touches, now = Math.hypot(one.clientX - two.clientX, one.clientY - two.clientY);
  if (event.type === 'touchstart' || !apart) return void (apart = now);
  if (now < apart * 1.2 && now > apart / 1.2) return;
  const middle = (one.clientY + two.clientY) / 2;
  const line = document.elementsFromPoint((one.clientX + two.clientX) / 2, middle).find(each => each.parentElement === at('under'));
  const box = line?.getBoundingClientRect();
  held = box?.height ? { line, middle, part: (middle - box.top) / box.height } : null;
  // At the biggest and the smallest nothing changes, and then nothing may move later on.
  const mine = held;
  setTimeout(() => { if (held === mine) held = null; }, 1000);
  tell('pinch', now > apart ? 'bigger' : 'smaller');
  apart = now;
}
function keepHeld() {
  if (!held) return;
  const { line, middle, part } = held, box = line.getBoundingClientRect();
  held = null;
  scrollBy(0, box.top + part * box.height - middle);
}
function tellText(box) {
  told = `${box.selectionStart} ${box.selectionEnd} ${Math.round(scrollY)} text`;
  lightOnly('now');
  tell('typed', `${box.selectionStart}\n${box.value}`);
}
function choose(box, start, end) {
  box.focus({ preventScroll: true });
  box.setSelectionRange(start, end);
}

// The page as a program of its own: what the browser gave us to ask with. On an iPhone people do it themselves.
let install = null;
const canInstall = () => tell('install', install ? 'ask' : navigator.standalone === false ? 'apple' : '');
// Who writes with the keys alone always has something in hand: what is opened from a button gets the keys, and when the thing
// that had them goes away, the next one like it or the text does.
let keyed = false, listed = false;
const first = part => part?.querySelector('.doer .offers button') ?? part?.querySelector('input, button:not([disabled]), a[href]');
function keepKeys() {
  addEventListener('keydown', event => { if (!['Shift', 'Control', 'Alt', 'Meta'].includes(event.key)) keyed = true; }, true);
  addEventListener('pointerdown', () => { keyed = false; }, true);
  addEventListener('focusin', event => { listed = !!event.target.closest('#review'); });
  let had = null;
  new MutationObserver(() => {
    const open = document.querySelector('#panel, #review, .doer'), now = document.activeElement, came = open && open !== had;
    had = open;
    if (!keyed) return;
    if (came && !open.contains(now) && (now !== at('text') || open.matches('.doer'))) first(open)?.focus();
    else if (now === document.body) handOn();
  }).observe(at('desk'), { childList: true, subtree: true });
}
// From one in the list to the next, and from anything else back to the text.
function handOn() {
  const next = first(document.querySelector('#review .now')) ?? first(document.querySelector('#review, #panel, .doer'));
  if (next) next.focus({ preventScroll: true });
  else if (!touch.matches) at('text').focus({ preventScroll: true });
}

addEventListener('beforeinstallprompt', event => { event.preventDefault(); install = event; canInstall(); });
addEventListener('appinstalled', () => { install = null; canInstall(); });
if (location.protocol !== 'file:') navigator.serviceWorker?.register('offline.js').catch(() => {});
// Whoever installed it means to keep what is in it: then the browser does not clear it away for room.
// Penpal lived here once. A page that was kept from then still opens, with the texts in it: they can come along.
if (location.hostname === 'mmichelli.github.io') fetch('/easy-to-mix-up/moved.txt', { cache: 'no-store' })
  .then(answer => { if (answer.ok) location.replace('/easy-to-mix-up/write/'); }).catch(() => {});
if (matchMedia('(display-mode: standalone)').matches) navigator.storage?.persist?.().catch(() => {});

let voice = 0;
const speaks = 'speechSynthesis' in window;
// Inside the app for Android this page has somebody to talk to: see android/.
const app = window.penpal;
const orders = {
  // Changes a part of the text as if it was typed, so the browser's own undo still works.
  put(box, [start, end, moves, ...rest]) {
    const text = rest.join('\n'), caret = box.selectionStart, had = document.activeElement, inList = keyed && listed;
    putting = true;
    choose(box, +start, +end);
    if ((text || start !== end) && !document.execCommand(text ? 'insertText' : 'delete', false, text)) box.setRangeText(text);
    const place = moved(caret, moves);
    box.setSelectionRange(place, place);
    putting = false;
    if (had?.closest?.('.find')) had.focus();
    else if (inList) handOn();
    else if (had !== box && touch.matches) box.blur();
    tellText(box);
  },
  // Another text: the box begins again with it.
  is(box, [place, ...rest]) {
    const [caret, top] = place.split(' ').map(Number);
    box.value = before = rest.join('\n');
    tip = left = null;
    if (!touch.matches && (document.activeElement === document.body || document.activeElement === box)) box.focus({ preventScroll: true });
    box.setSelectionRange(caret, caret);
    resting = 0;
    requestAnimationFrame(() => { scrollTo(0, top); tellPlace(box); tellSeen(); });
  },
  caret(box, [where]) {
    const [id, place, write] = where.split(' ');
    writing = at(`line-${id}`);
    if (writing && write) follow(writing, +place);
    dim();
  },
  // What was just unfolded may be below the edge of its panel.
  reveal(box, [name]) { requestAnimationFrame(() => at(name)?.scrollIntoView({ block: 'nearest', behavior: smooth.matches ? 'smooth' : 'auto' })); },
  // The keyboard of a phone goes away: there is something to read.
  rest(box) { if (touch.matches) box.blur(); },
  // The text has the keys again. On a phone that would bring the keyboard back, so there it waits for a tap.
  back(box) { if (!touch.matches) orders.focus(box); },
  focus(box) {
    lightOnly('now');
    if (keyed && listed && at('review')) handOn(); else box.focus({ preventScroll: true });
  },
  choose(box, [where]) {
    const [start, end] = where.split(' ').map(Number);
    lightOnly('now');
    choose(box, start, end);
    const [line, place] = lineAt(start);
    bringIn(rectOf(line, place, place + end - start));
  },
  hit(box, [where]) {
    const [start, end] = where.split(' ').map(Number), [line, place] = lineAt(start);
    lightOnly('now', line, place, place + end - start);
    bringIn(rectOf(line, place, place + end - start));
  },
  field(box, [name, text]) {
    const field = document.querySelector(name);
    if (!field) return;
    field.value = text;
    field.focus();
    field.select();
  },
  give(box, lines) { app.give(lines.join('\n')); },
  file(box, [name, ...rest]) {
    if (app) return app.save(name, rest.join('\n'));
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([rest.join('\n')], { type: 'text/plain' }));
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
  },
  pick() {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.txt,.md,text/plain';
    input.onchange = async () => {
      const file = input.files[0];
      if (!file) return;
      if (file.size > 2e6) return tell('says', 'That file is too big: at most 2 MB');
      const text = await file.text();
      if (text.includes('\0')) return tell('says', 'That is not a text file');
      tell('file', text.replace(/\r\n?/g, '\n'));
    };
    input.click();
  },
  // Everything of ours that was kept, and then the page begins as if it was new.
  async wipe() {
    // The list goes first: another tab with this page sees that and stops keeping anything.
    localStorage.removeItem('write.notes');
    for (const key of Object.keys(localStorage)) if (key.startsWith('write.')) localStorage.removeItem(key);
    // A browser that is stuck does not keep the page from beginning again.
    await Promise.race([past.wipe(), new Promise(done => { setTimeout(done, 2000); })]);
    orders.gone(at('text'));
  },
  gone(box) {
    box.value = '';
    location.reload();
  },
  // Some phones go on at once, and have the page for paper only a moment later.
  print() {
    addEventListener(app ? 'focus' : 'afterprint', () => tell('printed', ''), { once: true });
    if (app) app.print(); else print();
  },
  saved(box, [where, ...rest]) {
    const [note, sure] = where.split(' ');
    const text = rest.join('\n');
    if (left) past.left(+note, left, text);
    left = null;
    past.saved(+note, text, sure === 'sure');
  },
  drop(box, [note]) { past.drop(+note); },
  undrop() { past.back(); },
  async versions(box, [note]) {
    const versions = await past.list(+note, box.value) || [];
    tell('versions', versions.map(({ at, text, side = '' }) => `${at}\t${dayAndTime(at)}\t${text.split(/\s+/).filter(Boolean).length}\t${side}`).join('\n'));
  },
  async version(box, [where]) {
    const [note, at] = where.split(' ').map(Number), version = await past.one(note, at);
    if (version) tell('version', compare(version.text, box.value).join('\x1f'));
  },
  async install() {
    const ask = install;
    install = null;
    tell('install', '');
    await ask?.prompt();
  },
  full() { document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen?.(); },
  say(box, [where, text]) {
    const [id, start] = where.split(' '), line = at(`line-${id}`), mine = ++voice;
    const speech = new SpeechSynthesisUtterance(text);
    speech.voice = deviceVoice();
    speech.lang = speech.voice?.lang || 'en';
    speech.rate = 0.9;
    lightOnly('sentence', line, start, +start + text.length);
    bringIn(rectOf(line, start, start));
    speech.onboundary = event => {
      if (mine !== voice || event.name === 'sentence') return;
      const long = event.charLength || text.slice(event.charIndex).search(/\s|$/);
      lightOnly('spoken', line, +start + event.charIndex, +start + event.charIndex + long);
    };
    speech.onend = speech.onerror = () => { if (mine === voice) tell('said', ''); };
    speechSynthesis.speak(speech);
  },
  hush() {
    voice += 1;
    speechSynthesis.cancel();
    lightOnly('sentence');
    lightOnly('spoken');
  },
};

// In the app a worker can't reach the files, but the page can: see android/worker.js.
function bringTo(worker) {
  worker.addEventListener('message', async event => {
    const { bring } = event.data;
    if (!bring) return;
    event.stopImmediatePropagation();
    const bytes = await fetch(bring).then(answer => answer.arrayBuffer()).catch(() => null);
    worker.postMessage({ brought: bring, bytes }, bytes ? [bytes] : []);
  });
}

// Other words are fetched the first time somebody asks for one, and then kept, so that they are there without internet too.
let others = null;
async function fetchOthers() {
  const name = 'others.gz', kept = await globalThis.caches?.open('page').catch(() => null);
  const answer = await fetch(name).then(answer => { if (answer.ok) return answer; throw Error(name); }).catch(() => kept?.match(name));
  if (!answer) throw Error(name);
  kept?.put(name, answer.clone()).catch(() => {});
  const bytes = new Uint8Array(await answer.arrayBuffer());
  // Some servers unpack it on the way.
  if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return new TextDecoder().decode(bytes);
  return new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).text();
}
async function findOthers(word) {
  others ??= fetchOthers();
  try {
    const all = await others, at = all.indexOf(`\n${word}\t`);
    tell('others', `${word}\n${at < 0 ? '' : all.slice(at + word.length + 2, all.indexOf('\n', at + 1))}`);
  } catch {
    others = null;
    tell('others', `${word}\nlost`);
  }
}

let checker = null, model = null, late = 0, slow = 0;
// With `all` the whole checker, also where there is little memory.
function startChecker(all) {
  checker?.terminate();
  model?.terminate();
  model = null;
  clearTimeout(late);
  clearTimeout(slow);
  if (location.protocol === 'file:') return tell('help', 'file');
  // The rules in one worker and the model in another: the rules answer at once, also while the model reads.
  const alone = !all && navigator.deviceMemory <= 2;
  checker = new Worker('worker.js', { name: alone ? 'small' : 'rules' });
  if (app) bringTo(checker);
  if (!alone) {
    model = new Worker('worker.js', { name: 'model' });
    if (app) bringTo(model);
    model.onerror = () => { clearTimeout(slow); tell('help', 'part'); };
    const { port1, port2 } = new MessageChannel();
    checker.postMessage(port1, [port1]);
    model.postMessage(port2, [port2]);
  }
  checker.onerror = () => tell('help', 'failed');
  checker.onmessage = event => {
    clearTimeout(late);
    if (event.data.what === 'help') {
      clearTimeout(slow);
      if (event.data.text === 'rules') slow = setTimeout(() => tell('help', 'slow'), 8000);
    }
    tell(event.data.what, event.data.text);
  };
}

window.__bw_hooks = {
  line: { mounted: light, updated: light, destroyed: unlight },
  help: {
    mounted(help) {
      placeHelp();
      if (help.hasAttribute('data-key')) at('choice-0')?.focus({ preventScroll: true });
    },
    updated: placeHelp,
    destroyed: closeWord,
  },
  near: { mounted: placeNear, updated: placeNear },
  review: { mounted: placeReview, updated: placeReview, destroyed: closeWord },
  text: {
    mounted(box, blood) {
      tell = (what, text) => blood.push(what, text);
      if (box.value) tellText(box);
      box.addEventListener('input', event => {
        if (event.inputType === 'historyUndo') tip ??= before;
        else if (tip !== null && (event.inputType !== 'historyRedo' || box.value === tip)) {
          if (event.inputType !== 'historyRedo') left ??= tip;
          tip = null;
        }
        before = box.value;
        if (!putting) tellText(box);
      });
      box.addEventListener('click', event => {
        resting = event.clientY;
        if (box.selectionStart === box.selectionEnd) tellPlace(box, 'tap');
      });
      box.addEventListener('focus', () => tellPlace(box));
      box.addEventListener('blur', () => { if (!putting) tellPlace(box); });
      document.addEventListener('selectionchange', () => { if (!putting && document.activeElement === box) tellPlace(box); });
      let still = 0;
      document.addEventListener('scroll', () => { clearTimeout(still); still = setTimeout(() => { tellPlace(box); tellSeen(); }, 300); });
      document.addEventListener('pointermove', event => {
        if ((event.movementX || event.movementY) && at('desk').classList.contains('busy')) tell('moved', '');
      });
      // While the text rests nothing has the keys, and Esc still closes what is open.
      document.addEventListener('keydown', event => {
        if (document.activeElement !== document.body) return;
        if (event.key === 'Escape') tell('escape', '');
        if (event.key !== 'F8' && !(event.key === '.' && (event.ctrlKey || event.metaKey))) return;
        event.preventDefault();
        box.focus({ preventScroll: true });
        box.dispatchEvent(new KeyboardEvent('keydown', event));
      });
      // A button does not take the caret out of the text, nor the keyboard off a phone.
      document.addEventListener('mousedown', event => {
        if (event.target.closest('#help, #tools, #toast, #near') && !event.target.closest('input')) event.preventDefault();
      });
      window.addEventListener('storage', event => { if (event.key?.startsWith('write.')) tell('elsewhere', `${event.key}\n${event.newValue ?? ''}`); });
      for (const touch of ['touchstart', 'touchmove', 'touchend', 'touchcancel']) document.addEventListener(touch, pinch, { passive: true });
      // An iPhone zooms the page even where the style says no.
      document.addEventListener('gesturestart', event => event.preventDefault());
      new ResizeObserver(() => { keepHeld(); placeSide(); placeHelp(); placeNear(); dim(); }).observe(at('under'));
      for (const change of ['resize', 'scroll']) visualViewport.addEventListener(change, () => { placeFoot(); placeHelp(); });
      const tellVoice = () => tell('voice', speaks && deviceVoice() ? 'yes' : 'no');
      if (speaks) speechSynthesis.addEventListener('voiceschanged', tellVoice);
      tellVoice();
      canInstall();
      if (app?.lent()) tell('lent', app.lent());
      // A text that there is no room for is only here.
      window.addEventListener('beforeunload', event => { if (at('state')?.classList.contains('loud')) event.preventDefault(); });
      keepKeys();
      const notes = (localStorage.getItem('write.notes') ?? '').split('\n').filter(Boolean).map(line => parseInt(line, 10));
      if (notes.length) past.tidy(notes);
    },
    onPort(box, data) {
      const [order, ...rest] = data.split('\n');
      // When what Blood drew is on the page.
      queueMicrotask(() => orders[order](box, rest));
    },
  },
  engine: {
    mounted() { navigator.connection?.saveData && location.protocol !== 'file:' ? tell('help', 'saving') : startChecker(); },
    onPort(element, data) {
      if (data === 'again') return startChecker(true);
      if (data.startsWith('others\n')) return findOthers(data.slice(7));
      checker?.postMessage(data);
      clearTimeout(late);
      // The rules take a moment. The model may take its time: nobody waits for it.
      if (data.startsWith('rules')) late = setTimeout(() => { checker.terminate(); model?.terminate(); tell('help', 'failed'); }, 30000);
    },
  },
};
