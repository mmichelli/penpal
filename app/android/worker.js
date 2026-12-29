// Comes before the checker's own worker.js in the app. Android lets no worker fetch anything in an app that may not use
// the internet, not even from the app itself. So the page fetches, and gives it to the worker.
{
  const waiting = new Map();
  addEventListener('message', event => {
    const { brought, bytes } = event.data;
    if (!brought) return;
    event.stopImmediatePropagation();
    waiting.get(brought)(bytes);
    waiting.delete(brought);
  });
  self.fetch = name => new Promise(done => {
    waiting.set(name, bytes => done(new Response(bytes, { status: bytes ? 200 : 404 })));
    postMessage({ bring: name });
  });
  // The files are in the app already: a second copy in the page's own store would be 45 MB for nothing.
  Object.defineProperty(self, 'caches', { value: undefined });
}
