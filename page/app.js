'use strict';
const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)], esc = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const Q = new URLSearchParams(location.search); // ?fresh ?lang= ?look= ?theme= ?sample= ?program= ?prompt= : for tests and pictures

/* ---- the parts that are inside ---- */
const part = (name, raw, files, licence, more) => ({ name, raw, files, licence, slots: null, full: false, ...more });
const LETTERS = {
  jb: part('JetBrains Mono', 'RawJB', ['JetBrainsMono-Regular', 'JetBrainsMono-Bold', 'JetBrainsMono-Italic', 'JetBrainsMono-BoldItalic'], 'JetBrains'),
  fira: part('Fira Code', 'RawFira', ['FiraCode-Regular', 'FiraCode-Bold'], 'FiraCode'),
  scp: part('Source Code Pro', 'RawSCP', ['SourceCodePro-Regular', 'SourceCodePro-Bold', 'SourceCodePro-It', 'SourceCodePro-BoldIt'], 'Source-Code-Pro'),
};
const ARABIC = {
  kawkab: part('Kawkab Mono', 'RawKawkab', ['KawkabMono-Regular', 'KawkabMono-Bold'], 'Kawkab', { code: true }),
  plex: part('Plex Sans Arabic', 'RawPlex', ['IBMPlexSansArabic-Regular', 'IBMPlexSansArabic-Bold'], 'IBM-Plex'), readex: part('Readex Pro', 'RawReadex', ['readex-arabic'], 'Readex-Pro', { wide: true }),
  aly: part('Alyamama', 'RawAly', ['alyamama-arabic'], 'Alyamama', { wide: true }), reem: part('Reem Kufi', 'RawReem', ['reem-kufi-arabic'], 'Reem-Kufi', { wide: true }),
};
const ICONS = { nerd: part('Nerd Fonts', '', ['SymbolsNerdFontMono-Regular'], 'Nerd'), ours: part('Fontgraft Icons', '', ['fontgraft-icons'], 'Fontgraft-Icons') };
const SIGNSET = part('', '', []); // stands for "drawn by the tool"
// The signs that the engine can draw. The first 14 are the ones that people know best.
const DRAWN = ['=>', '->', '!=', '==', '>=', '<=', '|>', '<-', '!==', '===', '<=>', '::', ':=', '||', '-->', '<--', '<->', '==>', '<==', '<-->', '<==>', '<|'];

/* ---- choices ---- */
const DEF = { letters: 'jb', italic: 'same', icons: 'one', iconset: 'nerd', signs: 'letters', off: '', arabic: 'plex', fit: 'one', asize: 1, wght: 400, awght: 400, zero: 'font', pick: '', lh: 1.6, name: 'Orchard Mono' };
const VIEW = { prompt: 'blocks', promptText: '', program: 'every', sample: '', code: '', theme: 'night', size: 17, look: '', lang: '', ownFile: '', mine: '' };
const FRESH = Q.has('fresh');
let S = { ...DEF }, V = { ...VIEW }, OWN = {}, live = { sources: false, compare: false, cut: 50, mine: false, fault: '', old: false, rights: null }, store = true;
const PLACE = { letters: 'letters', italic: 'italic', signs: 'signs', arabic: 'arabic', iconset: 'icons' }, ownNow = () => Object.keys(PLACE).filter(k => S[k] === 'own' && !(k === 'iconset' && S.icons === 'none')); // where an own file is in the mix
const KEY = 'fontgraft.1';
try { const o = JSON.parse(!FRESH && localStorage.getItem(KEY) || '{}'); for (const k in DEF) if (typeof o.s?.[k] === typeof DEF[k]) S[k] = o.s[k]; for (const k in VIEW) if (typeof o.v?.[k] === typeof VIEW[k]) V[k] = o.v[k] } catch { store = false }
// From the first change on, the choices of this page count, and no longer those of a link in its address.
const save = () => { V.ownFile = JSON.stringify(Object.fromEntries(ownNow().map(k => [k, OWN[PLACE[k]]?.file || '']))); try { localStorage.setItem(KEY, JSON.stringify({ s: S, v: V })); store = true } catch { store = false } if (store && location.hash.includes('=')) try { history.replaceState(null, '', location.pathname + location.search) } catch { } };
/* the link: choices only, readable */
const pack = () => { const p = new URLSearchParams(); for (const k in DEF) if (S[k] !== DEF[k]) p.set(k, S[k]); return p.toString() };
const unpack = h => { const p = new URLSearchParams(h); for (const k in DEF) if (p.has(k)) { const v = p.get(k); S[k] = typeof DEF[k] === 'number' ? +v || DEF[k] : v.slice(0, 400) } };
let gone = {}; // own files that were in the mix of the last visit (with their names) or of a link (without), and are not here
const missed = files => gone = Object.fromEntries(ownNow().map(k => [k, files[k] || '']));
const read = s => { try { return JSON.parse(s) || {} } catch { return {} } };
// A link replaces the mix on the page. The own mix of the visitor is put aside (V.mine: its choices, the names of its own files), and one click brings it back.
const alike = (a, b) => { const k = p => /\bletters=scp\b/.test(p) ? p.replace(/&?signs=drawn/, '') : p; return k(a || '') === k(b) }; // Source Code Pro has no joined signs, so "drawn" is no choice of the visitor there
const linked = () => { const mix = pack(), files = V.ownFile; S = { ...DEF }; unpack(location.hash.slice(1)); if (mix && !alike(mix, pack()) && !V.mine) V.mine = JSON.stringify({ mix, files }); else if (V.mine && alike(read(V.mine).mix, pack())) V.mine = '' };
if (location.hash.includes('=')) { linked(); missed({}) } else missed(read(V.ownFile || '{}'));
for (const k of ['lang', 'look', 'theme', 'sample', 'prompt', 'program']) if (Q.has(k)) V[k] = Q.get(k);
// what a program does with Arabic order and joined signs: facts of 27 December 2026
const PROGRAM = { every: { order: 1, join: 1 }, iterm: { name: 'iTerm2', order: 1, join: 1 }, wt: { name: 'Windows Terminal', order: 0, join: 1 }, ghostty: { name: 'Ghostty', order: 0, join: 1 }, vscode: { name: 'VS Code', order: 0, join: 0, def: 1 }, alacritty: { name: 'Alacritty', order: 0, join: 0 }, gnome: { name: 'GNOME Terminal', order: 0, join: 0 } };
const has = (o, k) => Object.prototype.hasOwnProperty.call(o, k), clamp = (v, a, z) => Math.min(z, Math.max(a, v));
const fallback = (list, k, own, or) => has(list, k) || k === 'own' && OWN[own] ? k : or;
function legal() {
  S.letters = fallback(LETTERS, S.letters, 'letters', 'jb'); if (S.arabic !== 'none') S.arabic = fallback(ARABIC, S.arabic, 'arabic', 'plex');
  if (S.italic !== 'same') S.italic = fallback(LETTERS, S.italic, 'italic', 'same'); if (S.italic === S.letters && S.italic !== 'own') S.italic = 'same';
  if (!['one', 'big', 'none'].includes(S.icons)) S.icons = 'one'; S.iconset = fallback(ICONS, S.iconset, 'icons', 'nerd'); if (!['one', 'auto', 'two'].includes(S.fit)) S.fit = 'one'; if (!['font', 'slash', 'dot', 'plain'].includes(S.zero)) S.zero = 'font';
  if (!(S.signs === 'own' && OWN.signs) && !(S.signs === 'letters' && L().slots?.[0]?.joined.length)) S.signs = L().slots || S.signs !== 'letters' ? 'drawn' : S.signs;
  S.lh = clamp(S.lh, 1, 1.9); S.asize = clamp(S.asize, .8, 1.25); S.wght = clamp(Math.round(S.wght), 1, 1000); S.awght = clamp(Math.round(S.awght), 1, 1000); V.size = clamp(Math.round(V.size), 11, 34); if (!['night', 'grey', 'day'].includes(V.theme)) V.theme = 'night'; if (!['blocks', 'icons', 'plain', 'own'].includes(V.prompt)) V.prompt = 'blocks'; if (!has(PROGRAM, V.program)) V.program = 'every';
}
const words0 = s => s.split(' ').filter(Boolean), off = () => new Set(words0(S.off)), picks = () => words0(S.pick);
const lang = () => V.lang === 'ar' || V.lang === 'en' ? V.lang : (navigator.language || '').startsWith('ar') ? 'ar' : 'en';
const t = (k, o = {}) => (TEXTS[lang()][k] ?? TEXTS.en[k] ?? k).replace(/\{(\w+)\}/g, (_, x) => o[x] ?? ''), comma = () => lang() === 'ar' ? '، ' : ', ';
const L = () => S.letters === 'own' ? OWN.letters : LETTERS[S.letters], A = () => S.arabic === 'none' ? null : S.arabic === 'own' ? OWN.arabic : ARABIC[S.arabic], IT = () => S.italic === 'same' ? null : S.italic === 'own' ? OWN.italic : LETTERS[S.italic], G = () => S.signs === 'own' ? OWN.signs : S.signs === 'letters' ? L() : SIGNSET;
const IC = () => S.iconset === 'own' ? OWN.icons : ICONS[S.iconset], IU = () => IC().slots ? IC() : ICONS.ours; // until the large set is loaded, our own icons stand in its place, and the page says so
const inUse = () => [L(), A(), IT(), S.signs === 'own' ? G() : null, S.icons === 'none' ? null : IC()].filter(Boolean), whole = () => inUse().every(p => p.full);
const rows = () => { if (S.signs === 'drawn' || !G().slots) return DRAWN; const l = G().slots[0]?.joined || []; return [...DRAWN.filter(x => l.includes(x)), ...l.filter(x => !DRAWN.includes(x))] }; // the best known ones first

