// Without internet the page opens as it was the last time. With it, the newest is always asked for first, so that
// nobody is left with an old page. The parts of the checker are kept by worker.js, and are not looked at here.
const PARTS = ['./', 'worker.js', 'app.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-full.png'];
// On a slow line nobody waits longer than this for what is here already.
const PATIENCE = 3000;
const open = () => caches.open('page');

addEventListener('install', event => {
  skipWaiting();
  event.waitUntil(open().then(kept => kept.addAll(PARTS.map(part => new Request(part, { cache: 'no-cache' })))));
});
addEventListener('activate', event => event.waitUntil(clients.claim()));

addEventListener('fetch', event => {
  const { request } = event, part = request.url.replace(/[?#].*/, '').slice(registration.scope.length).replace(/^index\.html$/, '') || './';
  if (request.method !== 'GET' || !request.url.startsWith(registration.scope) || !PARTS.includes(part)) return;
  const fresh = fetch(part, { cache: 'no-cache' }).then(async answer => {
    if (!answer.ok) throw Error(part);
    await (await open()).put(part, answer.clone());
    return answer;
  });
  event.waitUntil(fresh.catch(() => {}));
  event.respondWith((async () => {
    const had = await (await open()).match(part);
    if (!had) return fresh;
    const late = new Promise(done => { setTimeout(done, PATIENCE, had); });
    return Promise.race([fresh.catch(() => had), late]);
  })());
});
