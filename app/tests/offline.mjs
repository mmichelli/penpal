// Without internet: the page, both parts of its checker, and what a browser needs to install it.
import { begin, sleep, check, done, U } from './browser.mjs';
const pictures = process.argv[2];
const b = await begin();
await b.fresh(412, 860, true, false, 2);
const until = async what => { for (let i = 0; i < 150; i++) { if (await b.run(what)) return true; await sleep(100); } return false; };
const ready = `document.querySelector('#desk') && caches.open('checker').then(all => all.keys()).then(all => all.length === 4)`;
check('its parts are kept', await until(ready) && await until(`caches.open('page').then(all => all.keys()).then(all => all.length === 6)`));
const { errors } = await b.send('Page.getAppManifest');
const { installabilityErrors } = await b.send('Page.getInstallabilityErrors');
check('it can be installed', !errors.length && installabilityErrors.every(one => one.errorId === 'in-incognito'), JSON.stringify([errors, installabilityErrors]));

// The server goes away: that is the same as no internet, also for the part of the browser that keeps the page.
b.server.closeAllConnections();
await new Promise(gone => b.server.close(gone));
b.ev.length = 0;
await b.go(U);
await b.run(`at("text").focus(); document.execCommand("insertText", false, "My freind went. I could of won.")`);
check('without internet it opens and finds mistakes', await until(`CSS.highlights.get('spelling').size > 0`));
check('the model is there too', await until(`!at('state')`) , await b.run(`at('state')?.textContent`));
if (pictures) await b.shot(`${pictures}/offline.png`);
const asks = b.errors().split('\n').filter(one => one !== 'no errors' && !/ERR_CONNECTION_REFUSED|ERR_FAILED/.test(one));
b.ev.length = 0;
check('nothing else went wrong', !asks.length, asks.join('\n').slice(0, 300));

await b.run(`(() => { const ask = new Event('beforeinstallprompt', { cancelable: true }); ask.prompt = async () => { window.asked = true; }; dispatchEvent(ask); })()`);
await b.name('More'); await sleep(250);
if (pictures) await b.shot(`${pictures}/more-install.png`);
check('the menu has the way to install it', await b.name('Install as an app') === 1 && (await sleep(200), await b.run('window.asked')));
await b.name('More'); await sleep(250);
check('and not after that', await b.name('Install as an app') === 0);
b.ev.length = 0;
await done(b);
