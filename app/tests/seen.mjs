// In a long text, what is on the screen is read by the model before what is not.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
await b.fresh(412, 860, true, true, 2);
const THINGS = ['shop', 'park', 'school', 'beach', 'library', 'station', 'garden', 'market'];
const lines = [...Array(64)].map((_, i) => `On day ${i + 2} my freind went to the ${THINGS[i % 8]} and the other ${THINGS[(i >> 3) % 8]} was their to.`);
await b.run(`at("text").focus(); document.execCommand("insertText", false, ${JSON.stringify(lines.join('\n'))})`);
await b.run('scrollTo(0, 0)');
// The rules find "freind". The model finds more.
const read = `[...document.querySelectorAll("[id^=line-]")].map(line => ['spelling', 'grammar', 'marks'].flatMap(name => [...CSS.highlights.get(name)]).filter(range => line.contains(range.startContainer)).length > 1)`;
let all = [];
for (let i = 0; i < 300 && !(all[0] && all[1] && all[2]); i++) {
  await sleep(50);
  all = await b.run(read);
}
const middle = all.slice(20, 50).filter(Boolean).length;
check('what is on the screen is read', all[0] && all[1] && all[2]);
check('and the middle, which nobody sees, is still to come', middle < 5, `${all.filter(Boolean).length} of ${all.length} lines are read, ${middle} of them in the middle`);
await done(b);
