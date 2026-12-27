// Runs before anything is drawn. First it removes the ways out that the rule of the page does not stop.
for (const k of ['RTCPeerConnection', 'webkitRTCPeerConnection', 'RTCDataChannel', 'WebTransport']) if (k in window) Object.defineProperty(window, k, { value: undefined, writable: false, configurable: false });
// Then the direction and the colours of the page, so that nothing flashes. app.js sets the same again, in words().
(() => {
  const q = new URLSearchParams(location.search), h = document.documentElement; let v = {}; try { if (!q.has('fresh')) v = JSON.parse(localStorage.getItem('fontgraft.1') || '{}').v || {} } catch { }
  const l = q.get('lang') || v.lang || (navigator.language || '').slice(0, 2); if (l === 'ar') { h.lang = 'ar'; h.dir = 'rtl'; h.dataset.hold = 1 } // the English words of the file stay hidden until the Arabic ones are there
  h.dataset.look = q.get('look') || v.look || (matchMedia('(prefers-color-scheme:dark)').matches ? 'dark' : 'light');
})();