/* ---- the engine and the parts: each is loaded when it is needed ---- */
let engine = null, starting = null;
const GIVEN = new Map(), given = (id, s) => GIVEN.set(id, s), coming = new Map(); // every script of a part calls given()
// A part lies inside the page (the one file) or is a script beside it, from the same address.
function script(id) {
  const e = document.getElementById(id); if (e) return Promise.resolve(JSON.parse(e.textContent));
  if (!coming.has(id)) coming.set(id, new Promise((ok, no) => { const s = document.createElement('script'), end = () => { s.remove(); coming.delete(id) }; s.onload = () => { end(); ok(GIVEN.get(id)); GIVEN.delete(id) }; s.onerror = () => { end(); no('net') }; s.src = `parts/${id}.js?v=${PARTS[id][0]}`; document.head.append(s) }));
  return coming.get(id);
}
const TERMS = new Map(), terms = id => TERMS.get(id) || script('l-' + id).then(s => (TERMS.set(id, s), s)); // licence texts, unchanged
const bytesOf = s => { if (Uint8Array.fromBase64) return Uint8Array.fromBase64(s); const b = atob(s), u = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); return u };
const tooOld = () => { live.old = true; $('#old').hidden = false; return 'old' };
const unzipped = async s => { if (!window.DecompressionStream) throw tooOld(); return new Uint8Array(await new Response(new Blob([bytesOf(s)]).stream().pipeThrough(new DecompressionStream('deflate'))).arrayBuffer()) };
const begin = () => starting ??= (async () => {
  try { if (PARTS) await script('engine'); const e = startEngine(await unzipped(FONTGRAFT_PACKED), FONTGRAFT_WORKER, KEPT), a = await e.ask({ do: 'close', font: 0 }); if (['browser', 'engine_stopped'].includes(a.answer.error?.code)) throw 'old'; engine = e }
  catch (e) { starting = null; if (e === 'net' || e === 'old') throw e; throw tooOld() }
})();
const face = async (fam, bytes, bold, italic, wide) => { const f = new FontFace(fam, bytes, { weight: wide ? '100 900' : bold ? '700' : '400', style: italic ? 'italic' : 'normal' }); await f.load(); document.fonts.add(f); return f };
async function style(p, i) {
  const [b, licence] = await Promise.all([script('f-' + p.files[i]).then(unzipped), terms(p.licence)]);
  if (p.raw) { await face(p.raw, b, i & 1, i > 1, p.wide).catch(() => 0); if (!i && (MIX.wait || live.old) && p === L()) { MIX.fam = p.raw; draw() } } // the letters stand there before the engine does
  await begin(); return engine.open(new File([b], p.files[i] + '.ttf'), licence);
}
let rung = false, ring = null; const nudge = () => { rung = true; ring?.() }, nudged = () => rung ? null : new Promise(ok => ring = () => { ring = null; ok() });
// head: the upright letters, enough for a first picture. tail: the other styles, asked for when the picture stands.
const failed = (p, e, k) => { if (e !== 'net' && e !== 'old') console.error(e); p.fail = e; p[k] = null };
const head = p => p.head ??= style(p, 0).then(f => { p.slots = [f, null, null, null]; p.full = p.files.length < 2 }).catch(e => failed(p, e, 'head')).finally(nudge);
const tail = p => p.full ? null : p.tail ??= Promise.all(p.files.slice(1).map((_, i) => style(p, i + 1))).then(r => { p.slots = [p.slots[0], r[0] || null, r[1] || null, r[2] || null]; p.full = true }).catch(e => failed(p, e, 'tail')).finally(nudge);
const load = async p => { await head(p); if (p.slots) await tail(p) };

const ids = p => p.slots.map(s => s ? s.font : null), trimmed = v => { v = [...v]; while (v.length > 1 && v.at(-1) === null) v.pop(); return v };
const axis = p => (p?.slots?.[0] || p?.slots?.[2])?.variable?.axes.find(a => a.tag === 'wght'), BOLDER = 300;
// The four places of a part. A font with many weights is cut at the chosen weight, and 300 above it for bold. At 400 the engine does that by itself.
function places(p, w) {
  const l = ids(p); if (w === 400) return l; const at = (i, w) => { const a = p.slots[i]?.variable?.axes.find(a => a.tag === 'wght'); return a && { font: p.slots[i].font, at: { wght: clamp(w, a.min, a.max) } } };
  return l.map((x, i) => i & 1 ? at(i, w + BOLDER) || x || at(i - 1, w + BOLDER) || null : at(i, w) || x);
}
const PRIVATE = 'E000-F8FF,F0000-10FFFD';
function recipe() {
  const own = places(L(), S.wght), l = [...own], it = IT(); if (it) { const o = places(it, S.wght); l[2] = o[2] ?? o[0]; l[3] = o[3] ?? null }
  const no = off(), on = rows().filter(r => !no.has(r)), r = { name: S.name.trim(), line: S.lh, letters: { font: trimmed(l), choices: picks() }, draw: ['lines', 'blocks', 'braille'], groups: [] };
  if (S.zero !== 'font') r.letters.zero = S.zero;
  r.joined = !on.length ? { from: 'none' } : S.signs === 'drawn' ? { from: 'drawn', rows: on } : { from: S.signs === 'own' ? trimmed(ids(G())) : it ? trimmed(own) : 'letters', without: rows().filter(x => no.has(x)) };
  if (A()) r.arabic = { font: trimmed(places(A(), S.awght)), cells: S.fit, scale: S.asize };
  if (S.icons !== 'none') { const icons = S.icons === 'one' ? 'mono' : 'normal', i = IU(); r.draw.unshift('prompt'); r.groups.push({ font: i.slots[0].font, icons, chars: PRIVATE + (i === ICONS.ours ? ',2713,2717,276F,279C' : ',23FB-23FE,2B58,2665,26A1,2630') }) }
  return r;
}
// What stands on the page: the four finished styles as fonts of this browser. MIX.fam changes with every new mix, so an old letter can never stay.
// wait: nothing is built yet. part: something is still being loaded. quick: only the signs on the page are inside, the whole font comes right after it.
const blame = f => { live.why = f; live.fault = f ? f() : '' }; // what is said above the button, so that it can be said again in the other language
let MIX = { fam: 'Wait', faces: [], made: [], notes: [], wait: true }, count = 0, busy = false, again = false;
const STYLE4 = ['regular', 'bold', 'italic', 'bolditalic'];
const from = () => ({ l: L(), a: A(), s: S.signs === 'drawn' ? null : G(), i: S.icons === 'none' ? null : IU() });
async function publish(files, made, how = {}) {
  const fam = 'Mix' + ++count, faces = []; try { faces.push(...await Promise.all(files.map((f, i) => face(fam, f, i & 1, i > 1)))) } catch { blame(() => t('err.refused')); return verdict() }
  const old = MIX.faces, first = MIX.wait; MIX = { fam, faces, made: how.quick ? MIX.made : made, notes: how.quick ? MIX.notes : how.part ? [] : gather(made), src: from(), ...how }; blame(); live.lost = null; draw(); if (!how.quick) parts(); old.forEach(f => document.fonts.delete(f)); if (first) { performance.mark('first picture'); arrive() }
}
function untouched() { const old = MIX.faces; MIX = { fam: L().raw, faces: [], made: [], notes: [], raw: true, src: from() }; blame(); draw(); parts(); old.forEach(f => document.fonts.delete(f)) } // forbidden: the unchanged font, nothing is built
const gather = made => { const seen = new Map(); for (const m of made) for (const n of m.notes) { if (n.code === 'arabic_over_line' && n.above + n.below < 2) continue; // less than a fifth of a point: nobody sees it
    if (n.code === 'odd_widths' && !L().own) continue; // the fonts that lie inside the page were looked at: a rare sign or two
    const k = n.code + (n.row || n.tag || ''); if (!seen.has(k) || (n.line || 0) > (seen.get(k).line || 0)) seen.set(k, n) } if (new Set(made.map(m => m.characters)).size > 1) seen.set('fewer', { code: 'fewer' }); return [...seen.values()] };
const faultText = e => ['memory'].includes(e.code) ? t('err.memory') : e.code === 'engine_stopped' || e.code === 'browser' ? t('err.engine') : e.code === 'too_many_glyphs' ? t('err.toomany') : t('err.notmade', { code: e.code });
const onPage = () => [...new Set([LINE(), JSON.stringify([termLines(), PROMPT[V.prompt]()]), $('#termin').value, code(), I('f07b')].join(''))].filter(c => c > '\u2190').join('');
async function mix() { // one at a time; a newer question ends the waiting of the older one
  if (busy) { again = true; nudge(); return } busy = true;
  try { do { again = false; await turn() } while (again) } catch (e) { console.error(e); blame(() => t('err.engine')); verdict() } finally { busy = false }
}
async function turn() {
  rung = false; legal(); const icons = S.icons === 'none' ? null : IC(), text = inUse().filter(p => p !== icons), stand = icons && !icons.slots ? [ICONS.ours] : [];
  for (const p of [...text, ...stand]) if (!p.slots) head(p);
  if (live.old) return verdict(); const lost = [...inUse(), ...stand].find(p => p.fail); if (lost) { live.lost = lost; blame(() => t('err.part', { font: lost.name })); return verdict() }
  if (![...text, ...stand].every(p => p.slots)) { verdict(); await nudged(); again = true; return }
  legal(); if (barred()) return untouched();
  const styles = text.every(p => p.full) ? STYLE4 : ['regular'], part = !whole(), r = recipe();
  const build = async only => { const files = [], made = []; for (const s of styles) { const v = await engine.view(r, s, only), bad = v.answer.error || v.answer.stopped && { code: v.answer.stopped }; if (bad) { blame(() => faultText(bad)); live.code = bad; verdict(); return } files.push(v.files[0]); made.push(v.answer.made) } return [files, made] };
  if (icons && IU().slots[0].glyphs > 2000) { const q = await build(onPage()); if (!q) return; await publish(...q, { quick: true, part: MIX.part }); if (again) return }
  const m = await build(); if (!m) return; await publish(...m, { part });
  const d = document.documentElement.dataset; d.ready = 1; if (styles.length > 1) d.step ??= 2; if (!part) { d.step = 3; return }
  text.forEach(tail); if (stand.length && styles.length > 1) head(icons); await nudged(); again = true; // the picture stands: now the other styles, and after them the large icon set
}

