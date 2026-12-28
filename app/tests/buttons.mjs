// Every button at the top opens its panel, is lit while it is open, and closes it again.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
await b.fresh(412, 860, true, true, 2);
const tap = name => b.run(`document.querySelector('#tools button[aria-label="${name}"]').click()`);
const open = () => b.run(`document.querySelectorAll('.panel, .find').length`);
const lit = name => b.run(`document.querySelector('#tools button[aria-label="${name}"]').getAttribute('aria-expanded')`);
for (const name of ['Your texts', 'Find', 'More']) {
  await tap(name);
  await sleep(250);
  const first = [await open(), await lit(name)];
  await tap(name);
  await sleep(250);
  const second = [await open(), await lit(name)];
  check(`${name} opens and closes`, `${first} ${second}` === '1,true 0,false', `${first} | ${second}`);
}
// What is in the menu has a way back to it, and the same button closes it.
for (const name of ['How it looks', 'Keys', 'Change history']) {
  await tap('More'); await sleep(200);
  await b.name(name); await sleep(250);
  const inside = [await open(), await lit('More')];
  await b.name('Menu'); await sleep(250);
  const back = await b.name(name); await sleep(250);
  await tap('More'); await sleep(250);
  check(`${name} is in the menu, with a way back`, `${inside} ${back} ${await open()}` === '1,true 1 0', `${inside} | ${back} | ${await open()}`);
}
await done(b);
