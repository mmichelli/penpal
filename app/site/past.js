// Older versions of each text. They are kept apart from the texts, so that they can never take the room of those.
// `now` has each text as it was last written, and `old` has the versions. A version is made of what was there just
// before a change: when five minutes were written, when somebody comes back, or when much of it goes.
const GAP = 5 * 60000, DAY = 24 * 3600000;
const answered = ask => new Promise((yes, no) => { ask.onsuccess = () => yes(ask.result); ask.onerror = () => no(ask.error); });

// How much of what was there is gone or written over.
function lost(was, is) {
  const most = Math.min(was.length, is.length);
  let start = 0, end = 0;
  while (start < most && was[start] === is[start]) start += 1;
  while (end < most - start && was[was.length - 1 - end] === is[is.length - 1 - end]) end += 1;
  return was.length - start - end;
}
// The words of both in one row: ' ' both have it, '+' only the old one has it, '-' only the new one.
function compare(old, now) {
  const words = text => text.match(/\n|[^\S\n]+|[^\s]+/g) || [], a = words(old), b = words(now), out = [];
  const put = (sign, word) => { if (out.at(-1)?.[0] === sign) out[out.length - 1] += word; else out.push(sign + word); };
  let start = 0, end = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start += 1;
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end += 1;
  const wide = b.length - end - start + 1, high = a.length - end - start + 1;
  for (const word of a.slice(0, start)) put(' ', word);
  if (wide * high > 6e6) {
    // Too much is different to look at word by word.
    put('-', b.slice(start, b.length - end).join(''));
    put('+', a.slice(start, a.length - end).join(''));
  } else {
    // How many words the two have in common from each place on.
    const same = new Uint16Array(wide * high);
    for (let i = high - 2; i >= 0; i--) for (let j = wide - 2; j >= 0; j--) {
      const at = i * wide + j;
      same[at] = a[start + i] === b[start + j] ? same[at + wide + 1] + 1 : Math.max(same[at + wide], same[at + 1]);
    }
    let i = 0, j = 0;
    while (i < high - 1 || j < wide - 1) {
      const at = i * wide + j;
      if (i < high - 1 && j < wide - 1 && a[start + i] === b[start + j]) { put(' ', a[start + i]); i += 1; j += 1; }
      else if (j < wide - 1 && (i === high - 1 || same[at + 1] >= same[at + wide])) { put('-', b[start + j]); j += 1; }
      else { put('+', a[start + i]); i += 1; }
    }
  }
  for (const word of a.slice(a.length - end)) put(' ', word);
  return phrases(out);
}
// A space alone between two changes is not something they share: what went and what came are each in one piece.
function phrases(parts) {
  const out = [];
  let went = '', came = '';
  const flush = () => {
    if (went) out.push('-' + went);
    if (came) out.push('+' + came);
    went = came = '';
  };
  parts.forEach((part, i) => {
    const text = part.slice(1);
    if (part[0] === '-') went += text;
    else if (part[0] === '+') came += text;
    else if ((went || came) && i + 1 < parts.length && /^[^\S\n]+$/.test(text)) { went += text; came += text; }
    else { flush(); out.push(part); }
  });
  flush();
  return out;
}
// The words that only the first one has, as a name for it.
function onlyThere(text, now) {
  const most = compare(text, now).filter(part => part[0] === '+').reduce((a, b) => b.length > a.length ? b : a, '');
  return most.slice(1).trim().replace(/\s+/g, ' ').slice(0, 60);
}
// Everything of the last day, then one for each day, and after a month one for each week.
function tooMany(versions) {
  const had = new Set();
  let room = 1e7;
  return versions.filter(({ at, text }) => {
    const age = Date.now() - at;
    const slot = age < DAY ? at : age < 30 * DAY ? new Date(at).toDateString() : `week ${Math.floor(at / (7 * DAY))}`;
    room -= text.length;
    if (had.has(slot) || had.size >= 100 || room < 0) return true;
    had.add(slot);
    return false;
  });
}
function dayAndTime(at) {
  const day = new Date(at), time = day.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  const ago = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / DAY);
  const year = day.getFullYear() === new Date().getFullYear() ? undefined : 'numeric';
  const name = ago === 0 ? 'Today' : ago === 1 ? 'Yesterday' : day.toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long', year });
  return `${name}, ${time}`;
}

