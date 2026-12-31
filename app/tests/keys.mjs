// Somebody who writes with the keys alone, or listens to the page, is never left with nothing in hand.
import { begin, sleep, check, done } from './browser.mjs';
const b = await begin();
const where = () => b.run(`(e => e.id || e.closest('[id]')?.id || e.tagName)(document.activeElement)`);
const inside = sel => b.run(`!!document.activeElement.closest(${JSON.stringify(sel)})`);
const enter = async sel => { await b.run(`document.querySelector(${JSON.stringify(sel)}).focus()`); await b.key('Enter'); await sleep(400); };
const marks = async (kind, many) => { for (let i = 0; i < 300 && (await b.run(`CSS.highlights.get('${kind}')?.size || 0`)) < many; i++) await sleep(100); await sleep(500); };
await b.fresh(1280, 800);
await b.run('at("text").focus()');
await b.type('I saw teh cat becuase my freind wrote a leter.');
await marks('spelling', 4);

await enter('#tools button[aria-label="More"], #tools button[title^="More"]');
check('what is opened with a key has the keys', await inside('#panel'), await where());
await b.key('Escape');
await sleep(300);
check('Esc gives them back to the text', (await where()) === 'text', await where());

await enter('#next');
check('the list has the keys', await inside('#review'), await where());
for (const [name, button] of [['Fix', '.now .do'], ['Ignore', '.now .answers button']]) {
  await enter(`#review ${button}`);
  check(`after ${name} in the list comes the next one`, await inside('#review'), await where());
}
await b.key('Escape');
await sleep(300);

await b.run('document.activeElement.blur()');
await b.key('F8');
await sleep(400);
check('F8 is heard when nothing has the keys', await b.run('!!at("help")') && (await where()) !== 'BODY', await where());
await b.key('Escape');

await b.run('at("text").select()');
await b.type('The window was broken yesterday.');
await marks('passive', 1);
await b.run('at("text").setSelectionRange(13, 13)');
await sleep(300);
await b.key('.', 2);
await sleep(1500);
check('Ctrl . in a passive asks who did it', await b.run(`!!document.querySelector('#help.doer')`) && await inside('.doer'), await where());
await b.key('Escape');
await sleep(300);
check('and Esc goes back to the text', (await where()) === 'text', await where());
await done(b);
