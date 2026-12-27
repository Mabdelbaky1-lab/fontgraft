// Runs before anything is drawn. First it removes the ways out that the rule of the page does not stop.
for (const k of ['RTCPeerConnection', 'webkitRTCPeerConnection', 'RTCDataChannel', 'WebTransport']) if (k in window) Object.defineProperty(window, k, { value: undefined, writable: false, configurable: false });
// Then the direction and the colours of the page, so that nothing flashes. app.js sets the same again, in words().
(() => {
  const q = new URLSearchParams(location.search), h = document.documentElement; let v = {}; try { if (!q.has('fresh')) v = JSON.parse(localStorage.getItem('fontgraft.1') || '{}').v || {} } catch { }
  const l = q.get('lang') || v.lang || (navigator.language || '').slice(0, 2); if (l === 'ar') { h.lang = 'ar'; h.dir = 'rtl'; h.dataset.hold = 1 } // the English words of the file stay hidden until the Arabic ones are there
  h.dataset.look = q.get('look') || v.look || (matchMedia('(prefers-color-scheme:dark)').matches ? 'dark' : 'light');
})();
// The words and the tool come with the next script. When it does not arrive, the page says so instead of standing there dead.
addEventListener('error', e => { if (/parts\/page\.js/.test(e.target?.src || '')) { const h = document.documentElement; delete h.dataset.hold; document.getElementById('stuck').hidden = false } }, true);