const past = (() => {
  let base = null, work = Promise.resolve(), dropped = null;
  // The texts that were written in since the page was opened.
  const written = new Set();
  const all = note => IDBKeyRange.bound([note], [note, []]);
  function openBase() {
    const ask = indexedDB.open('write', 1);
    ask.onupgradeneeded = () => {
      ask.result.createObjectStore('now', { keyPath: 'note' });
      ask.result.createObjectStore('old', { keyPath: ['note', 'at'] });
    };
    return answered(ask);
  }
  // One at a time and in order. A browser that will not keep them has none, and writing goes on as ever.
  function then(what) {
    work = work.then(async () => {
      const base_ = await (base ??= openBase()), change = base_.transaction(['now', 'old'], 'readwrite');
      const finished = new Promise((yes, no) => { change.oncomplete = yes; change.onabort = () => no(change.error); });
      const [answer] = await Promise.all([what(change.objectStore('now'), change.objectStore('old')), finished]);
      return answer;
    }).catch(() => undefined);
    return work;
  }
  const newestFirst = async (old, note) => (await answered(old.getAll(all(note)))).reverse();
  async function add(old, version) {
    const versions = await newestFirst(old, version.note);
    if (versions[0]?.text === version.text || !version.text.trim()) return;
    old.put(version);
    for (const { note, at } of tooMany([version, ...versions])) old.delete([note, at]);
  }
  return {
    // `sure`: as it is now is a version too, whatever comes next.
    saved: (note, text, sure) => then(async (now, old) => {
      const was = await answered(now.get(note)), at = Date.now();
      if (sure) await add(old, { note, at, text });
      if (was?.text === text) return;
      if (was) {
        const last = (await answered(old.openKeyCursor(all(note), 'prev')))?.key[1] ?? was.since;
        const gone = lost(was.text, text);
        if (!written.has(note) || was.at - last >= GAP || at - was.at >= GAP || gone >= 200 || (gone > 20 && gone > was.text.length / 2)) await add(old, { note, at: was.at, text: was.text });
      }
      written.add(note);
      now.put({ note, text, at, since: was?.since ?? at });
    }),
    // Somebody undid a good deal, and then wrote something else: that way is gone from the undo of the box, but not from here.
    left: (note, text, now) => { if (lost(text, now) >= 20) then((_, old) => add(old, { note, at: Date.now(), text, side: onlyThere(text, now) })); },
    list: (note, text) => then(async (now, old) => (await newestFirst(old, note)).filter(version => version.text !== text)),
    one: (note, at) => then((now, old) => answered(old.get([note, at]))),
    // With its text gone, its versions are gone too. They can come back only for as long as this page is open.
    drop: note => then(async (now, old) => {
      dropped = { now: await answered(now.get(note)), old: await answered(old.getAll(all(note))) };
      now.delete(note);
      old.delete(all(note));
    }),
    back: () => then((now, old) => {
      if (dropped?.now) now.put(dropped.now);
      for (const version of dropped?.old || []) old.put(version);
      dropped = null;
    }),
    // What belongs to none of the texts there are: once, a text that was deleted could come back in here.
    tidy: notes => then(async (now, old) => {
      const strays = [...await answered(now.getAllKeys()), ...(await answered(old.getAllKeys())).map(([note]) => note)].filter(note => !notes.includes(note));
      for (const note of new Set(strays)) { now.delete(note); old.delete(all(note)); }
    }),
    wipe: () => { dropped = null; return then((now, old) => { now.clear(); old.clear(); }); },
  };
})();
