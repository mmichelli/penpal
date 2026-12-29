// "The window was broken": who did it is asked, and the sentence is turned round. The checker itself answers.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
const card = () => b.run(`document.querySelector('.doer')?.innerText.replace(/\\s+/g, ' ') ?? ''`);
const until = async (sel, tries = 100) => { for (let i = 0; i < tries && !await b.run(`!!document.querySelector('${sel}')`); i++) await sleep(100); };
const ask = async (text, at) => {
  await b.run(`at("text").focus(); at("text").select(); document.execCommand("insertText", false, ${JSON.stringify(text)})`);
  await sleep(900);
  await b.run(`at("text").setSelectionRange(${at}, ${at})`);
  await sleep(300);
  // It is offered as soon as the checker is ready.
  for (let i = 0; i < 100; i++) {
    await b.name('More');
    await sleep(200);
    if (await b.name('Say who did it')) break;
    await b.name('More');
    await sleep(200);
  }
  await sleep(300);
};
for (const [wide, high, phone, dark] of [[1200, 760, false, false], [412, 860, true, true]]) {
  const name = phone ? 'phone' : 'desktop';
  await b.fresh(wide, high, phone, dark, 2);
  await ask('We came home. The window was broken when we came.', 20);
  await until('#doer');
  check(`${name}: it asks who did it`, /^Passive was broken does not say who did it\. Who broke the window( when we came)?\?/.test(await card()), await card());
  if (pictures) await b.shot(`${pictures}/doer-ask-${name}.png`);
  await b.run('document.querySelector("#doer").focus()');
  await b.type('the boys');
  await until('#turn');
  await sleep(300);
  check(`${name}: the new sentence is there while it is written`, (await card()).includes('The boys broke the window when we came.'), await card());
  check(`${name}: what was written still stands in the card`, await b.run('document.querySelector("#doer").value === "the boys" && document.activeElement.id === "doer"'));
  const inside = await b.run(`(() => { const r = document.querySelector('.doer').getBoundingClientRect(); return r.left >= 0 && r.right <= innerWidth && r.bottom <= innerHeight + 1; })()`);
  check(`${name}: the card is on the screen`, inside);
  if (pictures) await b.shot(`${pictures}/doer-${name}.png`);
  if (phone) await b.run('document.querySelector("#turn").click()'); else await b.key('Enter');
  await sleep(500);
  check(`${name}: it stands in the text, and the card is gone`, (await b.text()) === 'We came home. The boys broke the window when we came.' && !(await card()), await b.text());
  await b.name('Undo');
  await sleep(400);
  check(`${name}: Undo gives the sentence back`, (await b.text()).includes('The window was broken when'), await b.text());
}
// What a phone does: it is written, and nothing else is touched.
await b.run('at("text").focus(); at("text").select()');
await b.type('The window was broken.');
const marked = () => b.run(`[...(CSS.highlights.get('passive') ?? [])].map(r => r.startContainer.data.slice(r.startOffset, r.endOffset)).join('|')`);
for (let i = 0; i < 100 && !await marked(); i++) await sleep(100);
check('it is marked by itself, and is not a mistake', (await marked()) === 'was broken' && !(await b.run('!!document.querySelector("#checks")')), await marked());
if (pictures) await b.shot(`${pictures}/doer-marked.png`);
const spot = await b.run(`(() => { const r = [...CSS.highlights.get('passive')][0], range = new Range(); range.setStart(r.startContainer, r.startOffset); range.setEnd(r.endContainer, r.endOffset); const box = range.getBoundingClientRect(); return [box.x + box.width / 2, box.y + box.height / 2]; })()`);
await b.click(...spot);
await until('#doer');
check('a tap on it asks who did it', /^Passive was broken does not say who did it\. Who broke the window( when we came)?\?/.test(await card()), await card());
if (pictures) await b.shot(`${pictures}/doer-tapped.png`);
const box = await b.run(`(() => { const r = document.querySelector('#doer').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
await b.click(...box);
await b.type('john');
await until('#turn');
await sleep(300);
check('a name can be typed', (await card()).includes('John broke the window.'), await card());
await b.key('Escape');
await b.run('at("text").focus(); at("text").select()');
await b.type('I was tired.');
await sleep(2500);
check('one that is fine is not asked about', !(await marked()));
await ask('The cake was eaten by the dog.', 5);
await until('#turn');
check('a sentence that says who is not asked about', !(await b.run('!!document.querySelector("#doer")')) && (await card()).includes('The dog ate the cake.'), await card());
await b.key('Escape');
await sleep(200);
check('Esc closes it', !(await card()));
await ask('She was happy.', 5);
await sleep(500);
check('one that is fine is said to be fine', (await card()).includes('fine as it is'), await card());
await done(b);
