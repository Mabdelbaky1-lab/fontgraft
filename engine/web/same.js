// Does the module of the page make exactly the same files as the command line program? Runs in Node and in Safari's engine (jsc).
//   node same.js engine.wasm FOLDER RECIPE.json...     FOLDER/NAME: what the command line made of the recipe NAME.json
const node = typeof process === 'object', [wasm, made, ...recipes] = node ? process.argv.slice(2) : arguments;
const say = node ? console.log : print, bytes = node ? (f) => new Uint8Array(process.getBuiltinModule('fs').readFileSync(f)) : (f) => new Uint8Array(readFile(f, 'binary'));
const enc = (s) => { const u = unescape(encodeURIComponent(s)); return Uint8Array.from(u, (c) => c.charCodeAt(0)); };
const dec = (b) => { let s = ''; for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192)); return decodeURIComponent(escape(s)); };
const module = new WebAssembly.Module(bytes(wasm)); let bad = 0;
for (const recipe of recipes) {
  const [, here, name] = recipe.match(/^(.*?)([^/]*)\.json$/), e = new WebAssembly.Instance(module, {}).exports;
  const put = (b) => { const at = Number(e.room(b.length)); new Uint8Array(e.memory.buffer, at, b.length).set(b); };
  const ask = (q) => { put(enc(q)); e.ask(); return JSON.parse(dec(new Uint8Array(e.memory.buffer, Number(e.answer()), e.answer_bytes()))); };
  const text = dec(bytes(recipe)), r = JSON.parse(text);
  for (const f of r.fonts) { const file = f.file ?? f; put(bytes(here + file)); e.font_is_in(); ask(JSON.stringify({ do: 'open', file: file.split('/').pop(), index: f.index ?? 0, licence: f.licence ? dec(bytes(here + f.licence)) : '' })); }
  const a = ask(`{"do":"make","checked":true,"recipe":${text}}`); let same = 0;
  if (!a.files) { bad++; say('BAD ', name, JSON.stringify(a).slice(0, 300)); continue; }
  a.files.forEach((f, i) => { const x = new Uint8Array(e.memory.buffer, Number(e.file(i + 1)), e.file_bytes(i + 1)), y = bytes(`${made}/${name}/${f}`); if (x.length === y.length && x.every((v, k) => v === y[k])) same++; else { bad++; say('BAD ', name, f, x.length, y.length); } });
  say(`${same} of ${a.files.length} files of ${name}: page and command line give the same bytes`);
}
if (bad) throw new Error('not the same');
