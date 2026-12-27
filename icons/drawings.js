// Own drawings: icons (24 x 24 grid) and joined signs (drawn from the measures of the letters).
// Units of the result: 1000 to the font size, y grows downwards, 0 is the baseline.
const ICONS = (() => {
  const c = (x, y, r) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`;
  const gear = [0, 45, 90, 135, 180, 225, 270, 315].map(a => { const s = Math.sin(a * Math.PI / 180), k = Math.cos(a * Math.PI / 180); return `M${(12 + 6 * k).toFixed(2)} ${(12 + 6 * s).toFixed(2)}L${(12 + 10 * k).toFixed(2)} ${(12 + 10 * s).toFixed(2)}` }).join('');
  // [strokes, filled]
  const I = {
    'e0a0': [`${c(7, 4.5, 2.5)}${c(7, 19.5, 2.5)}${c(17, 7, 2.5)}M7 7v10M17 9.5c0 4-10 2.5-10 7`, ''],
    'f07b': ['', 'M2 5.5a1.5 1.5 0 0 1 1.5-1.5h5.5l2.5 3h9a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1-1.5 1.5h-17a1.5 1.5 0 0 1-1.5-1.5z'],
    'f15b': ['M5 2.5h9l5 5v14H5zM13.5 3v5h5', ''],
    'f1c9': ['M9 6l-6 6 6 6M15 6l6 6-6 6', ''],
    'f015': ['M2.5 12L12 3.5l9.5 8.5M5.5 10v10.5h13V10', ''],
    'f00c': ['M3.5 13l6 6L20.5 6', ''], '2713': ['M3.5 13l6 6L20.5 6', ''],
    'f00d': ['M5 5l14 14M19 5L5 19', ''], '2717': ['M5 5l14 14M19 5L5 19', ''],
    '276f': ['M7 4l8 8-8 8', ''], '279c': ['M2.5 12h18M13 5l7.5 7-7.5 7', ''],
    'f013': [c(12, 12, 5) + gear, ''],
    'f023': ['M7.5 10.5V7.5a4.5 4.5 0 0 1 9 0v3', 'M4 10h16v11.5H4z'],
    'f017': [c(12, 12, 9.5) + 'M12 6.5V12l4 2.5', ''],
    'f1c0': ['M3.5 5.5c0-4 17-4 17 0s-17 4-17 0v13c0 4 17 4 17 0v-13M3.5 12c0 4 17 4 17 0', ''],
    'f0e7': ['', 'M14.5 1.5L4 13.5h6.5L8.5 22.5 20 10h-7z'],
    'f06c': ['M3 21.5c3-6 6-9 11-11.5', 'M21.5 2.5c.5 12-3 17-9.5 17-4 0-7-3-6.5-7C6.5 6 12 3 21.5 2.5z'],
    'f005': ['', 'M12 1.5l3.2 6.9 7.5.9-5.5 5.2 1.4 7.5L12 18.3 5.4 22l1.4-7.5L1.3 9.3l7.5-.9z'],
    'f188': ['M12 9v12M4 6.5L7.5 9M20 6.5L16.5 9M2 14h4.5M17.5 14H22M4 21.5L7.5 18.5M20 21.5l-3.5-3M8.5 5.5a3.5 3.5 0 0 1 7 0', 'M7 8h10v8a5 5 0 0 1-10 0z'],
    'f120': ['M3 5l7 7-7 7M12.5 19.5h9', ''],
    'f02b': [`M2.5 2.5h9.5l9.5 9.5-9.5 9.5-9.5-9.5z${c(7.5, 7.5, 1)}`, ''],
    'f02d': ['M4 20V4.5A2 2 0 0 1 6 2.5h14v19H6a2 2 0 0 1 0-4.5h14', ''],
    'f004': ['', 'M12 21.5C5 16 1.5 12.5 1.5 8 1.5 2.5 9 1 12 6.5 15 1 22.5 2.5 22.5 8c0 4.5-3.5 8-10.5 13.5z'],
    'f1b2': ['M12 2L21 7v10l-9 5-9-5V7zM3 7l9 5 9-5M12 12v10', ''],
    'f0c2': ['', 'M6 19.5a5 5 0 0 1-.8-9.9 7 7 0 0 1 13.3-.6A5.3 5.3 0 0 1 18 19.5z'],
    'f002': [c(10, 10, 7) + 'M15 15l6.5 6.5', ''],
    'f007': ['M3 22c0-9 18-9 18 0', 'M12 2a5 5 0 0 1 0 10 5 5 0 0 1 0-10z'],
    'f0c3': ['M8 2.5h8M9.5 2.5v7L3 21.5h18L14.5 9.5v-7M6.5 15.5h11', ''],
    'f067': ['M12 3v18M3 12h18', ''], 'f068': ['M3 12h18', ''], 'f111': ['', c(12, 12, 7)],
    'f040': ['M3 21l1.5-6L16.5 3l4.5 4.5-12 12z', ''],
  };
  return I;
})();
// Signs that fill the whole height of the line (the blocks of a prompt).
const FULL = {
  'e0b0': (w, a, d) => ['', `M0 ${-a}L${w} ${(d - a) / 2}L0 ${d}z`], 'e0b2': (w, a, d) => ['', `M${w} ${-a}L0 ${(d - a) / 2}L${w} ${d}z`],
  'e0b1': (w, a, d) => [`M0 ${-a}L${w * .92} ${(d - a) / 2}L0 ${d}`, ''], 'e0b3': (w, a, d) => [`M${w} ${-a}L${w * .08} ${(d - a) / 2}L${w} ${d}`, ''],
  'e0b4': (w, a, d) => ['', `M0 ${-a}A${w} ${(a + d) / 2} 0 0 1 0 ${d}z`], 'e0b6': (w, a, d) => ['', `M${w} ${-a}A${w} ${(a + d) / 2} 0 0 0 ${w} ${d}z`],
};
const isIcon = ch => { const h = ch.codePointAt(0).toString(16); return h in ICONS || h in FULL };
const ICON_COUNT = Object.keys(ICONS).length + Object.keys(FULL).length;

// Measures of the letters: cell, stroke, middle of the signs. Read from the font itself, so every sign fits its neighbours.
function measure(family) {
  const x = measure.c ??= document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  x.font = `1000px "${family}"`; const m = s => x.measureText(s), h = m('-'), e = m('='), d = m('.'), H = m('H'), n = m('x');
  const t = h.actualBoundingBoxAscent + h.actualBoundingBoxDescent, ax = -(h.actualBoundingBoxAscent - h.actualBoundingBoxDescent) / 2 || -300;
  const top = -e.actualBoundingBoxAscent, bot = e.actualBoundingBoxDescent;
  return { w: h.width, t, ax, y1: top + t / 2, y2: bot - t / 2, m: Math.max(30, -e.actualBoundingBoxLeft), dot: d.actualBoundingBoxAscent / 2, cap: H.actualBoundingBoxAscent, xh: n.actualBoundingBoxAscent };
}
const SIGNS = ['=>', '->', '!=', '==', '>=', '<=', '|>', '<-', '!==', '===', '<=>', '::', ':=', '||'];
function drawSign(s, M) { // -> [strokes, filled, number of cells]
  const n = s.length, W = n * M.w, { t, ax, y1, y2 } = M, m = M.m, gap = (y2 - y1) / 2, mid = (y1 + y2) / 2, h = gap + t * 1.9, r = v => Math.round(v * 10) / 10;
  const p = (...a) => a.map((v, i) => (i ? 'L' : 'M') + r(v[0]) + ' ' + r(v[1])).join('');
  const dot = (x, y, R) => `M${r(x - R)} ${r(y)}a${r(R)} ${r(R)} 0 1 0 ${r(2 * R)} 0a${r(R)} ${r(R)} 0 1 0 ${r(-2 * R)} 0z`;
  const tip = W - m, eq = (a, b) => p([a, y1], [b, y1]) + p([a, y2], [b, y2]);
  const out = {
    '=>': () => eq(m, tip - gap - t * .55) + p([tip - h, mid - h], [tip, mid], [tip - h, mid + h]),
    '<=>': () => eq(m + gap + t * .55, tip - gap - t * .55) + p([tip - h, mid - h], [tip, mid], [tip - h, mid + h]) + p([m + h, mid - h], [m, mid], [m + h, mid + h]),
    '->': () => p([m, ax], [tip - t * .4, ax]) + p([tip - h * .9, ax - h * .9], [tip, ax], [tip - h * .9, ax + h * .9]),
    '<-': () => p([tip, ax], [m + t * .4, ax]) + p([m + h * .9, ax - h * .9], [m, ax], [m + h * .9, ax + h * .9]),
    '==': () => eq(m, tip), '===': () => { const g = gap * 1.7; return p([m, mid - g], [tip, mid - g]) + p([m, mid], [tip, mid]) + p([m, mid + g], [tip, mid + g]) },
    '!=': () => eq(m, tip) + p([W / 2 + h * .75, mid - h * 1.35], [W / 2 - h * .75, mid + h * 1.35]),
    '!==': () => { const g = gap * 1.7; return p([m, mid - g], [tip, mid - g]) + p([m, mid], [tip, mid]) + p([m, mid + g], [tip, mid + g]) + p([W / 2 + h * .9, mid - h * 1.6], [W / 2 - h * .9, mid + h * 1.6]) },
    '>=': () => { const a = M.w * .42, b = W - a, u = mid + M.xh * .62; return p([a, mid - M.xh * .62], [b, mid - t * .6], [a, u - t * 1.7]) + p([a, u], [b, u]) },
    '<=': () => { const a = M.w * .42, b = W - a, u = mid + M.xh * .62; return p([b, mid - M.xh * .62], [a, mid - t * .6], [b, u - t * 1.7]) + p([a, u], [b, u]) },
    '|>': () => p([M.w * .45, ax - M.xh * .62], [W - m * 1.6, ax], [M.w * .45, ax + M.xh * .62], [M.w * .45, ax - M.xh * .62], [W - m * 1.6, ax]),
    '||': () => p([W / 2 - M.w * .22, -M.cap * 1.12], [W / 2 - M.w * .22, M.cap * .2]) + p([W / 2 + M.w * .22, -M.cap * 1.12], [W / 2 + M.w * .22, M.cap * .2]),
  }[s];
  const R = M.dot || 60, two = x => dot(x, -R, R) + dot(x, -M.xh + R, R);
  if (s === '::') return ['', two(W / 2 - M.w * .3) + two(W / 2 + M.w * .3), n];
  if (s === ':=') return [eq(M.w * .95, tip), dot(M.w * .55, y1 - R * .3, R) + dot(M.w * .55, y2 + R * .3, R), n];
  return [out(), '', n];
}
// Icon -> path in font units with a matrix. "one": fits one cell. "big": reaches into the next one.
function drawIcon(ch, M, size, asc, desc) {
  const h = ch.codePointAt(0).toString(16);
  if (FULL[h]) { const [s, f] = FULL[h](M.w, asc, desc); return { s, f, k: 1, x: 0, y: 0, sw: M.t * .7 } }
  const [s, f] = ICONS[h], small = /^2/.test(h), k = (size === 'big' && !small ? M.w * 1.45 : M.w * .94) / 24;
  return { s, f, k, x: size === 'big' && !small ? M.w * .02 : M.w * .03, y: -M.cap / 2 - 12 * k, sw: M.t * .92 / k };
}
