// The list of all that was found: each in its own words, one of them open, and the text beside it at the same place.
import { begin, sleep, check, done } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
const plain = 'It was a long day and we all had a good time at home. ';
for (const [name, wide, high, phone, dark] of [['phone', 412, 860, true, true], ['tablet', 900, 700, false, false], ['laptop', 1366, 768, false, false]]) {
  await b.fresh(wide, high, phone, dark, phone ? 2 : 1);
  await b.run(`at("text").focus(); document.execCommand("insertText", false, ${JSON.stringify(`My freind went too the shop. That;s where he was.\n${plain.repeat(14)}\nHe has a verry nice cake.\n${plain.repeat(14)}\nWe ate it in the class room. She dose not know.`)}); at("text").setSelectionRange(0, 0)`);
  await sleep(800);
  await b.run('scrollTo(0, 0)');
  // Until the model has read the last line too: before that, two rules mark "dose", and then there are seven.
  const marks = () => b.run(`['spelling', 'grammar', 'marks'].reduce((all, name) => all + CSS.highlights.get(name).size, 0)`);
  for (let i = 0, still = 0; i < 200 && still < 10; i++) { still = await marks() === 6 ? still + 1 : 0; await sleep(100); }
  const count = () => b.run(`document.querySelectorAll('#review li').length`);
  const now = () => b.run(`document.querySelector('.now .words s')?.textContent ?? ''`);
  const seen = () => b.run(`(() => { const word = [...CSS.highlights.get('open')][0]; if (!word) return false;
    const line = word.startContainer.parentElement, rect = rectOf(line, word.startOffset, word.endOffset), list = at('review').getBoundingClientRect();
    return rect.top >= at('tools').querySelector('.bar').getBoundingClientRect().bottom && rect.bottom <= (list.width > innerWidth / 2 ? list.top : innerHeight); })()`);
  await b.run('at("next").click()');
  await sleep(700);
  const all = await count();
  check(`${name}: all of them are in the list`, all >= 6, all);
  check(`${name}: the first is open`, await now() === 'freind' && await seen(), await now());
  const whole = await b.run(`[...document.querySelectorAll('#review .words mark')].every(e => e.getBoundingClientRect().right <= e.parentElement.getBoundingClientRect().right + 1)`);
  check(`${name}: what comes is never cut off`, whole);
  if (pictures) await b.shot(`${pictures}/review-${name}.png`);
  await b.run('at("choice-0").click()');
  await sleep(900);
  check(`${name}: a fix goes on to the next`, await count() === all - 1 && await now() !== 'freind' && await now() !== '', await now());
  await b.run(`[...document.querySelectorAll('#review li > button')].at(-1).click()`);
  await sleep(1000);
  check(`${name}: a tap opens another, and the text follows`, await now() !== '' && await seen() && await b.run('scrollY') > 100, await now());
  if (pictures) await b.shot(`${pictures}/review-${name}-last.png`);
  await b.run('at("unfix").click()');
  await sleep(900);
  check(`${name}: Undo brings one back`, await count() === all && await now() === 'freind' && await seen(), await now());
  for (let i = 0; i < 12 && await count(); i++) {
    await b.run(`(document.querySelector('.answers .item') || at('choice-0')).click()`);
    await sleep(350);
  }
  check(`${name}: after the last one the list is gone`, !(await b.run(`!!at('review')`)));
}
await done(b);