/* ---- the text: runs of one kind of sign. The font does the rest. ---- */
const inside = (list, c) => list.some(([a, z]) => c >= a && c <= z), codes = s => s ? s.split(',').map(x => { const [a, z] = x.split('-'); return [parseInt(a, 16), parseInt(z || a, 16)] }) : [];
let ICON = [], MISS = () => false, BEFORE = [];
function cover() { // which private signs the mix has
  const X = MIX.src || from(), own = codes(X.l.slots?.[0]?.private); ICON = !X.i || MIX.raw || MIX.wait ? [] : [...codes(X.i.slots?.[0]?.private), [0xE0A0, 0xE0A0], [0xE0A2, 0xE0A2], [0xE0B0, 0xE0BF], ...(X.i === ICONS.ours ? [[0x2713, 0x2713], [0x2717, 0x2717], [0x276F, 0x276F], [0x279C, 0x279C]] : [])]; MISS = c => !MIX.wait && !inside(ICON, c) && !inside(own, c); BEFORE = OWN.before ? codes(OWN.before.private) : own;
}
// Where the Arabic letters of the samples come from: the chosen font, the letters themselves, or no part of the mix at all (then the browser helps out, and they stay without colour).
const arabicFrom = () => { const X = MIX.src || from(); return X.a && !MIX.raw ? 'g-a' : X.l.slots?.[0]?.arabic === 'yes' ? 'g-l' : 'g-a none' };
const isPrivate = c => c >= 0xE000 && c <= 0xF8FF || c >= 0xF0000, AR = /[\u0600-\u06ff\u200c]+(?:[ \d.,:/%-]*[\u0600-\u06ff\u200c]+)*/g;
function runs(text, o = {}) {
  const no = off(), sign = o.before || MIX.raw ? [] : rows().filter(g => !no.has(g)).sort((a, b) => b.length - a.length), out = []; let buf = '';
  const flush = () => { if (!buf) return; let i = 0; for (const m of buf.matchAll(AR)) { if (m.index > i) out.push({ k: 'l', t: buf.slice(i, m.index) }); out.push({ k: 'a', t: m[0] }); i = m.index + m[0].length } if (i < buf.length) out.push({ k: 'l', t: buf.slice(i) }); buf = '' };
  for (let i = 0; i < text.length;) {
    const c = text.codePointAt(i), ch = String.fromCodePoint(c);
    if (isPrivate(c) || !o.before && c > 0x2700 && inside(ICON, c)) { flush(); out.push({ k: 'i', t: ch, miss: o.before ? !inside(BEFORE, c) : MISS(c) }); i += ch.length; continue }
    const s = sign.find(s => text.startsWith(s, i) && text[i - 1] !== s[0] && text[i + s.length] !== s.at(-1));
    if (s) { flush(); out.push({ k: 's', t: s }); i += s.length } else { buf += ch; i += ch.length }
  } flush(); return out;
}
// A program without right-to-left puts letter after letter from the left, and none of them joins.
const wrong = s => [...s].map((c, i) => (i && !/[\u064b-\u0652\u0670]/.test(c) ? '\u200c' : '') + c).join('');
const html = (text, o = {}) => runs(text, o).map(r => r.k === 'i' && r.miss ? '<span class="miss"> </span>' : r.k === 'a' && o.ltr ? `<bdo dir="ltr" class="g-a">${esc(wrong(r.t))}</bdo>` : `<span class="${r.k === 'a' && !o.before ? arabicFrom() : 'g-' + r.k}"${MIX.wait && r.k !== 'l' && !o.before ? ` style="--n:${r.t.replace(/[\u064b-\u0652\u0670]/g, '').length}"` : ''}>${esc(r.t)}</span>`).join('');
const now = {}, was = { before: true }, inTerm = () => ({ ltr: !PROGRAM[V.program].order });
const cx = document.createElement('canvas').getContext('2d'); let CELL = .6;
const cells = s => { cx.font = `100px "${MIX.fam}"`; return Math.round(cx.measureText(s).width / 100 / CELL) };

/* ---- colours of the code ---- */
const KW = { py: 'from import as def return for in if else elif while not and or class with None True False lambda yield print', sql: 'select from where join left on group by order having as with and or not in is null sum count avg desc asc limit case when then else end between over partition create table insert into values', rs: 'fn let mut pub struct impl match if else for in while return use self Self mod enum true false as where move', ts: 'const let function return if else for of in type interface import export from async await new true false null extends', sh: 'if then else fi for do done in while case esac function local export set echo cd exit' };
KW.ar = KW.py; KW.own = Object.values(KW).join(' ');
const KS = Object.fromEntries(Object.entries(KW).map(([k, v]) => [k, new Set(v.split(' '))]));
function tint(line, lg) {
  const cm = lg === 'sql' ? '--.*' : lg === 'rs' || lg === 'ts' ? '\\/\\/.*' : lg === 'own' ? '(?:#|\\/\\/|-- ).*' : '#.*';
  const re = new RegExp(`(${cm})|([fbr]?"(?:[^"\\\\]|\\\\.)*"|'(?:[^'\\\\]|\\\\.)*'|\`[^\`]*\`)|(\\b\\d[\\d_.]*\\b)|([A-Za-z_]\\w*)(\\()?`, 'g'), out = []; let i = 0;
  for (const m of line.matchAll(re)) {
    if (m.index > i) out.push(['', line.slice(i, m.index)]); i = m.index + m[0].length;
    if (m[1]) out.push(['c', m[1]]); else if (m[2]) out.push(['t', m[2]]); else if (m[3]) out.push(['n', m[3]]);
    else { out.push([KS[lg].has(lg === 'sql' ? m[4].toLowerCase() : m[4]) ? 'k' : m[5] ? 'f' : '', m[4]]); if (m[5]) out.push(['', '(']) }
  } if (i < line.length) out.push(['', line.slice(i)]); return out;
}
/* neighbours without colour are joined first, so that a sign is never cut */
const paintLine = (toks, o) => toks.reduce((a, [c, s]) => { const l = a[a.length - 1]; if (l && l[0] === c) l[1] += s; else a.push([c, s]); return a }, []).map(([c, s]) => c ? `<span class="${c}">${html(s, o)}</span>` : html(s, o)).join('');

/* ---- samples: invented ---- */
const SAMPLE = {
py: `from dataclasses import dataclass

@dataclass
class Tree:
    kind: str
    crates: int = 0

# Every branch keeps its own fruit
def harvest(trees, limit=100):
    good = [t for t in trees if t.crates >= 3]
    for tree in good:
        if tree.kind != "fig":
            print(f"{tree.kind} => {tree.crates}")
    return sum(t.crates for t in good) == limit`,
sql: `-- Which trees gave less than last year?
with yearly as (
    select tree_id, year, sum(crates) as crates
    from harvest
    where kind != 'fig' and year >= 2024
    group by tree_id, year
)
select t.label, y.crates, y.crates - p.crates as change
from yearly y
join yearly p on p.tree_id = y.tree_id and p.year = y.year - 1
join tree t   on t.id = y.tree_id
where y.crates <= p.crates
order by change;`,
rs: `use std::collections::HashMap;

/// Counts the crates of every kind of tree.
pub fn harvest(trees: &[Tree]) -> HashMap<&str, u32> {
    let mut sum = HashMap::new();
    for tree in trees.iter().filter(|t| t.crates >= 3) {
        *sum.entry(tree.kind.as_str()).or_insert(0) += tree.crates;
    }
    match sum.get("fig") {
        Some(&n) if n != 0 => println!("figs: {n}"),
        _ => println!("no figs"),
    }
    sum
}`,
ts: `type Tree = { kind: string; crates: number };

// Only the trees that paid for their water
const good = (trees: Tree[], least = 3) =>
  trees.filter((t) => t.crates >= least);

export function harvest(trees: Tree[]): Map<string, number> {
  const sum = new Map<string, number>();
  for (const { kind, crates } of good(trees)) {
    if (kind !== "fig" || crates === 10) {
      sum.set(kind, (sum.get(kind) ?? 0) + crates);
    }
  }
  return sum;
}`,
sh: `#!/bin/sh
# Water the trees that are still dry
set -eu
limit=3

for tree in trees/*.txt; do
  wet=$(grep -c "water" "$tree" || true)
  if [ "$wet" != "$limit" ]; then
    echo "$tree => watering"
    ./water.sh --tree "$tree" >> water.log
  fi
done`,
ar: `# كم صندوقًا جمعنا هذا الموسم؟
def harvest(trees, limit=100):
    total = 0
    for tree in trees:
        # التين يُحسب وحده
        if tree.kind != "تين":
            total += tree.crates
    return total >= limit             # هل بلغنا الهدف؟

names = {
    "date":  "نخلة",
    "olive": "زيتون",
    "fig":   "تين",
}
print("صباح الخير", "=>", harvest(orchard))` };
const sampleKey = () => SAMPLE[V.sample] || V.sample === 'own' ? V.sample : lang() === 'ar' ? 'ar' : 'py', code = () => sampleKey() === 'own' ? V.code : SAMPLE[sampleKey()];

/* ---- the terminal: a small one, with invented files ---- */
const I = h => String.fromCharCode(parseInt(h, 16));
const PROMPT = {
  blocks: () => [['b1', ` ${I('f015')} ~/orchard `], ['e1', I('e0b0')], ['b2', ` ${I('e0a0')} main `], ['e2', I('e0b0')], ['', ' ']],
  icons: () => [['k', `${I('f07b')} ~/orchard`], ['d', ' on '], ['f', `${I('e0a0')} main`], ['o', ' \u276f ']],
  plain: () => [['d', 'sara@orchard ~ $ ']], own: () => [['', (V.promptText || '~ $').slice(0, 80).replace(/[\r\n]+/g, ' ') + ' ']] };
const CMD = {
  ls: () => [[['k', `${I('f07b')} src`], ['', '   '], ['k', `${I('f07b')} tests`], ['', '   '], ['', `${I('f1c9')} harvest.py`], ['', '   '], ['', `${I('f1c0')} trees.db`], ['', '   '], ['', `${I('f15b')} notes.md`]]],
  'git status': () => [[['d', 'On branch '], ['f', 'main']], [['x', '  modified:  harvest.py']], [['o', '  new file:  notes.md']]],
  'git log': () => lang() === 'ar' ? [[['n', 'a81f0c2 '], ['', 'أضف أسماء الأشجار بالعربية']], [['n', '5be27d9 '], ['', 'صحّح حساب الصناديق']], [['n', '09c4e11 '], ['', 'أول غرسة في البستان']]] : [[['n', 'a81f0c2 '], ['', 'Add tree names in Arabic: نخلة']], [['n', '5be27d9 '], ['', 'Fix a -> b order of crates']], [['n', '09c4e11 '], ['', 'Plant the first tree']]],
  'python -m pytest': () => [[['o', `\u2713 14 passed`], ['d', ' in 0.31s'], ['', `   ${I('f0e7')} fast`]]],
  'cat notes.md': () => [[['b', '# Orchard']], [['', `- [x] water => figs ${I('f06c')}`]], [['', '- [ ] اسأل سارة عن الزيتون']]] };
let session = [];
const start = () => { session = ['git status', 'ls'].map(c => [c, CMD[c]]); if (lang() === 'ar') session = [['git log', CMD['git log']], ['ls', CMD.ls]] };
const command = c => { const s = c.trim(); if (s === 'clear') { session = []; return } session.push([c, CMD[s] || (s ? () => [[['d', t('view.help')]]] : () => [])]); if (session.length > 30) session.shift() };
const termLines = () => session.flatMap(([c, f]) => [[...PROMPT[V.prompt](), ['', c]], ...f()]);

