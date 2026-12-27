// Is the module fit for the page?     node web/try.mjs [COUNT]        (after web/build.sh; run it again when the switch in build.sh was changed)
// Size, times, memory; COUNT damaged fonts, none may stop it; and what happens when the browser gives no more memory.
import { readFileSync, readdirSync } from 'node:fs'; import { gzipSync } from 'node:zlib';
const here = new URL('..', import.meta.url), read = (p) => new Uint8Array(readFileSync(new URL(p, here))), count = +(process.argv[2] ?? 3000);
const wasm = read('target/web/engine.wasm'), module = new WebAssembly.Module(wasm), P = '../page/fonts/'; let bad = 0;
const check = (ok, text) => { console.log(ok ? 'ok  ' : 'BAD ', text); if (!ok) bad++; };
const start = () => {
  const e = new WebAssembly.Instance(module, {}).exports, put = (b) => { const at = Number(e.room(b.length)); new Uint8Array(e.memory.buffer, at, b.length).set(b); };
  return { e, ask(q, font) { if (font) { put(font); e.font_is_in(); } put(new TextEncoder().encode(JSON.stringify(q))); const n = e.ask(); return [JSON.parse(new TextDecoder().decode(new Uint8Array(e.memory.buffer, Number(e.answer()), e.answer_bytes()))), n]; } };
};
check(WebAssembly.Module.imports(module).length === 0, 'the module asks for nothing from outside');
const wide = (() => { const e = start().e; return typeof e.room(1) === 'bigint'; })();
console.log('     ' + (wide ? '64-bit memory: NOT for the public' : '32-bit memory'), '|', wasm.length, 'bytes,', gzipSync(wasm, { level: 9 }).length, 'packed');
// The start mix, as the page asks for it.
const s = start(), texts = Object.fromEntries(['jetbrains-mono/OFL.txt', 'kawkab-mono/OFL.txt', 'nerd-fonts/icon-sets.txt'].map((f) => [f, new TextDecoder().decode(read(P + f))]));
for (const [f, l] of [['jetbrains-mono/JetBrainsMono-Regular', 'jetbrains-mono/OFL.txt'], ['jetbrains-mono/JetBrainsMono-Bold', 'jetbrains-mono/OFL.txt'], ['jetbrains-mono/JetBrainsMono-Italic', 'jetbrains-mono/OFL.txt'], ['jetbrains-mono/JetBrainsMono-BoldItalic', 'jetbrains-mono/OFL.txt'], ['kawkab-mono/KawkabMono-Regular', 'kawkab-mono/OFL.txt'], ['kawkab-mono/KawkabMono-Bold', 'kawkab-mono/OFL.txt'], ['nerd-fonts/SymbolsNerdFontMono-Regular', 'nerd-fonts/icon-sets.txt']]) s.ask({ do: 'open', file: f, licence: texts[l] }, read(P + f + '.ttf'));
const recipe = { name: 'Harbour', line: 1.6, letters: { font: [1, 2, 3, 4] }, arabic: { font: [5, 6] }, groups: [{ font: 7, icons: 'mono' }], draw: ['prompt', 'lines', 'blocks'] };
const time = (q) => { const t = []; for (let i = 0; i < 8; i++) { const a = performance.now(); s.ask(q); t.push(performance.now() - a); } return `first ${t[0].toFixed(1)} ms, later ${t.slice(3).sort((a, b) => a - b)[2].toFixed(1)} ms`; };
console.log('     rights:', time({ do: 'rights', recipe })); console.log('     one style, only the signs of a text:', time({ do: 'mix', recipe, style: 'regular', only: 'let a = b => c; \uf115 \ue0b0' })); console.log('     one style with all icons:', time({ do: 'mix', recipe, style: 'regular' }));
{ const t = performance.now(), [a, n] = s.ask({ do: 'make', checked: false, recipe }); check(n > 5, `four styles and the .zip: ${(performance.now() - t).toFixed(0)} ms, memory ${(s.e.memory.buffer.byteLength / 1e6).toFixed(0)} MB ${a.stopped ?? ''}`); }
// Damaged fonts. A stop throws here; the page would have to start a new worker.
let x = 9; const next = (n) => { x ^= x << 13; x ^= x >>> 17; x ^= x << 5; return (x >>> 0) % n; };
const fonts = [...readdirSync(new URL('families/fonts/', here)).filter((f) => /\.(ttf|otf)$/.test(f) && f !== 'test-icons.ttf').map((f) => read('families/fonts/' + f)), read(P + 'kawkab-mono/KawkabMono-Regular.ttf')];
let d = start(), stops = 0, made = 0; const L = read('families/fonts/test-letters-regular.ttf');
for (let i = 0; i < count; i++) {
  const b = fonts[next(fonts.length)].slice(0); for (let k = next(6) + 1; k; k--) { const at = next(4) ? next(2000) : next(b.length); if (next(3)) b[at] = next(256); else b.fill([0, 255, 127, 128][next(4)], at, at + 4); }
  const cut = next(12) ? b : b.slice(0, next(b.length));
  try { const [o] = d.ask({ do: 'open' }, cut); if (o.error) continue; const [l] = d.ask({ do: 'open' }, L); for (const r of [{ name: 'Palm', letters: { font: o.font } }, { name: 'Palm', letters: { font: l.font }, joined: { from: o.font }, arabic: { font: o.font }, groups: [{ font: o.font, icons: 'mono', chars: '20-FFFF' }] }]) made += d.ask({ do: 'mix', test: true, recipe: r })[1]; d.ask({ do: 'close', font: o.font }); d.ask({ do: 'close', font: l.font }); }
  catch (e) { stops++; if (stops < 4) console.log('     stop', i, String(e).slice(0, 200)); d = start(); }
}
check(stops === 0, `${count} damaged fonts: ${made} mixes made, ${stops} stops, memory ${(d.e.memory.buffer.byteLength / 1e6).toFixed(0)} MB`);
// More than there is: it has to stop, and to say why.
if (!wide) { const e = start().e; let said = 'no stop'; try { for (let i = 0; i < 9; i++) { e.room(1e9); e.font_is_in(); } } catch { said = e.memory_is_full() ? 'memory is full' : 'stopped without a reason'; } check(said === 'memory is full', `too much memory asked for: ${said}`); }
else console.log('     memory full: only tried with 32-bit memory');
process.exit(bad ? 1 : 0);
