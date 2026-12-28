// What was found: at the foot on a phone and over the text, in the margin on a desktop, and else among the tools.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
const box = id => b.run(`(() => { const box = at('${id}')?.getBoundingClientRect(); return box && [box.left, box.top, box.right, box.bottom].map(Math.round); })()`);
for (const [name, wide, high, phone, dark] of [['phone', 412, 860, true, true], ['small phone', 344, 640, true, false], ['tablet', 900, 700, false, false], ['laptop', 1366, 768, false, false], ['desktop', 1920, 1000, false, true]]) {
  await b.fresh(wide, high, phone, dark, phone ? 2 : 1);
  await b.run(`at("text").focus(); document.execCommand("insertText", false, "Yesterday my freind went too the shop. That;s where he bought a verry nice cake. We ate it in the class room.")`);
  for (let i = 0; i < 100 && !(await b.run(`document.querySelector('#fix')`)); i++) await sleep(100);
  await sleep(1500);
  const [left, top, right, bottom] = await box('checks'), sheet = await box('sheet'), tools = await box('tools');
  if (pictures) await b.shot(`${pictures}/checks-${name.replace(' ', '-')}.png`);
  check(`${name}: all of it is on the screen`, left >= 0 && right <= wide && bottom <= high, `${[left, top, right, bottom]}`);
  if (phone) check(`${name}: it is at the foot`, top > high * 0.8);
  else if (wide > 1300) check(`${name}: it is beside the text`, left >= sheet[2] && top >= tools[3]);
  else check(`${name}: it is among the tools`, bottom <= tools[3]);
  await b.run('at("next").click()');
  await sleep(500);
  const list = await box('review');
  if (pictures) await b.shot(`${pictures}/checks-${name.replace(' ', '-')}-open.png`);
  check(`${name}: it opens the list, all of it on the screen`, list && list[0] >= 0 && list[2] <= wide && list[3] <= high, `${list}`);
  if (wide > 1300) check(`${name}: the list is in the margin`, list[0] >= sheet[2]);
  await b.key('Escape');
  await b.key('F8');
  await sleep(500);
  const help = await box('help');
  if (wide > 1300) check(`${name}: the box beside a word is under it`, help && help[1] >= bottom && help[0] === left && help[2] <= wide, `${help}`);
  await b.run('at("choice-0").click()');
  await sleep(300);
}
await done(b);