/* ---- drawing the page ---- */
const LINE = () => innerWidth < 700 ? I('e0a0') + ' a != b => مرحبا' : I('e0a0') + ' if (a != b) => "مرحبا"';
const sourceName = k => { const x = (MIX.src || from())[k]; return k === 's' && !x ? t('arabic.words') : x === ICONS.ours ? t('line.icons') : x?.name || '' };
function labels(s) { // the first run of each source, with its place in cells
  let x = 0; const seen = new Set(), out = []; for (const r of runs(s)) { const c = r.k === 'i' ? 1 : MIX.wait ? r.t.length : cells(r.t), lead = r.k === 'l' ? r.t.length - r.t.trimStart().length : 0; if (!seen.has(r.k) && r.t.trim() && !r.miss && !(MIX.raw && r.k !== 'l') && !(r.k === 'a' && !(MIX.src || from()).a)) { seen.add(r.k); out.push({ k: r.k, at: x + lead, n: r.k === 'l' ? r.t.trim().length : c }) } x += c } return { out, n: x };
}
function draw() {
  const root = document.documentElement; cover(); cx.font = `100px "${MIX.fam}"`; CELL = MIX.fam === 'Wait' ? .6 : cx.measureText('n').width / 100 || .6;
  root.style.setProperty('--fam', `"${MIX.fam}"`); for (const st of $$('.stage')) { st.style.setProperty('--sz', V.size + 'px'); st.style.setProperty('--lh', S.lh); st.dataset.theme = V.theme } if (MIX.wait) root.dataset.wait = MIX.fam === 'Wait' ? 'all' : 'parts'; else delete root.dataset.wait; $('#save').disabled = $('#save2').disabled = !!(MIX.wait || MIX.raw); // no picture of a font that is not built, or that forbids it
  const s = LINE(), { out, n } = labels(s), room = $('.line').clientWidth - (innerWidth < 700 ? 28 : 48), big = Math.min(66, Math.floor(room / (n * CELL)));
  $('#stage').style.setProperty('--big', big + 'px'); $('#stage').style.setProperty('--cwbig', big * CELL + 'px'); $('#line').innerHTML = html(s);
  $('#legend').innerHTML = out.map(o => `<span class="g-${o.k}" style="left:${o.at * big * CELL}px;min-width:${o.n * big * CELL - 4}px">${esc(sourceName(o.k))}</span>`).join('');
  let end = -9, row = 0; for (const e of $('#legend').children) { const r = e.getBoundingClientRect(), b = document.createRange(); b.selectNodeContents(e); const tw = b.getBoundingClientRect().width; row = r.left < end + 8 && !row ? 1 : 0; e.classList.toggle('low', !!row); end = Math.max(end, r.left + tw) } $('#legend').classList.toggle('deep', !!$('#legend .low'));
  // terminal
  const T = termLines(), last = PROMPT[V.prompt](), typed = $('#termin').value; $$('#termout,#termline,#termin').forEach(e => e.classList.toggle('nojoin', !PROGRAM[V.program].join));
  $('#termout').innerHTML = T.map(l => paintLine(l, inTerm())).join('\n') + (T.length ? '\n' : ''); const plen = cells(last.map(x => x[1]).join(''));
  $('#termline').innerHTML = paintLine([...last, ['', typed]], inTerm()) + ' '; $('#termin').style.paddingInlineStart = `${plen * CELL}em`;
  $('.term .was').innerHTML = live.compare ? [...T, [...last, ['', typed]]].map(l => paintLine(l, was)).join('\n') : '';
  const miss = V.prompt === 'own' ? [...V.promptText].filter(c => isPrivate(c.codePointAt(0)) && MISS(c.codePointAt(0))).length : 0; $('#promptmiss').hidden = !miss; $('#promptmiss').textContent = t('view.missing', { n: miss });
  // editor
  const src = code().split('\n'), lg = sampleKey(); $('#code').innerHTML = src.map(l => paintLine(tint(l, lg), now)).join('\n') + '\n'; $('#nums').textContent = src.map((_, i) => i + 1).join('\n'); if ($('#codein').value !== code()) $('#codein').value = code();
  const nw = String(src.length).length; $('.edit .was').innerHTML = live.compare ? src.map((l, i) => `<span class="d" style="display:inline-block;text-align:end;width:calc(${nw}ch + 42px);padding-inline-end:18px;font-style:normal">${i + 1}</span>` + paintLine(tint(l, lg), was)).join('\n') : '';
  $$('.was').forEach(e => e.style.fontFamily = `${OWN.before?.raw || L().raw},monospace`); $$('.panes').forEach(e => { e.classList.toggle('cmp', live.compare); e.classList.toggle('src', live.sources) }); $('#cut').hidden = !live.compare; cut();
  // cells beside the choices
  const one = (el, s, no) => { $(el).innerHTML = no ? '' : `<span class="mix">${esc(s)}</span>`; $(el).classList.toggle('off', !!no) }; const no = off(), sg = rows().find(s => s.length === 2 && !no.has(s));
  one('.c-l', 'a'); one('.c-i', S.iconset === 'own' && MISS(0xF07B) ? String.fromCodePoint(codes(IU().slots?.[0]?.private)[0]?.[0] || 0xF07B) : I('f07b'), S.icons === 'none'); one('.c-s', sg || '=>', !sg); one('.c-a', 'ع', !A()); one('.c-d', '0'); $('#alike').textContent = '0O 1lI B8 S5 a g';
}
function cut() { if (!live.compare) return; const p = $('#panes'), w = p.clientWidth, x = w * live.cut / 100, c = $('#cut'); c.style.left = x + 'px'; c.setAttribute('aria-valuenow', Math.round(live.cut)); c.setAttribute('aria-valuetext', t('view.cutlabel', { n: Math.round(live.cut) }));
  $$('.was').forEach(e => { const sc = e.closest('.scroll'); e.style.clipPath = `inset(0 calc(100% - ${x + sc.scrollLeft}px) 0 0)` }) }

/* ---- the choices ---- */
const chip = (group, val, label, on) => `<label><input type="radio" name="${group}" value="${esc(String(val))}"${on ? ' checked' : ''}><span>${label}</span></label>`;
const drawn = (id, s) => { const n = NAMES[id]; return n ? `<svg class="name" viewBox="0 -160 ${n[0]} 208" style="width:${n[0] / 200}em" aria-hidden="true"><path d="${n[1]}"/></svg><span class="vh">${esc(s)}</span>` : esc(s) }, word = p => { const n = NAMES[p.files[0]]; return `<svg class="name word" viewBox="0 -160 ${n[0]} 240" style="width:${n[0] / 200}em" aria-hidden="true"><path d="${n[1]}"/></svg>` };
const lat = (f, s, more = '') => `<bdi style="font-family:${f}${more}">${esc(s)}</bdi>`, put = (id, h) => { const e = $(id); if (e.dataset.h !== h) { e.innerHTML = h; e.dataset.h = h } else e.querySelectorAll('input[type=radio],input[type=checkbox]').forEach(i => i.checked = i.defaultChecked) };
const weight = (id, a, w) => { const e = $(id); $(id + 'box').hidden = !a; if (!a) return; e.min = a.min; e.max = a.max; e.value = w; const x = clamp(w, a.min, a.max), b = clamp(w + BOLDER, a.min, a.max); $(id + 'out').textContent = x + ' · ' + b; e.setAttribute('aria-valuetext', t('weight.say', { regular: x, bold: b })) };
// A font can bring more than a hundred joined signs: they are one stop for the Tab key, the arrow keys walk inside.
const rove = () => { for (const g of ['#signs', '#picks']) { const all = [...$(g).querySelectorAll('input')], on = all.find(i => i === document.activeElement) || all.find(i => (i.dataset.sign || i.dataset.pick) === live[g]) || all[0]; for (const i of all) i.tabIndex = i === on ? 0 : -1; if (on) live[g] = on.dataset.sign || on.dataset.pick } };
for (const g of ['#signs', '#picks']) { $(g).addEventListener('focusin', rove); $(g).addEventListener('keydown', e => {
  const all = [...$(g).querySelectorAll('input')], i = all.indexOf(e.target), on = document.dir === 'rtl' ? -1 : 1; if (i < 0) return; const row = d => { const r = e.target.getBoundingClientRect(), m = r.left + r.width / 2, L = all.map(x => [x, x.getBoundingClientRect()]).filter(([, q]) => d > 0 ? q.top > r.top + 4 : q.top < r.top - 4), y = L.length && (d > 0 ? L[0] : L.at(-1))[1].top; return all.indexOf(L.filter(([, q]) => Math.abs(q.top - y) < 4).sort((a, b) => Math.abs(a[1].left + a[1].width / 2 - m) - Math.abs(b[1].left + b[1].width / 2 - m))[0]?.[0]) };
  const to = { ArrowRight: () => i + on, ArrowLeft: () => i - on, ArrowDown: () => row(1), ArrowUp: () => row(-1), Home: () => 0, End: () => all.length - 1 }[e.key]?.(); if (to === undefined) return; e.preventDefault(); all[to]?.focus() }) }
