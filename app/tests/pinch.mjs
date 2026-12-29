// On a touch screen: two fingers make the text bigger, and the page stays as it is. A keyboard that comes moves nothing.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
await b.fresh(390, 780, true);
const text = Array.from({ length: 40 }, (_, i) => `Line ${i} is about a day at the beach with ice cream.`).join('\n');
await b.run(`at("text").focus(); document.execCommand("insertText", false, ${JSON.stringify(text)})`);
await sleep(300);
await b.run('scrollTo(0, 1000)');
await sleep(400);
const touch = (type, ...ys) => b.send('Input.dispatchTouchEvent', { type, touchPoints: ys.map((y, id) => ({ x: 190, y, id })) });
const pinch = async (from, to) => {
  await touch('touchStart', 390 - from, 390 + from);
  for (let i = 1; i <= 12; i++) { const by = from + (to - from) * i / 12; await touch('touchMove', 390 - by, 390 + by); await sleep(30); }
  await touch('touchEnd');
  await sleep(300);
};
const size = () => b.run('parseFloat(getComputedStyle(at("text")).fontSize)');
const middle = () => b.run(`document.elementsFromPoint(190, 390).find(e => e.parentElement === at('under'))?.textContent.slice(0, 8)`);
const zoom = () => b.run('visualViewport.scale');
const first = await size(), line = await middle();
await pinch(60, 120);
const big = await size();
check('two fingers apart make the text bigger', big > first, `${first} ${big}`);
check('the line between the fingers stays there', await middle() === line, `${line} ${await middle()}`);
check('the page itself is not zoomed', await zoom() === 1, await zoom());
await pinch(200, 50);
check('two fingers together make it smaller', await size() < big, await size());
await pinch(200, 20);
check('never too small to read', await size() === 18, await size());
await pinch(60, 120);
const kept = await size();
await b.run('location.reload()'); await sleep(1500);
check('the size is kept', await size() === kept, `${kept} ${await size()}`);
const before = await b.run('scrollY');
await touch('touchStart', 600);
for (let y = 580; y >= 300; y -= 20) { await touch('touchMove', y); await sleep(16); }
await touch('touchEnd'); await sleep(400);
check('one finger still scrolls', await b.run('scrollY') > before + 100, `${before} ${await b.run('scrollY')}`);

// Some browsers make the window lower when the keyboard comes.
const top = () => b.run(`(({ top }) => top + parseFloat(getComputedStyle(at('text')).paddingTop))(at('text').getBoundingClientRect())`);
for (const [name, wide, high, left] of [['phone', 384, 780, 318], ['phone on its side', 780, 384, 200], ['tablet', 820, 1180, 700]]) {
  await b.fresh(wide, high, true);
  await b.run('at("text").focus()');
  const was = await top();
  await b.size(wide, left, true);
  await sleep(300);
  check(`the keyboard does not move the text: ${name}`, await top() === was, `${was} ${await top()}`);
}

// Where there is little memory it says so, and all of it stays in its box.
await b.send('Page.addScriptToEvaluateOnNewDocument', { source: `Object.defineProperty(navigator, 'deviceMemory', { value: 2 })` });
await b.fresh(384, 780, true);
await b.run('at("text").focus(); document.execCommand("insertText", false, "My freind.")');
for (let i = 0; i < 60 && !await b.run('!!document.querySelector("#state button")'); i++) await sleep(250);
const [box, inside] = await b.run('[at("state"), document.querySelector("#state button")].map(e => e?.getBoundingClientRect().right)');
check('what it says stays in its box', inside <= box, `${inside} ${box}`);
await done(b);
