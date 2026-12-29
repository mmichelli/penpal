// A wave under each kind of mistake in its own colour, and a thicker one under the word that is open.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
const size = name => b.run(`CSS.highlights.get("${name}").size`);
const press = async (key, code) => {
  for (const type of ['rawKeyDown', 'keyUp']) await b.send('Input.dispatchKeyEvent', { type, key, code: key, windowsVirtualKeyCode: code });
};
for (const dark of [false, true]) {
  await b.fresh(720, 520, false, dark, 2);
  await b.run(`at("text").focus(); document.execCommand("insertText", false, "Yesterday my freind went too the shop. I dont know wear it is, but its a verry nice place and he liked it.")`);
  // The rules answer first, and the model may still change the marks: they are counted when nothing has changed for three seconds.
  let many = [], still = 0;
  for (let i = 0; i < 150 && still < 30; i++) {
    await sleep(100);
    const now = [await size('spelling'), await size('grammar'), await size('marks')];
    still = now.every(Boolean) && `${now}` === `${many}` ? still + 1 : 0;
    many = now;
  }
  check('each kind has its colour', many.every(Boolean), `${many}`);
  if (pictures) await b.shot(`${pictures}/waves-${dark ? 'dark' : 'light'}.png`);
  await press('F8', 119);
  await sleep(500);
  check('the open word is marked, once', await size('open') === 1 && await size('spelling') === many[0] - 1);
  if (pictures) await b.shot(`${pictures}/waves-${dark ? 'dark' : 'light'}-open.png`);
  await press('Escape', 27);
  await sleep(300);
  check('and has its own mark back when it is closed', await size('open') === 0 && await size('spelling') === many[0]);
}
await done(b);