const useLine = line => { const b = document.createElement('button'); b.type = 'button'; b.className = 'link'; b.textContent = t('note.useline', { line }); b.onclick = () => { S.lh = line; change(); $('#height').focus() }; return b };
const barred = () => L().slots?.some(s => s?.licence.answer === 'forbidden'), ownButton = r => `<button type="button" data-own="${r}">${t('part.own')}</button>`;
function parts() {
  const ae = document.activeElement, q = v => CSS.escape(v), keep = ae?.name && ae.type === 'radio' ? `[name="${ae.name}"]:checked` : ae?.dataset?.sign ? `[data-sign="${q(ae.dataset.sign)}"]` : ae?.id === 'allsigns' ? '#allsigns' : ae?.dataset?.pick ? `[data-pick="${ae.dataset.pick}"]` : ae?.dataset?.own ? `[data-own="${ae.dataset.own}"]` : null;
  put('#letters', Object.entries(LETTERS).map(([k, f]) => chip('letters', k, drawn(f.files[0], f.name), S.letters === k)).join('') + (OWN.letters ? chip('letters', 'own', lat(OWN.letters.raw, OWN.letters.name), S.letters === 'own') : '') + ownButton('letters'));
  const slots = L().slots, own = L().own ? slots[2] || slots[3] : L().files[2];
  put('#italic', `<b>${t('letters.italic')}</b>` + chip('italic', 'same', t(own ? 'letters.same' : 'letters.slant'), S.italic === 'same') + Object.entries(LETTERS).filter(([k, f]) => k !== S.letters && f.files[2]).map(([k, f]) => chip('italic', k, drawn(f.files[2], f.name), S.italic === k)).join('') + (OWN.italic ? chip('italic', 'own', lat(OWN.italic.raw, OWN.italic.name, ';font-style:italic'), S.italic === 'own') : '') + ownButton('italic'));
  $('#iconset').hidden = S.icons === 'none'; put('#iconset', chip('iconset', 'nerd', 'Nerd Fonts' + (PARTS && !ICONS.nerd.head ? ` <small>${t('part.size', { n: Math.round(PARTS['f-' + ICONS.nerd.files[0]][2] / 1e6) })}</small>` : ''), S.iconset === 'nerd') + chip('iconset', 'ours', t('icons.ours', { n: 31 }), S.iconset === 'ours') + (OWN.icons ? chip('iconset', 'own', `<bdi>${esc(OWN.icons.name)}</bdi>`, S.iconset === 'own') : ''));
  put('#icons', chip('icons', 'one', t('icons.one'), S.icons === 'one') + chip('icons', 'big', t('icons.big'), S.icons === 'big') + chip('icons', 'none', t('part.none'), S.icons === 'none') + ownButton('icons')); $('#iconhint').textContent = [S.icons === 'big' ? t('icons.bighint') : '', S.icons !== 'none' && S.iconset === 'nerd' ? t('icons.nerdhint') : ''].filter(Boolean).join(' ');
  put('#signfrom', chip('signs', 'drawn', t('signs.drawn'), S.signs === 'drawn') + (!slots || slots[0].joined.length ? chip('signs', 'letters', t('signs.letters'), S.signs === 'letters') : '') + (OWN.signs ? chip('signs', 'own', lat(OWN.signs.raw, OWN.signs.name), S.signs === 'own') : '') + ownButton('signs'));
  const no = off(), all = rows(); put('#signs', all.map(k => `<label><input type="checkbox" data-sign="${esc(k)}" aria-label="${esc(k)}"${no.has(k) ? '' : ' checked'}><span dir="ltr" class="mix">${esc(k)}</span></label>`).join('') + `<button type="button" id="allsigns">${t(all.some(k => no.has(k)) ? 'signs.all' : 'signs.none')}</button>`);
  $('#signhint').textContent = S.signs === 'drawn' ? t('signs.hint') : t('signs.fonthint', { n: all.length, font: G().name });
  put('#arabic', Object.entries(ARABIC).map(([k, f]) => chip('arabic', k, word(f) + esc(f.name), S.arabic === k)).join('') + (OWN.arabic ? chip('arabic', 'own', `<bdi>${esc(OWN.arabic.name)}</bdi>`, S.arabic === 'own') : '') + chip('arabic', 'none', t('part.none'), S.arabic === 'none') + ownButton('arabic'));
  $('#fit').hidden = $('#asizebox').hidden = !A(); put('#fit', ['one', 'auto', 'two'].map(k => chip('fit', k, t('arabic.' + k), S.fit === k)).join('')); $('#asize').value = S.asize; $('#asizeout').textContent = Math.round(S.asize * 100) + '%'; weight('#wght', barred() ? null : axis(L()) || axis(IT()), S.wght); weight('#awght', axis(A()), S.awght);
  $('#fithint').textContent = !A() ? '' : [t('arabic.' + S.fit + 'hint'), t('arabic.warn'), rows().some(r => !off().has(r)) ? t('arabic.single') : '', A().code || A().own ? '' : t('arabic.missing')].filter(Boolean).join(' ');
  const ar = MIX.notes.find(n => n.code === 'arabic_over_line'), up = ar && Math.min(1.9, Math.ceil(ar.line * 20 - 1e-6) / 20); const upkey = ar && A() && up > S.lh ? lang() + up : ''; if ($('#arline').dataset.h !== upkey) { $('#arline').dataset.h = upkey; $('#arline').innerHTML = ''; if (upkey) { $('#arline').append(t('note.arabic_over_line', { line: up }) + ' ', useLine(up)) } }
  put('#zero', `<b>${t('detail.zero')}</b>` + ['font', 'slash', 'dot', 'plain'].map(k => chip('zero', k, t('detail.zero.' + k), S.zero === k)).join(''));
  const C = (slots?.[0]?.choices || []).filter(c => c.signs).sort((a, b) => (b.tag === 'zero') - (a.tag === 'zero')).slice(0, 40), P = picks(); $('#variants').hidden = !C.length; put('#picks', C.map(c => `<label><input type="checkbox" data-pick="${esc(c.tag)}" aria-label="${esc(c.name || c.tag)}"${P.includes(c.tag) ? ' checked' : ''}><span dir="ltr" title="${esc(c.name || c.tag)}" style="font-family:${L().raw};font-feature-settings:'${esc(c.tag)}'">${esc([...c.signs].filter(x => /[!-~]/.test(x)).slice(0, 4).join('') || [...c.signs].slice(0, 2).join(''))}</span></label>`).join(''));
  $('#zerohint').textContent = MIX.notes.some(n => n.code === 'zero_not_possible') ? t('note.zero_not_possible') : '';
  $('#linked').hidden = !V.mine; const ln = slots?.[0]?.line, off2 = ln >= 1 && ln <= 1.9 && Math.abs(ln - S.lh) > .02 ? lang() + L().name + ln : ''; if ($('#lineown').dataset.h !== off2) { $('#lineown').dataset.h = off2; $('#lineown').innerHTML = ''; if (off2) $('#lineown').append(t('detail.lineown', { font: L().name, line: ln }) + ' ', useLine(ln)) }
  $('#height').value = S.lh; $('#heightout').textContent = S.lh.toFixed(2); if (document.activeElement !== $('#name')) $('#name').value = S.name;
  $('#prompt').value = V.prompt; const pr = PROGRAM[V.program]; $('#program').innerHTML = Object.entries(PROGRAM).map(([k, p]) => `<option value="${k}">${p.name || t('view.every')}</option>`).join(''); $('#program').value = V.program; $('#proghint').textContent = [pr.order ? '' : t('view.noorder'), pr.join ? '' : t(pr.def ? 'view.nojoindefault' : 'view.nojoin')].filter(Boolean).join(' '); $('#promptown').hidden = V.prompt !== 'own'; if (document.activeElement !== $('#promptown')) $('#promptown').value = V.promptText; $('#sample').value = sampleKey(); $('#theme').value = V.theme; $('#sources').checked = live.sources; $('#compare').checked = live.compare; $('#beforefile').hidden = !live.compare;
  if (keep && !document.contains(ae)) $(keep)?.focus(); rove(); verdict();
}

