// What a person drops: a font, a .woff, a .zip from the makers, a licence text. Everything is read here, in the browser.
const MOST = 60e6; // one font larger than this is refused: 60 MB
const inflate = async (part, kind, size) => { // stops as soon as more comes out than was announced
  const r = new Blob([part]).stream().pipeThrough(new DecompressionStream(kind)).getReader(), out = new Uint8Array(size); let at = 0;
  for (let x; !(x = await r.read()).done;) { if (at + x.value.length > size) { r.cancel(); throw 'damaged' } out.set(x.value, at); at += x.value.length }
  if (at !== size) throw 'damaged'; return out;
};
// .woff is a font whose tables are packed one by one. The tables stay byte for byte the same.
async function unwoff(b) {
  const v = new DataView(b.buffer, b.byteOffset, b.byteLength), n = v.getUint16(12), T = []; let size = 12 + n * 16;
  for (let i = 0; i < n; i++) { const o = 44 + i * 20, [tag, at, packed, full, sum] = [0, 4, 8, 12, 16].map(k => v.getUint32(o + k)); if (at + packed > b.length || full > MOST) throw 'damaged'; T.push({ tag, sum, full, data: packed < full ? await inflate(b.subarray(at, at + packed), 'deflate', full) : b.subarray(at, at + full) }); size += full + 3 & ~3 }
  if (size > MOST) throw 'large'; const out = new Uint8Array(size), w = new DataView(out.buffer), k = Math.floor(Math.log2(n || 1)); let at = 12 + n * 16;
  w.setUint32(0, v.getUint32(4)); w.setUint16(4, n); w.setUint16(6, 16 << k); w.setUint16(8, k); w.setUint16(10, n * 16 - (16 << k));
  T.forEach((t, i) => { const o = 12 + i * 16; w.setUint32(o, t.tag); w.setUint32(o + 4, t.sum); w.setUint32(o + 8, at); w.setUint32(o + 12, t.full); out.set(t.data, at); at += t.full + 3 & ~3 }); return out;
}
async function zipList(file) { // the list at the end of a .zip: names and places, nothing is unpacked yet
  const from = Math.max(0, file.size - 66000), end = new Uint8Array(await file.slice(from).arrayBuffer()), e = new DataView(end.buffer); let i = end.length - 22; while (i >= 0 && e.getUint32(i, true) !== 0x06054b50) i--; if (i < 0) throw 'damaged';
  const n = e.getUint16(i + 10, true), size = e.getUint32(i + 12, true), at = e.getUint32(i + 16, true); if (at + size > file.size) throw 'damaged';
  const b = new Uint8Array(await file.slice(at, at + size).arrayBuffer()), v = new DataView(b.buffer), out = [], text = new TextDecoder();
  for (let k = 0, o = 0; k < n && o + 46 <= b.length; k++) { if (v.getUint32(o, true) !== 0x02014b50) throw 'damaged'; const l = v.getUint16(o + 28, true); out.push({ name: text.decode(b.subarray(o + 46, o + 46 + l)), how: v.getUint16(o + 10, true), packed: v.getUint32(o + 20, true), full: v.getUint32(o + 24, true), at: v.getUint32(o + 42, true) }); o += 46 + l + v.getUint16(o + 30, true) + v.getUint16(o + 32, true) }
  return out;
}
async function zipTake(file, e) {
  if (e.full > MOST) throw 'large'; const h = new DataView(await file.slice(e.at, e.at + 30).arrayBuffer()); if (h.byteLength < 30 || h.getUint32(0, true) !== 0x04034b50) throw 'damaged';
  const at = e.at + 30 + h.getUint16(26, true) + h.getUint16(28, true), b = new Uint8Array(await file.slice(at, at + e.packed).arrayBuffer());
  if (e.how === 0) return b; if (e.how !== 8) throw 'damaged'; return inflate(b, 'deflate-raw', e.full);
}
const WEIGHT = { thin: 100, hairline: 100, extralight: 200, ultralight: 200, light: 300, semilight: 350, regular: 400, normal: 400, book: 400, retina: 450, medium: 500, semibold: 600, demibold: 600, bold: 700, extrabold: 800, ultrabold: 800, black: 900, heavy: 900 };
const STYLE = /[-_ ]?(thin|hairline|extralight|ultralight|semilight|light|regular|normal|book|retina|medium|semibold|demibold|extrabold|ultrabold|bold|black|heavy)?[-_ ]?(italic|oblique|it)?$/i;
function nameOf(path) { const base = path.split('/').pop(), stem = base.replace(/\.\w+$/, ''), va = /\[|variable|[-_]VF\b/i.test(path), m = stem.replace(/\[.*/, '').match(STYLE); return { path, base, va, ext: base.split('.').pop().toLowerCase(), stem: stem.replace(/\[.*/, '').replace(STYLE, '').replace(/[-_ ]?(VF|Variable)$/i, '') || stem, weight: WEIGHT[(m[1] || 'regular').toLowerCase()], italic: !!m[2] } }
// The best file for regular, bold, italic, bold italic out of a list of { weight, italic }.
function fourOf(list) {
  const best = (it, want, ok) => list.filter(f => f.italic === it && ok(f.weight)).sort((a, b) => Math.abs(a.weight - want) - Math.abs(b.weight - want))[0] || null;
  return [best(false, 400, w => w < 600), best(false, 700, w => w >= 600), best(true, 400, w => w < 600), best(true, 700, w => w >= 600)];
}
const isLicence = n => /(^|\/)(OFL|LICEN[CS]E|COPYING|UFL)[^/]*$/i.test(n) && !/\.(html?|ttf|otf|pdf)$/i.test(n);
// -> { fonts: [{ name, bytes }], licence: text, more: [other families in the .zip], used } or throws a code: woff2, nofonts, damaged, large
async function readDropped(files, want) {
  const fonts = [], more = []; let licence = '', used = '';
  for (const f of files) {
    const head = new Uint8Array(await f.slice(0, 4).arrayBuffer()), id = String.fromCharCode(...head);
    if (id.startsWith('PK')) {
      const all = (await zipList(f)).filter(e => !/(^|\/)(__MACOSX|\.)/.test(e.name)), F = all.filter(e => /\.(ttf|otf|ttc)$/i.test(e.name)).map(e => ({ ...nameOf(e.name), e })), G = new Map();
      if (!F.length) throw all.some(e => /\.woff2$/i.test(e.name)) ? 'woff2' : 'nofonts';
      for (const x of F) { const k = [x.stem, x.ext, x.va].join('|'); if (!G.has(k)) G.set(k, []); G.get(k).push(x) }
      const rank = g => (g[0].va ? 2 : g[0].ext === 'otf' ? 1 : 0) * 100 + (g.some(x => x.weight === 400 && !x.italic) ? 0 : 50) + g[0].stem.length, S = new Map(); // plain .ttf files first, then the shortest name
      for (const g of [...G.values()].sort((a, b) => rank(a) - rank(b))) if (!S.has(g[0].stem)) S.set(g[0].stem, g);
      const g = S.get(want) || [...S.values()][0]; used = g[0].stem; more.push(...[...S.keys()].filter(k => k !== used));
      for (const x of new Set(g[0].va ? g : fourOf(g).filter(Boolean))) fonts.push({ name: x.base, bytes: await zipTake(f, x.e) });
      const L = all.filter(e => isLicence(e.name) && e.full < 3e5).sort((a, b) => a.name.length - b.name.length)[0]; if (L) licence += new TextDecoder().decode(await zipTake(f, L));
    } else if (id === 'wOF2') throw 'woff2';
    else if (/\.(txt|md)$/i.test(f.name) || isLicence(f.name)) { if (f.size < 3e5) licence += await f.text() }
    else { if (f.size > MOST) throw 'large'; const b = new Uint8Array(await f.arrayBuffer()); fonts.push({ name: f.name, bytes: id === 'wOFF' ? await unwoff(b) : b }) }
  }
  return { fonts, licence, more, used };
}
