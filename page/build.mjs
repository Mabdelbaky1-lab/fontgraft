// Makes the page out of its sources.   node page/build.mjs      (./build.sh does everything before it too)
//   dist/index.html      the public page. Its parts lie beside it: parts/page.js, parts/engine.js, one script for each font (f-...) and each licence (l-...).
//                        A part is loaded when it is needed. It runs at the address below and nowhere else.
//   dist/fontgraft.html  the same page as ONE file with everything inside: opens from the disk, without the internet.
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'; import { createHash } from 'node:crypto'; import { deflateSync, gzipSync } from 'node:zlib'; import { Script } from 'node:vm'; import { names } from './names.mjs';
const ADDRESS = 'https://mabdelbaky1-lab.github.io/fontgraft/'; // the full path: other pages of the same owner share the host, and their scripts must not run here
const here = new URL('.', import.meta.url), top = new URL('../', here), dist = new URL('dist/', top), read = (p, b = here) => readFileSync(new URL(p, b)), text = (p, b) => read(p, b).toString('utf8');
const sum = (s, how = 'base64') => createHash('sha256').update(s).digest(how), this_one = s => `'sha256-${sum(s)}'`;

// The fonts and their licences: page/fonts/fonts.json is the only list.
const list = JSON.parse(text('fonts/fonts.json')), at = f => f.file ? new URL('fonts/' + f.file, here) : new URL('stand-in/' + f.stand_in, top);
for (const f of list.files) if (!existsSync(at(f))) { console.error(`The font ${f.id} is not here. ${f.stand_in ? 'It is a stand-in that is not part of the project: put the original file into page/fonts and change fonts.json.' : ''}`); process.exit(1) }
const fonts = [...list.files.map(f => ({ id: f.id, family: f.family, bytes: readFileSync(at(f)) })), { id: 'fontgraft-icons', family: '', bytes: read('icons/fontgraft-icons.ttf', top) }];
// Fonts and the module are packed first and turned into text then: a quarter less to load than text that the server packs. The page unpacks them (unzipped in app.js).
const packed = b => deflateSync(b, { level: 9 }).toString('base64');
const parts = [...fonts.map(f => ['f-' + f.id, packed(f.bytes)]), ...list.licences.map(l => ['l-' + l.id, text('fonts/' + l.file)])];

const engine = `const FONTGRAFT_PACKED = "${packed(read('engine/target/web/engine.wasm', top))}", FONTGRAFT_WORKER = ${JSON.stringify(text('engine/web/worker.js', top)).replaceAll('</', '<\\/')};\n${text('engine/web/engine.js', top)}`, css = text('app.css').replace(/@F:([\w./-]+)@/g, (_, n) => 'data:font/woff2;base64,' + read('fonts/alyamama/' + n).toString('base64'));
const drawn = await names(read('engine/target/web/engine.wasm', top), fonts.filter(f => f.family && !/Icon|Symbols/.test(f.family + f.id)));
const first = text('first.js'), words = new Function(text('texts.js') + ';return TEXTS.en')(), esc = s => s.replace(/[&<>"]/g, c => `&#${c.charCodeAt(0)};`);
// What the scripts of the page get from here. PARTS: name -> [checksum, bytes, bytes when packed], or null when everything is inside.
const page = known => ['const PARTS = ' + JSON.stringify(known) + ';', 'const KEPT = ' + JSON.stringify(list.reserved) + ', RESERVED = KEPT.map(r => [new RegExp(r.family, "i"), r.words]);', 'const NAMES = ' + JSON.stringify(drawn) + ';', text('texts.js'), text('files.js'), text('app.js')].join('\n');
function html(to, scripts, rule) { // to: which of the two; what stands between <!--other--> and <!--/other--> goes out
  const csp = `default-src 'none'; script-src ${rule.join(' ')} 'wasm-unsafe-eval'; worker-src blob:; style-src 'unsafe-inline'; font-src data: blob:; img-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'`;
  const fill = { CSP: csp, SIGN: 'data:image/svg+xml;base64,' + read('sign.svg').toString('base64'), CSS: css, FIRST: first, ADDRESS, SCRIPTS: scripts };
  return text('index.html').replace(new RegExp(`<!--${to === 'web' ? 'one' : 'web'}-->[\\s\\S]*?<!--/\\w+-->\\n?|<!--/?${to}-->\\n?`, 'g'), '').replace(/( data-t="([\w.]+)"[^>]*>)(?=<\/)/g, (_, tag, k) => tag + esc(words[k])) // the English words stand in the file: for the first moment, and for programs that only read
    .replace(/@(CSP|SIGN|CSS|FIRST|ADDRESS|SCRIPTS)@/g, (_, k) => fill[k]);
}
rmSync(dist, { recursive: true, force: true }); mkdirSync(new URL('parts/', dist), { recursive: true });
new Script(engine + '\n' + page(null)); // a slip of the pen stops the build here
const inline = s => { if (/<\/script/i.test(s)) throw new Error('a script ends too early'); return `<script>${s}</script>` };

{ // the one file
  const js = [engine, page(null)], data = parts.map(([id, s]) => { if (/<\/script/i.test(s)) throw new Error(id); return `<script type="text/plain" id="${id}">${s}</script>` });
  writeFileSync(new URL('fontgraft.html', dist), html('one', [...data, ...js.map(inline)].join('\n'), [first, ...js].map(this_one)));
}
{ // the page with its parts beside it
  const known = {}, write = (id, s) => { writeFileSync(new URL(`parts/${id}.js`, dist), s); known[id] = [sum(s, 'hex').slice(0, 10), s.length, gzipSync(s, { level: 9 }).length] };
  write('engine', engine); for (const [id, s] of parts) write(id, `given(${JSON.stringify(id)},${JSON.stringify(s)})`);
  known.fontgraft = ['', read('fontgraft.html', dist).length, 0]; const all = page({ ...known }); write('page', all);
  const out = html('web', `<script defer src="parts/page.js?v=${known.page[0]}"></script>`, [this_one(first), ADDRESS]); writeFileSync(new URL('index.html', dist), out);
  if (existsSync(new URL('share.png', here))) copyFileSync(new URL('share.png', here), new URL('share.png', dist));
  const kb = (...ids) => Math.round(ids.reduce((a, id) => a + known[id][2], 0) / 1000), jb = s => 'f-JetBrainsMono-' + s, own = Math.round(gzipSync(out, { level: 9 }).length / 1000);
  const one = own + kb('page', 'engine', jb('Regular'), 'l-JetBrains', 'f-' + list.files.find(f => /Plex/.test(f.family)).id, 'l-IBM-Plex', 'f-fontgraft-icons', 'l-Fontgraft-Icons'), two = kb(jb('Bold'), jb('Italic'), jb('BoldItalic'), 'f-' + list.files.filter(f => /Plex/.test(f.family))[1].id), three = kb('f-SymbolsNerdFontMono-Regular', 'l-Nerd');
  console.log(`dist/index.html: first picture ${one} KB (page ${own} + ${kb('page')}, engine ${kb('engine')}), then ${two} KB, then the large icon set ${three} KB. Together ${((one + two + three) / 1000).toFixed(2)} MB, packed`);
  if (one > 1000 || one + two + three > 3600) { console.error('More than the aim: 1000 KB for the first picture, 3600 KB for everything.'); process.exit(1) }
}
console.log('dist/fontgraft.html:', (read('fontgraft.html', dist).length / 1e6).toFixed(2), 'MB, everything inside');
