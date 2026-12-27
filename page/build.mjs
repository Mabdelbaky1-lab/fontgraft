// Makes dist/index.html: one file with the page, the engine, the fonts and the licences.   node page/build.mjs      (./build.sh does everything before it too)
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'; import { createHash } from 'node:crypto';
const here = new URL('.', import.meta.url), top = new URL('../', here), read = (p, b = here) => readFileSync(new URL(p, b)), text = (p, b) => read(p, b).toString('utf8'), b64 = (p, b) => read(p, b).toString('base64');
const data = (id, s) => `<script type="text/plain" id="${id}">${s}</script>`;
const scripts = [], js = s => { if (/<\/script/i.test(s)) throw new Error('a script ends too early'); scripts.push("'sha256-" + createHash('sha256').update(s).digest('base64') + "'"); return `<script>${s}</script>` };

// The fonts and their licences: page/fonts/fonts.json is the only list.
const list = JSON.parse(text('fonts/fonts.json')), at = f => f.file ? new URL('fonts/' + f.file, here) : new URL('stand-in/' + f.stand_in, top);
for (const f of list.files) if (!existsSync(at(f))) { console.error(`The font ${f.id} is not here. ${f.stand_in ? 'It is a stand-in that is not part of the project: put the original file into page/fonts and change fonts.json.' : ''}`); process.exit(1) }
const fonts = [...list.files.map(f => data('f-' + f.id, readFileSync(at(f)).toString('base64'))), data('f-fontgraft-icons', b64('icons/fontgraft-icons.ttf', top))];
const licences = list.licences.map(l => data('l-' + l.id, text('fonts/' + l.file).replace(/^\/\/ REUSE.*\n+/gm, '')));

const body = [...fonts, ...licences, js(text('engine/target/web/engine.js', top)), js('const RESERVED = ' + JSON.stringify(list.reserved) + '.map(r => [new RegExp(r.family, "i"), r.words]);'), js(text('texts.js')), js(text('files.js')), js(text('app.js'))].join('\n');
const css = text('app.css').replace(/@F:([\w./-]+)@/g, (_, n) => 'data:font/woff2;base64,' + b64('fonts/alyamama/' + n));
const first = 'for(const k of ["RTCPeerConnection","webkitRTCPeerConnection","RTCDataChannel","WebTransport"])if(k in window)Object.defineProperty(window,k,{value:undefined,writable:false,configurable:false});'; js(first);
const csp = `default-src 'none'; script-src ${scripts.join(' ')} 'wasm-unsafe-eval'; worker-src blob:; style-src 'unsafe-inline'; font-src data: blob:; img-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'`;
const fill = { '@CSP@': csp, '@SIGN@': 'data:image/svg+xml;base64,' + b64('sign.svg'), '@CSS@': css, '@SCRIPTS@': body, '@FIRST@': first };
const out = text('index.html').replace(/@(CSP|SIGN|CSS|SCRIPTS|FIRST)@/g, m => fill[m]); mkdirSync(new URL('dist', top), { recursive: true }); writeFileSync(new URL('dist/index.html', top), out); console.log('dist/index.html', (out.length / 1e6).toFixed(2), 'MB');