/* ---- name, licence and button: one place decides whether a download is possible ---- */
const partsOf = () => [L(), IT(), S.signs === 'own' ? G() : null, A(), S.icons !== 'none' && S.iconset !== 'ours' ? IC() : null].filter(Boolean);
function nameFault(n, r) {
  n = n.trim(); const p = r?.name_problem, low = n.toLowerCase(), bare = s => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');
  for (const f of partsOf()) if (bare(n) === bare(f.name)) return t('name.same', { font: f.name });
  for (const f of partsOf()) for (const [re, w] of RESERVED) if (re.test(f.name)) for (const x of w) if (bare(n).includes(bare(x))) return t('name.taken', { word: x, font: f.name });
  if (!p) return n || r ? '' : t('name.empty');
  if (p.code === 'name_reserved') { const f = partsOf().find(f => f.slots?.some(s => s && (s.family === p.word || s.licence.reserved.includes(p.word)))); return t('name.taken', { word: p.word, font: f?.name || p.word }) }
  return p.code === 'name_missing' ? t('name.empty') : p.code === 'name_too_long' ? t('name.long', { n: 27 }) : p.code === 'name_is_style' ? t('name.style') : /^[^A-Za-z]/.test(n) && /^[\w .-]+$/.test(n) ? t('name.first') : t('name.letters');
}
const noteText = n => { const v = { ...n, styles: MIX.made.filter(m => m.notes.some(x => x.code === n.code)).map(m => t('get.' + m.style)).join(comma()) }; for (const k of ['letters', 'also', 'rows']) if (Array.isArray(v[k])) v[k] = v[k].slice(0, 12).join(k === 'letters' ? ' ' : '  '); if (n.code === 'arabic_over_line') v.line = Math.min(1.9, Math.ceil(n.line * 20 - 1e-6) / 20); return has(TEXTS.en, 'note.' + n.code) ? t('note.' + n.code, v) : n.code };
const own = fonts => t('lic.private', { font: fonts.join(comma()) }); // the same sentence as in the font and in the list of the download
// One sentence for each font whose rights are not clear: a text of another font, a licence with conditions, a licence in own words, or nothing at all.
const unclear = P => { const n = f => [...new Set(P.filter(f).map(p => p.family))], says = p => p.licence.name || ['licence', 'text', 'other_text'].includes(p.licence.place) && p.licence.proof, none = n(p => !says(p)), out = none.length ? [t('lic.unknown', { font: none.join(comma()) })] : []; for (const f of n(says)) { const l = P.find(p => p.family === f && says(p)).licence; out.push(t(l.place === 'other_text' ? 'lic.othertext' : l.name ? 'lic.check' : 'lic.unread', { font: f, licence: l.name, line: '\u2068' + (l.proof.length > 160 ? l.proof.slice(0, 160) + '…' : l.proof) + '\u2069' })) } return out.join(' ') };
let asked = 0; const say = (e, s) => { if (e.textContent !== s) e.textContent = s }; // the same words again would be read aloud again
async function verdict() {
  const me = ++asked, ready = engine && whole(), late = inUse().find(p => !p.full); const r = ready ? (await engine.rights(recipe())).answer : null; if (me !== asked) return; const R = r && !r.error ? r : null; live.rights = R;
  const nf = R ? nameFault(S.name, R) : '', h = $('#namehint'), w = R?.parts.flatMap(p => p.licence.reserved)[0]; say(h, nf || (w ? t('name.why', { word: w }) : t('name.whyplain'))); h.classList.toggle('bad', !!nf); $('#name').setAttribute('aria-invalid', !!nf);
  const no = R?.answer === 'forbidden' ? R.parts.find(p => p.licence.answer === 'forbidden') : null, cl = !no && R?.clash, ask = !no && !cl && R?.answer === 'not_clear' ? [...new Set(R.parts.filter(p => p.licence.answer === 'not_clear').map(p => p.family))] : null, box = $('#lic');
  if (ask) { if (!ask.every(f => live.mineFor?.includes(f))) live.mine = false; live.asked = ask } // a tick counts for the fonts that were named beside it, not for one that comes later
  box.className = 'lic' + (!R ? ' wait' : no || cl ? ' no' : ask ? ' ask' : ''); // the green mark stands only behind a proof
  const hl = no || cl ? `${esc(no ? t('lic.forbidden', { font: no.family }) : t('lic.conflict', { one: cl[0], two: cl[1] }))}<button type="button" id="other">${t('lic.other')}</button>` : ask ? `${esc(unclear(R.parts.filter(p => p.licence.answer === 'not_clear')))}<label><input type="checkbox" id="mine"${live.mine ? ' checked' : ''}><span>${t('lic.mine')}</span></label>` : R ? t('lic.ok') : live.lost || live.old ? '' : t('lic.wait'); box.hidden = !hl; if (box.dataset.h !== hl) { box.innerHTML = hl; box.dataset.h = hl }
  const seen = new Set(); $('#licparts').innerHTML = (R?.parts || []).filter(p => !seen.has(p.family) && seen.add(p.family)).map(p => `<p><b><bdi>${esc(p.family)}</bdi></b>: ${esc(p.licence.answer === 'forbidden' ? t('lic.forbid') : p.licence.name === 'OFL' ? 'SIL Open Font License 1.1' : p.licence.name || t(['licence', 'text', 'other_text'].includes(p.licence.place) ? 'lic.strange' : 'lic.none'))}${p.licence.proof ? `<q dir="auto">${esc(p.licence.proof.slice(0, 220))}</q>` : ''}${p.full_text ? '' : `<br>${t('lic.fulltext')}`}</p>`).join('') + (S.signs === 'drawn' ? `<p><b>${t('part.signs')}</b>: ${t('lic.drawn')}</p>` : '') + `<p>${ask ? esc(own(ask)) + ' ' : no || cl ? '' : (R?.licence === 'OFL' ? t('lic.nosell') + ' ' : '') + t('lic.keep') + ' '}${t('lic.advice')}</p>`;
  const notes = MIX.raw || MIX.part || live.fault ? [] : MIX.notes; $('#known').hidden = !notes.length; $('#known summary').textContent = notes.length === 1 ? t('known.one') : t('known.title', { n: notes.length }); $('#knownlist').innerHTML = notes.map(n => `<li>${esc(noteText(n))}</li>`).join('');
  say($('#fault'), live.fault); $('#retry').hidden = !live.lost; const g = $('#get'); say(g, live.making ? t('get.wait') : late && !live.lost && !live.old ? t('get.loading', { font: late.name }) : t('get.button')); g.disabled = !!(!R || nf || no || cl || ask && !live.mine || live.old || live.fault || live.making || MIX.part || MIX.raw || !MIX.made.length);
  const by = c => MIX.made.filter(m => m.notes.some(n => n.code === c)).map(m => t('get.' + m.style)).join(comma()), a = by('italic_is_made'), b = by('bold_is_made'); $('#getnote').textContent = no || live.fault ? '' : [a && t('get.note', { styles: a }), b && t('get.notebold', { styles: b })].filter(Boolean).join(' ');
  $('#keep').textContent = store ? t('keep.text') : t('keep.nostore');
}
function words() {
  const l = lang(), h = document.documentElement; h.lang = l; h.dir = l === 'ar' ? 'rtl' : 'ltr'; delete h.dataset.hold; document.title = t('app.title');
  $$('[data-t]').forEach(e => e.textContent = t(e.dataset.t)); $$('[data-t-label]').forEach(e => e.setAttribute('aria-label', t(e.dataset.tLabel))); $$('[data-t-place]').forEach(e => e.placeholder = t(e.dataset.tPlace)); $$('[data-dir]').forEach(e => e.dir = h.dir); $('#lang').lang = l === 'ar' ? 'en' : 'ar';
  h.dataset.look = V.look || (matchMedia('(prefers-color-scheme:dark)').matches ? 'dark' : 'light');
}
// On a phone the choices come right after the terminal. The editor and the tools for looking stand below them.
const small = matchMedia('(max-width:900px)');
function place() { const s = small.matches; if (s) { $('#stage2').prepend($('#tools')); $('#panes2').append($('#edit'), $('#cut')) } else { $('#stage').insertBefore($('#tools'), $('#panes')); $('#panes').append($('#edit'), $('#cut')) } $('#stage2').hidden = !s }
const change = () => { for (const p of [...Object.values(LETTERS), ...Object.values(ARABIC), ...Object.values(ICONS)]) p.fail = null; live.lost = null; legal(); save(); parts(); mix() };
let tt; const toast = s => { $('#toast').textContent = s; clearTimeout(tt); tt = setTimeout(() => $('#toast').textContent = '', 6000) };

/* ---- own files ---- */
const BOX = { letters: 'letters', italic: 'letters', before: 'letters', icons: 'icons', signs: 'signs', arabic: 'arabic' };
// text and labels are functions, so that a change of the language says them again
const TOLD = {}, msg = (role, text, buttons = [], soft) => { const e = $(`#p-${BOX[role]} .msg`); TOLD[BOX[role]] = text ? [role, text, buttons, soft] : null; e.className = 'msg' + (soft ? ' soft' : ''); e.innerHTML = text ? esc(text()) + (buttons.length ? '<br>' : '') : ''; for (const [label, f] of buttons) { const b = document.createElement('button'); b.type = 'button'; b.textContent = label(); b.onclick = f; e.append(b) } };
const sayAgain = () => { for (const a of Object.values(TOLD)) if (a) msg(...a); if (live.why) blame(live.why); toast('') };
const sayGone = () => { for (const [k, file] of Object.entries(gone)) msg(PLACE[k], () => file ? t('keep.again', { file }) : t('link.own'), [], true); if (Object.values(gone).includes('')) toast(t('link.own')); gone = {} }; // a link is often opened on a phone, where the parts stand below the first screen
let ownN = 0;
async function drop(files, role, want) {
  files = [...files]; if (!files.length) return; const first = files[0].name, at = role === 'auto' ? 'letters' : role; let d;
  toast(t('get.wait')); try { await begin() } catch { return toast('') }
  try { d = await readDropped(files, want) } catch (e) { toast(''); if (role === 'before' && e === 'woff2') return before(files[0]); return msg(at, () => t(typeof e === 'string' ? 'err.' + e : 'err.damaged', { file: first })) }
  toast('');
  if (!d.fonts.length) { if (d.licence && live.last) { const l = live.last; await take(l.fonts, l.role, d.licence, l.file, l.more, l.files, l.want); const o = OWN[live.last.role]; return o?.slots.some(s => s?.licence.place === 'other_text') ? null : toast(t('lic.added', { font: o?.name || '' })) } return msg(at, () => t('err.notfont', { file: first })) }
  await take(d.fonts, role, d.licence, first, d.more.map(n => [n, () => drop(files, role, n)]), files);
}
async function before(file) { const raw = 'Own' + ++ownN; try { await face(raw, await file.arrayBuffer(), 0, 0) } catch { return msg('before', () => t('err.damaged', { file: file.name })) } OWN.before = { name: file.name, raw, private: '' }; live.compare = true; msg('before', ''); parts(); draw() }
// more: other families that can be taken instead, [name, what a click does]. want: this family out of the fonts
async function take(fonts, role, licence, file, more = [], files = [], want) {
  const got = []; for (const f of fonts.slice(0, 40)) {
    const r = await engine.open(new File([f.bytes], f.name), licence); if (r.error) { const c = r.error.code; if (!got.length && f === fonts.at(-1)) return msg(role === 'auto' ? 'letters' : role, () => t({ not_a_font: 'err.notfont', web_font: 'err.woff2', damaged: 'err.damaged', unsupported: 'err.unsupported', memory: 'err.memory' }[c] || 'err.damaged', { file: f.name })); continue }
    got.push({ ...r, bytes0: f.bytes, src: f });
    for (let i = 1; i < Math.min(r.fonts_in_file, 16); i++) { const x = await engine.open(new File([f.bytes], f.name), licence, i); if (!x.error) got.push({ ...x, src: f }) } // a collection: several styles in one file
  }
  const fam = new Map(); for (const g of got) { if (!fam.has(g.family)) fam.set(g.family, []); fam.get(g.family).push(g) } if ([...fam.keys()].some(k => k[0] !== '.')) for (const k of fam.keys()) if (k[0] === '.') fam.delete(k); // a name with a dot in front: a font that a system hides
  const all = [...fam.values()].sort((a, b) => b.length - a.length);
  const kind = ([f]) => f.counts.icons > 100 && f.counts.latin < 60 ? 'icons' : f.cell === null && f.arabic === 'yes' ? 'arabic' : 'letters', only = (l, r, more) => take([...new Set(l.map(g => g.src))], r, licence, l[0].src.name, more, files, l[0].family);
  let list = want === undefined ? all[0] : fam.get(want); if (all.length > 1 && want === undefined) { // several families at once: one for each place, the others are offered
    const at = l => role === 'auto' ? kind(l) : role, first = new Map(), rest = new Map(); for (const l of all) { const k = at(l); if (!first.has(k)) first.set(k, l), rest.set(k, []); else rest.get(k).push([l[0].family, () => only(l, k)]) }
    for (const [k, l] of first) await only(l, k, l === all[0] ? [...rest.get(k), ...more] : rest.get(k)); return }
  const one = list[0], name = one.family || file; if (role === 'auto') role = kind(list);
  const same = OWN[role]; if (same && same.name === name && role !== 'before') list = [...list, ...same.slots.filter(Boolean)]; // one more style of the same family; the new file wins
  { const seen = new Set(), key = g => g.weight + (g.italic ? 'i' : ''); list = list.filter(g => !seen.has(key(g)) && seen.add(key(g))) }
  let slots = fourOf(list); if (role === 'italic') { const i = slots[2] || slots[3] || slots[0] || slots[1]; slots = [null, null, i, i === slots[3] ? null : slots[3]] } else if (!slots[0]) slots[0] = slots[1] || slots[2] || slots[3]; if (slots[1] === slots[0]) slots[1] = null;
  const main = slots.find(Boolean), refuse = (k, b) => msg(role, () => t(k, { font: name }), b);
  if (role !== 'before') {
    const asArabic = main.arabic === 'yes' ? [[() => t('err.asarabic'), () => { msg(role, ''); take(fonts, 'arabic', licence, file) }]] : [];
    if (['letters', 'italic', 'signs'].includes(role)) {
      if (main.counts.latin < 60) return refuse('err.noletters', main.counts.icons ? [[() => t('part.dropicons'), () => { msg(role, ''); take(fonts, 'icons', licence, file) }]] : asArabic);
      if (main.cell === null) return refuse('err.notfixed', asArabic);
    }
    if (role === 'arabic' && main.arabic !== 'yes') return refuse({ none: 'err.noarabic', no_forms: 'err.noforms', not_level: 'arabic.nogrid' }[main.arabic]);
    if (role === 'icons' && !main.counts.icons) return refuse('err.noicons'); if (role === 'signs' && !main.joined.length) return refuse('err.nosigns');
    if (role !== 'letters' && list.some(s => s.licence.answer === 'forbidden')) return refuse('err.forbidpart');
  }
  const raw = 'Own' + ++ownN; for (let i = 0; i < 4; i++) if (slots[i]?.bytes0) await face(raw, slots[i].bytes0, i & 1, i > 1, !!slots[i].variable).catch(() => 0); // only for the small samples: the browser may refuse a file that the engine can read
  const o = OWN[role] = { own: true, full: true, name, raw, slots, file, private: main.private }; live.last = { fonts, role, file, more, files, want }; live.mine = false;
  if (role === 'before') live.compare = true; else if (role === 'letters') { S.letters = 'own'; S.wght = 400; S.pick = ''; S.zero = 'font'; S.signs = main.joined.length ? 'letters' : 'drawn' } else if (role === 'icons') { S.iconset = 'own'; if (S.icons === 'none') S.icons = 'one' } else { S[role] = 'own'; if (role === 'arabic') S.awght = 400 }
  const others = more.slice(0, 5).map(([n, f]) => [() => n, () => { msg(role, ''); f() }]);
  msg(role, others.length ? () => t('pack.others', { font: name }) : role === 'letters' && main.variable && !barred() ? () => t('pack.var', { font: name }) : '', others, true); change();
}
let role = 'letters'; $('#choices').addEventListener('click', e => { const o = e.target.closest('[data-own]')?.dataset.own; if (o) { role = o; $('#file').click() } if (e.target.id === 'allsigns') { const all = rows(), no = off(); S.off = all.some(k => no.has(k)) ? '' : all.join(' '); change() } if (e.target.id === 'other') {
  const bad = s => s?.licence.answer === 'forbidden'; if (live.rights?.clash || L().slots.some(bad)) { S.letters = 'jb'; if (S.signs === 'drawn') S.signs = 'letters' } if (live.rights?.clash) { S.italic = 'same'; S.signs = 'letters'; S.arabic = DEF.arabic; S.iconset = 'nerd' } change(); $('#name').focus() } });
