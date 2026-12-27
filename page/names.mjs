// The names of the fonts, each drawn in its own letters, and one Arabic word as it stands in the cells of a mix.
// So a choice shows how a font looks before that font is loaded. Made by the engine itself while the page is built.
const WORD = [0xFEE3, 0xFEAE, 0xFEA3, 0xFE92, 0xFE8E]; // مرحبا, each letter in its form for this place
export async function names(module, fonts) { // fonts: [{ id, family, bytes }] -> { id: [width, path] }
  const e = (await WebAssembly.instantiate(module, {})).instance.exports, say = new TextEncoder(), read = new TextDecoder(), out = {};
  const put = b => { const at = Number(e.room(b.length)); new Uint8Array(e.memory.buffer, at, b.length).set(b) };
  const ask = (question, font) => {
    if (font) { put(font); e.font_is_in() } put(say.encode(JSON.stringify(question)));
    const n = e.ask(), a = JSON.parse(read.decode(new Uint8Array(e.memory.buffer, Number(e.answer()), e.answer_bytes()))); if (a.error || a.stopped) throw new Error(JSON.stringify(a));
    return { ...a, first: n ? new Uint8Array(e.memory.buffer, Number(e.file(0)), e.file_bytes(0)).slice() : null };
  };
  // Letters side by side, y downwards, 200 units for the size: enough for a name of 15 pixels. Every point stands as the way from the one before, which packs well.
  const row = (font, codes) => {
    const have = new Map(ask({ do: 'shapes', font, chars: [...new Set(codes)].map(c => c.toString(16)).join() }).shapes.map(s => [s.c, s])); let left = 0, d = '', at = [0, 0], begin = at;
    for (const c of codes) {
      const s = have.get(c); if (!s) throw new Error('no letter ' + c.toString(16));
      for (const [, k, v] of s.path.matchAll(/([A-Z])([^A-Z]*)/g)) {
        if (k === 'Z') { d += 'z'; at = begin; continue } if (!'MLQC'.includes(k)) throw new Error('unknown step ' + k);
        const n = v.trim().split(/[\s,]+/).map((x, i) => Math.round((+x + (i % 2 ? 0 : left)) / 5)); d += k.toLowerCase() + n.map((x, i) => x - at[i % 2]).join(' ').replace(/ -/g, '-'); at = n.slice(-2); if (k === 'M') begin = at;
      } left += s.w;
    } return [Math.round(left / 5), d];
  };
  const open = f => ask({ do: 'open', file: f.id, licence: '' }, f.bytes), all = fonts.map(f => ({ ...f, is: open(f) })), latin = all.find(f => f.is.cell && f.is.arabic !== 'yes');
  for (const f of all) {
    if (f.is.arabic === 'yes') { const m = ask({ do: 'mix', style: 'regular', recipe: { name: 'X', letters: { font: latin.is.font }, joined: { from: 'none' }, arabic: { font: f.is.font, cells: 'one' } } }); out[f.id] = row(open({ id: 'mix', bytes: m.first }).font, [...WORD].reverse()) }
    else if (f.is.cell) out[f.id] = row(f.is.font, [...f.family].map(c => c.codePointAt(0)));
  }
  return out;
}
