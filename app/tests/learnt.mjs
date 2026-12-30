// Words that follow the same pattern are shown together, once they are put right. The model itself answers.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
await b.fresh(412, 860, true, true, 2);
await b.run(`at("text").focus(); document.execCommand("insertText", false, "I was runing home and stoped at the shop. She was makeing a cake and writeing a letter. My nife is here.")`);
const waves = () => b.run(`CSS.highlights.get('spelling')?.size || 0`);
for (let i = 0; i < 300 && (await waves()) < 5; i++) await sleep(100);
await sleep(800);
await b.run(`[...document.querySelectorAll('button')].find(x => /^Fix (all|\\d)/.test(x.innerText)).click()`);
await sleep(700);
check('all is put right', (await b.text()) === 'I was running home and stopped at the shop. She was making a cake and writing a letter. My knife is here.', await b.text());
await b.run(`at('changed').click()`);
await sleep(500);
const says = await b.run(`[...document.querySelectorAll('#learnt > *')].map(x => x.textContent).join('|')`);
check('each pattern once, with its words', ['Double the letter|running|stopped', 'Drop the e|making|writing'].every(part => says.includes(part)), says);
check('one by itself is not there', !says.includes('knife'), says);
if (pictures) await b.shot(`${pictures}/learnt.png`);
await done(b);
