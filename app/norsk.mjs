// The Norwegian page in a real Chrome: the search, and that everything has room, on a phone and a computer.
//   node norsk.mjs [folder for pictures]
import { fileURLToPath } from 'node:url';
import { browser, serve, sleep, check, done } from './penpal-editor/tests/browser.mjs';
const port = 8990;
const server = await serve(port, { '/': fileURLToPath(new URL('..', import.meta.url)) });
const b = await browser(9390);
const pictures = process.argv[2];
const url = `http://127.0.0.1:${port}/no/`;
const find = text => b.run(`(() => { const f = document.getElementById('find'); f.value = ${JSON.stringify(text)}; f.dispatchEvent(new Event('input', { bubbles: true })); scrollTo(0, 0); })()`);
const shown = () => b.run(`[...document.querySelectorAll('.group:not([hidden])')].map(g => [...g.querySelectorAll('h2')].map(h => h.firstChild.textContent.trim()).join('/')).join(' ')`);

await b.size(412, 860, true, false, 2);
await b.go(url);
const all = await b.run(`document.querySelectorAll('.group').length`);
check('every group is there', all === 115, all);
for (const [typed, expected] of [['hver', 'hver/vær hvert/vert/vært'], ['HVER', 'hver/vær hvert/vert/vært'], ['Låve', 'love/låve'], ['å', 'og/å'], ['i dag', 'i dag/i går/i morgen/i morges'], ['istedenfor', 'i stedet for/istedenfor']]) {
  await find(typed);
  check(`“${typed}” is found`, await shown() === expected, await shown());
}
await find('xyz');
check('a word that is not here says so', await shown() === '' && await b.run(`!document.getElementById('none').hidden`));

// Nothing wider than the page, and nothing on top of something else in a word.
const crowded = `(() => {
  const bad = [];
  if (document.documentElement.scrollWidth > innerWidth) bad.push('the page is ' + document.documentElement.scrollWidth + ' wide');
  for (const word of document.querySelectorAll('.word')) {
    const name = word.querySelector('h2').firstChild.textContent.trim(), box = word.getBoundingClientRect();
    const parts = [...word.children].filter(e => e.offsetParent).map(e => e.matches('button, .drawing') ? e.querySelector('svg').getBoundingClientRect() : (() => { const r = new Range; r.selectNodeContents(e); return r.getBoundingClientRect(); })());
    if (parts.some(p => p.right > box.right + 1 || p.bottom > box.bottom + 1)) bad.push(name + ' sticks out');
    for (let i = 0; i < parts.length; i++) for (let j = 0; j < i; j++) {
      const p = parts[i], q = parts[j];
      if (Math.min(p.right, q.right) - Math.max(p.left, q.left) > 1 && Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top) > 5) bad.push(name + ' overlaps');
    }
    // A word is not cut in two.
    const first = new Range; first.selectNode(word.querySelector('h2').firstChild);
    if (!name.includes(' ') && first.getClientRects().length > 1) bad.push(name + ' is cut in two');
  }
  return [...new Set(bad)].join(', ');
})()`;
for (const [width, mobile] of [[360, true], [412, true], [1366, false]]) for (const dark of [false, true]) {
  await b.size(width, 860, mobile, dark, 2);
  await b.go(url);
  // This Chrome has no voice, and a phone has: the button to hear a word takes its room.
  await b.run(`document.body.classList.add('can-read-aloud')`);
  await sleep(100);
  const bad = await b.run(crowded);
  check(`everything has room at ${width}${dark ? ', dark' : ''}`, !bad, bad);
  if (!pictures || width === 360) continue;
  for (const [name, typed] of [['front', ''], ['search', 'hv'], ['sin', 'sin'], ['love', 'låve'], ['nynorsk', 'hjem'], ['i-dag', 'i dag'], ['none', 'xyz']]) {
    await find(typed);
    await sleep(100);
    await b.shot(`${pictures}/${name}-${width}-${dark ? 'dark' : 'light'}.png`);
  }
}
const away = b.ev.filter(e => e.method === 'Network.requestWillBeSent').map(e => e.params.request.url).filter(u => !u.startsWith(`http://127.0.0.1:${port}/`) && !/^(data|about|chrome):/.test(u));
check('nothing is fetched from anywhere else', !away.length, ...away);
b.errors = () => b.ev.filter(e => /exceptionThrown|entryAdded/.test(e.method)).map(e => JSON.stringify(e.params).slice(0, 300)).join('\n') || 'no errors';
b.end = async () => { await b.close(); server.close(); };
await done(b);
