// A card says why in a few words, where that is certain. The model itself answers.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
const heading = () => b.run(`document.querySelector('#why')?.firstChild.textContent`);
async function why(wrote, kind, says) {
  await b.fresh(412, 860, true, true, 2);
  await b.run(`at("text").focus(); document.execCommand("insertText", false, ${JSON.stringify(wrote)})`);
  for (let i = 0; i < 300 && !(await b.run(`CSS.highlights.get('${kind}')?.size || 0`)); i++) await sleep(100);
  await sleep(800);
  await b.click(...await b.mark(0, kind), true);
  await sleep(500);
  check(says, (await heading()) === says, await heading());
  if (pictures) await b.shot(`${pictures}/reason-${says.replace(/\W+/g, '-')}.png`);
}
await why('I was runing to the shop.', 'spelling', 'Double the n before -ing');
await why('She was full of happyness.', 'spelling', 'y becomes i before -ness');
await why('She didn’t went to school today.', 'grammar', 'After “didn’t”');
await done(b);
