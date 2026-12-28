// Every button at the top opens its panel, is lit while it is open, and closes it again.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
await b.fresh(412, 860, true, true, 2);
const tap = name => b.run(`document.querySelector('#tools button[aria-label="${name}"]').click()`);
const open = () => b.run(`document.querySelectorAll('.panel, .find').length`);
const lit = name => b.run(`document.querySelector('#tools button[aria-label="${name}"]').getAttribute('aria-expanded')`);
for (const name of ['Your texts', 'Find', 'How it looks', 'More']) {
  await tap(name);
  await sleep(250);
  const first = [await open(), await lit(name)];
  await tap(name);
  await sleep(250);
  const second = [await open(), await lit(name)];
  check(`${name} opens and closes`, `${first} ${second}` === '1,true 0,false', `${first} | ${second}`);
}
await done(b);