$('#beforefile').onclick = () => { role = 'before'; $('#file').click() }; $('#retry').onclick = change; addEventListener('online', () => live.lost && change());
// A font begins to load when the pointer comes near it, so the click finds it ready.
$('#choices').addEventListener('pointerover', e => { const i = e.target.closest('label')?.querySelector('input[type=radio]'), p = i && ({ letters: LETTERS, italic: LETTERS, arabic: ARABIC }[i.name] || {})[i.value]; if (p && !p.fail && whole()) load(p) });
$('#lic').addEventListener('change', e => { if (e.target.id === 'mine') { live.mine = e.target.checked; live.mineFor = live.asked; verdict() } });
$('#file').onchange = e => { const fs = [...e.target.files]; e.target.value = ''; drop(fs, role) };
const over = on => $('#drop').hidden = !on; addEventListener('dragover', e => { e.preventDefault(); if (![...e.dataTransfer.types].includes('Files')) return; over(true); $$('#drop b').forEach(b => b.classList.toggle('over', b === e.target)) }); addEventListener('dragleave', e => { if (!e.relatedTarget) over(false) });
addEventListener('drop', e => { e.preventDefault(); over(false); const role = e.target.dataset?.role || 'auto', files = [...e.dataTransfer.files], dirs = [...e.dataTransfer.items || []].map(i => i.webkitGetAsEntry?.()); // must be asked before the first wait
  if (!dirs.some(d => d?.isDirectory)) return drop(files, role); Promise.all(files.map((f, i) => dirs[i]?.isDirectory ? readFolder(dirs[i]) : f)).then(l => drop(l, role), () => msg(role === 'auto' ? 'letters' : role, () => t('err.nofonts', { file: files[0].name }))) });

/* ---- everything that a person can do ---- */
$('#choices').addEventListener('submit', e => e.preventDefault());
$('#choices').addEventListener('change', e => { const x = e.target; if (x.type === 'radio') { const old = S[x.name]; S[x.name] = x.value; msg({ iconset: 'icons', fit: 'arabic', zero: 'letters' }[x.name] || x.name, ''); if (x.name === 'arabic') S.awght = 400; if (x.name === 'letters' && old !== x.value) { S.pick = ''; S.wght = 400; const l = old === 'own' ? OWN.letters : LETTERS[old]; if (S.signs === 'drawn' && !l?.slots?.[0]?.joined.length) S.signs = 'letters' } change() } else if (x.dataset.sign) { const o = off(); x.checked ? o.delete(x.dataset.sign) : o.add(x.dataset.sign); S.off = [...o].join(' '); change() } else if (x.dataset.pick) { const p = new Set(picks()); x.checked ? p.add(x.dataset.pick) : p.delete(x.dataset.pick); S.pick = [...p].join(' '); change() } });
$('#height').oninput = e => { S.lh = +e.target.value; change() }; $('#wght').oninput = e => { S.wght = +e.target.value; change() }; $('#awght').oninput = e => { S.awght = +e.target.value; change() }; $('#asize').oninput = e => { S.asize = +e.target.value; change() }; $('#name').oninput = e => { S.name = e.target.value; save(); verdict() };
$('#sources').onchange = e => { live.sources = e.target.checked; draw() }; $('#compare').onchange = e => { live.compare = e.target.checked; $('#beforefile').hidden = !live.compare; draw() };
// A click on a piece of the big line, or on its name, goes to the place where it is chosen.
$('.line').addEventListener('click', e => { const k = e.target.closest('[class^=g-]')?.className[2], p = { l: 'letters', i: 'icons', s: 'signs', a: 'arabic' }[k]; if (!p) return; const x = $(`#p-${p}`); x.scrollIntoView({ block: small.matches ? 'center' : 'start', behavior: matchMedia('(prefers-reduced-motion:reduce)').matches ? 'auto' : 'smooth' }); x.querySelector('input:checked')?.focus({ preventScroll: true }) });
$('#smaller').onclick = () => { V.size = Math.max(11, V.size - 1); draw(); save() }; $('#larger').onclick = () => { V.size = Math.min(34, V.size + 1); draw(); save() };
const see = () => { legal(); save(); draw(); parts() };
$('#theme').onchange = e => { V.theme = e.target.value; see() }; $('#program').onchange = e => { V.program = e.target.value; if (!has(PROGRAM, V.program)) V.program = 'every'; if (!PROGRAM[V.program].order && !session.some(([c]) => c === 'git log')) command('git log'); see(); $('#termscroll').scrollTop = 1e6 }; $('#prompt').onchange = e => { V.prompt = e.target.value; see(); if (V.prompt === 'own') $('#promptown').focus() }; $('#promptown').oninput = e => { V.promptText = e.target.value; draw(); save() };
$('#sample').onchange = e => { V.sample = e.target.value; if (V.sample === 'own' && !V.code) V.code = SAMPLE.py; draw(); save(); if (V.sample === 'own') $('#codein').focus() };
$('#codein').oninput = e => { V.code = e.target.value; V.sample = 'own'; $('#sample').value = 'own'; draw(); save() };
$('#termin').oninput = () => draw(); $('#termin').onkeydown = e => { if (e.key === 'Enter') { e.preventDefault(); command(e.target.value); e.target.value = ''; draw(); const s = $('#termscroll'); s.scrollTop = s.scrollHeight; $('#termlog').textContent = (session.at(-1)?.[1]() || []).map(l => l.map(x => x[1]).join('')).join('. ') } };
$('#term .scroll').onclick = () => { if (!String(getSelection())) $('#termin').focus({ preventScroll: true }) }; $$('.scroll').forEach(s => s.onscroll = cut);
const C = $('#cut'), slide = e => { const r = $('#panes').getBoundingClientRect(); live.cut = clamp((e.clientX - r.left) / r.width * 100, 0, 100); cut() }; C.onpointerdown = e => { C.setPointerCapture(e.pointerId); C.onpointermove = slide }; C.onpointerup = () => C.onpointermove = null;
C.onkeydown = e => { const d = { ArrowLeft: -2, ArrowRight: 2, PageDown: -10, PageUp: 10, Home: -100, End: 100 }[e.key]; if (d) { e.preventDefault(); live.cut = clamp(live.cut + d, 0, 100); cut() } };
$('#lang').onclick = () => { V.lang = lang() === 'ar' ? 'en' : 'ar'; if (session.length <= 2) start(); words(); draw(); sayAgain(); parts(); save() }; $('#look').onclick = () => { V.look = document.documentElement.dataset.look === 'dark' ? 'light' : 'dark'; words(); save() };
$('#share3').onclick = $('#share2').onclick = $('#share').onclick = async () => { const p = pack() || 'letters=' + S.letters, u = location.href.split('#')[0].split('?')[0] + '#' + p; try { history.replaceState(null, '', '#' + p) } catch { } const mine = [...new Set(ownNow().map(k => OWN[PLACE[k]]?.file).filter(Boolean))].join(comma()); try { await navigator.clipboard.writeText(u); toast(mine ? t('top.sharedown', { file: mine }) : t('top.shared')) } catch { toast(t('top.nocopy')) } };
$('#reset').onclick = () => { $('#sure').hidden = false; $('#reset').hidden = true; $('#no').focus() }; $('#no').onclick = () => { $('#sure').hidden = true; $('#reset').hidden = false; $('#reset').focus() };
$('#yes').onclick = () => { const keep = { lang: V.lang, look: V.look }; S = { ...DEF }; V = { ...VIEW, ...keep }; OWN = {}; live.mine = false; live.compare = live.sources = false; live.last = null; ['letters', 'icons', 'signs', 'arabic'].forEach(p => msg(p, '')); start(); try { history.replaceState(null, '', location.pathname) } catch { } try { localStorage.removeItem(KEY) } catch { } legal(); words(); draw(); parts(); mix(); $('#no').onclick() };

