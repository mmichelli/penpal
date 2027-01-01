// Swearing is writing too: a misspelt swear word is put right, one that is spelt right is left alone, and an innocent slip never becomes one.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
async function fixed(wrote, slips, meant) {
  await b.fresh(412, 860, true, true, 2);
  await b.run(`at("text").focus(); document.execCommand("insertText", false, ${JSON.stringify(wrote)})`);
  for (let i = 0; i < 300 && (await b.run(`CSS.highlights.get('spelling')?.size || 0`)) < slips; i++) await sleep(100);
  const all = `[...document.querySelectorAll('button')].find(x => /^Fix (all|\\d)/.test(x.innerText))`;
  for (let i = 0; i < 300 && !(await b.run(`!!${all}`)); i++) await sleep(100);
  await sleep(800);
  await b.run(`${all}.click()`);
  await sleep(700);
  check(meant, (await b.text()) === meant, await b.text());
}
await fixed('What the fuxk is this bulshit? It is fucked up.', 2, 'What the fuck is this bullshit? It is fucked up.');
await fixed('I washed my shrt. Put a clean shiet on the bed. We went to the bich in summer.', 3, 'I washed my shirt. Put a clean sheet on the bed. We went to the beach in summer.');
await done(b);