/* ---- the download and the window after it ---- */
const give = (data, name, type) => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([data], { type })); a.download = name; document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 60000) };
const ED = {
  'VS Code': n => ['settings.json', `"editor.fontFamily": "${n}",\n"editor.fontLigatures": true,\n"terminal.integrated.fontFamily": "${n}",\n"terminal.integrated.fontLigatures.enabled": true`], 'Zed': n => ['settings.json', `"buffer_font_family": "${n}"`], 'JetBrains': n => [null, `Font: ${n}\nEnable ligatures: on`], 'Vim, Neovim': n => ['vimrc / init.vim (GUI)', `set guifont=${n.replace(/ /g, '\\ ')}:h14`],
  'Windows Terminal': n => ['@get.wtpath', n, 'get.wtjson', `"font": { "face": "${n}" }`], /* by clicks first: a whole block for settings.json would be there twice */ 'Ghostty': n => ['config', `font-family = ${n}`], 'kitty': n => ['kitty.conf', `font_family ${n}`], 'WezTerm': n => ['wezterm.lua', `config.font = wezterm.font("${n}")`], 'Alacritty': n => ['alacritty.toml', `[font]\nnormal = { family = "${n}" }`] };
let os = /Mac|iPhone|iPad/.test(navigator.platform) ? 'mac' : /Win/.test(navigator.platform) ? 'win' : 'linux', ed = 'VS Code', done = null;
function sourceFile(i) { const l = [...L().slots], it = IT(); if (it) { l[2] = it.slots[2] || it.slots[0]; l[3] = it.slots[3] } return [[0, 1, 2, 3], [1, 0, 3, 2], [2, 0, 3, 1], [3, 2, 1, 0]][i].map(k => l[k]).find(Boolean)?.file || '' }
function box() {
  const { name: n, made, zip } = done; $('#dlgt').textContent = t('get.title', { name: n }); $('#saved').textContent = t('get.saved', { file: zip });
  put('#styles', made.map((m, i) => { const c = k => m.notes.some(x => x.code === k), a = c('italic_is_made'), b = c('bold_is_made'); return `<li><b style="${i % 2 ? 'font-weight:700;' : ''}${i > 1 ? 'font-style:italic' : ''}">${esc(n)}</b><small>${t('get.' + m.style)}${comma()}<bdi>${esc(t(a && b ? 'get.both' : a ? 'get.slant' : b ? 'get.thick' : 'get.from', { file: done.from[i] }))}</bdi></small></li>` }).join('')); $('#upright').hidden = !done.arabic;
  put('#os', [['win', 'Windows'], ['mac', 'Mac'], ['linux', 'Linux']].map(([v, l]) => chip('os', v, l, os === v)).join('')); $('#oshow').textContent = t('get.' + os, { n: made.length });
  put('#ed', Object.keys(ED).map(v => chip('ed', v, v, ed === v)).join('')); const [f, x, k, more] = ED[ed](n); $('#edfile').textContent = f?.[0] === '@' ? t(f.slice(1)) : f || t('get.path'); $('#edfile').dir = f && f[0] !== '@' ? 'ltr' : document.dir; $('#geticons').hidden = !done.icons; $('#edmore').hidden = !k; $('#edmore p').textContent = k ? t(k) : ''; $('#edmore pre').textContent = more || ''; $('#private').hidden = !done.own; $('#private').textContent = done.own || ''; $('#edset').textContent = x; $('#ednote').textContent = ed === 'Alacritty' ? t('view.nojoin') : '';
}
$('#get').onclick = async () => {
  const told = { from: [0, 1, 2, 3].map(sourceFile), arabic: !!A(), icons: S.icons !== 'none' }; // the window tells of the font that was made, also when a choice changes meanwhile
  live.making = true; verdict(); const r = recipe(), a = await engine.make(r, live.mine); live.making = false;
  if (a.answer.error || a.answer.stopped) { blame(() => faultText(a.answer.error || { code: a.answer.stopped })); return verdict() } // the same check again, inside the engine: a pressed button alone is not enough
  try { for (let i = 1; i <= a.answer.made.length; i++) await new FontFace('Check', a.files[i]).load() } catch { blame(() => t('err.refused')); return verdict() } // the finished files, read by this browser before they are given away
  give(a.files[0], a.answer.zip, 'application/zip'); done = { ...told, name: r.name, made: a.answer.made, zip: a.answer.zip, own: a.answer.rights.answer === 'not_clear' ? own([...new Set(a.answer.rights.parts.filter(p => p.licence.answer === 'not_clear').map(p => p.family))]) : '' }; await verdict(); box(); $('#get').focus({ preventScroll: true }); $('#dlg').showModal(); // the button was closed while the font was built: it gets the focus back, so the window can return it
};
$('#shut').onclick = () => $('#dlg').close(); $('#dlg').onclick = e => { if (e.target.id === 'dlg') e.target.close() };
$('#dlg').addEventListener('change', e => { const g = e.target.name; if (g === 'os') os = e.target.value; if (g === 'ed') ed = e.target.value; box(); $(`#dlg [name=${g}]:checked`).focus() });
$('#copy').onclick = async () => { try { await navigator.clipboard.writeText($('#edset').textContent); $('#copy').textContent = t('get.copied') } catch { const r = document.createRange(); r.selectNodeContents($('#edset')); getSelection().removeAllRanges(); getSelection().addRange(r); $('#copy').textContent = t('top.nocopy') } setTimeout(() => $('#copy').textContent = t('get.copy'), 2500) };

/* ---- the picture that people share: one line, every sign in the colour of its source, set in the real font ---- */
function picture(c, o = {}) {
  const W = o.w || 1200, H = o.h || 630, k = o.scale || 2, x = c.getContext('2d'); c.width = W * k; c.height = H * k; x.scale(k, k);
  const col = { bg: '#071D32', l: '#EAF3F8', i: '#F6C35C', s: '#FF96B4', a: '#7BDDA5', rule: '#1D4261', dim: '#A9C0D0' }, fam = MIX.fam, s = I('e0a0') + ' if (a != b) => "مرحبا"', { out, n } = labels(s), pad = 60, size = (W - 2 * pad) / (n * CELL), cw = size * CELL, y0 = H * .325, hh = size * 1.75, base = y0 + size * 1.24;
  x.fillStyle = col.bg; x.fillRect(0, 0, W, H); x.fillStyle = col.rule; for (let i = 0; i <= n; i++) x.fillRect(pad + i * cw - .75, y0, 1.5, hh); x.globalAlpha = .55; x.fillRect(pad, base - .75, n * cw, 1.5); x.globalAlpha = 1;
  let p = 0; for (const r of runs(s)) { x.fillStyle = r.k === 'a' ? { 'g-a': col.a, 'g-l': col.l }[arabicFrom()] || col.dim : col[r.k]; x.font = `${size}px "${fam}"`; const w = r.k === 'i' ? 1 : cells(r.t); if (r.miss) { x.strokeStyle = col.dim; x.strokeRect(pad + p * cw + 4, base - size * .65, cw - 8, size * .65) } else { x.direction = r.k === 'a' ? 'rtl' : 'ltr'; x.textAlign = 'left'; x.fillText(r.t, pad + p * cw, base) } p += w }
  x.direction = 'ltr'; let far = 0, low = 0; for (const l of out) { const y = y0 + hh + 16; x.fillStyle = col[l.k]; x.fillRect(pad + l.at * cw + 2, y, l.n * cw - 4, 5); x.font = '600 26px Aly'; x.textAlign = 'left'; const at = pad + l.at * cw + 2; low = at < far + 14 && !low ? 36 : 0; far = Math.max(far, at + x.measureText(sourceName(l.k)).width); x.fillText(sourceName(l.k), at, y + 38 + low) }
  x.fillStyle = col.l; x.font = `52px "${fam}"`; x.fillText(S.name.trim() || 'Mono', pad, 108);
  const yb = H - 58; x.save(); x.translate(pad, yb - 37); x.scale(3, 3); x.fillStyle = col.l; x.fill(new Path2D('M4.5 14V9.6L8 7v7z')); x.fillStyle = col.a; x.fill(new Path2D('M4.5 8V6c0-2.8 1.6-4 4.3-4H12v2.8H9.4C8.5 4.8 8 5.1 8 5.4zM8.6 6.2h3v2.6h-3z')); x.restore();
  x.fillStyle = col.l; x.font = '750 34px Aly'; x.fillText(t('app.name'), pad + 50, yb); const nw = x.measureText(t('app.name')).width; x.fillStyle = col.dim; x.font = '450 27px Aly'; x.fillText(t('app.line'), pad + 50 + nw + 20, yb);
  return c;
}
$('#save2').onclick = $('#save').onclick = () => { const file = (S.name.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'my-font') + '.png'; picture(document.createElement('canvas')).toBlob(async b => { give(await b.arrayBuffer(), file, 'image/png'); toast(t('line.saved', { file })) }) };

/* ---- start ---- */
const swapped = files => { Object.keys(BOX).forEach(b => msg(b, '')); missed(files); for (const k in gone) if (OWN[PLACE[k]]) delete gone[k]; sayGone(); change() }; // another whole mix stands on the page
addEventListener('hashchange', () => { if (location.hash.includes('=')) { linked(); swapped({}) } }); // a link pasted into a page that is open already
$('#mineback').onclick = () => { const m = read(V.mine); V.mine = ''; S = { ...DEF }; unpack(m.mix || ''); swapped(read(m.files)); $('#name').focus() }; $('#mineaway').onclick = () => { V.mine = ''; save(); parts(); $('#name').focus() };
function arrive() { // the one movement: the colours of the sources turn into the colours of the code
  if (matchMedia('(prefers-reduced-motion:reduce)').matches) return; const P = $$('.panes'); P.forEach(e => e.classList.add('src', 'settle')); setTimeout(() => P.forEach(e => e.classList.toggle('src', live.sources)), 1500); setTimeout(() => P.forEach(e => e.classList.remove('settle')), 2600);
}
place(); small.addEventListener('change', () => { place(); draw() }); legal(); words(); sayGone(); start(); if (PARTS) $('#offlinesize').textContent = t('part.size', { n: Math.round(PARTS.fontgraft[1] / 1e6) });
draw(); parts(); document.fonts.ready.then(() => MIX.wait && draw()); mix();
{ let w = innerWidth; addEventListener('resize', () => { if (innerWidth !== w) { w = innerWidth; draw() } }); matchMedia('(prefers-color-scheme:dark)').addEventListener('change', words) }
