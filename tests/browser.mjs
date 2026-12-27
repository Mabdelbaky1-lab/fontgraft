// One browser without a window for one test, with the hands of a person: open, click, type, drop, download.
//   BROWSER=chrome     the Chrome of this computer, driven by tests/chrome.mjs without any package. This is what happens when nothing is said
//   BROWSER=chromium | firefox | webkit | msedge     through Playwright, which only GitHub loads (tests/github)
// SLOW=4: this machine is slower, so a limit of 100 ms becomes 400 ms.
import path from 'node:path'; import { base, disk, root, sleep } from './site.mjs';
export { base, disk, root, sleep }; export const kind = process.env.BROWSER || 'chrome', slow = +(process.env.SLOW || 1);
const { start } = await import(kind === 'chrome' ? './chrome.mjs' : './playwright.mjs');
export const browser = (run, { w = 1440, h = 900, scale = 1, mobile = false, dark = false, motion = false } = {}) => start(async b => {
  const js = b.js, until = async (e, ms = 8000 * slow) => { for (const t = Date.now(); Date.now() - t < ms;) { try { if (await js(e)) return true } catch (x) { if (!/context|navigat/i.test(x.message)) throw x } await sleep(40) } throw new Error('never true: ' + e) };
  const settle = async () => { await sleep(60); await until('!busy&&!again'); await sleep(60) };
  const at = async s => { const r = await js(`(()=>{const e=document.querySelector(${JSON.stringify(s)});if(!e)return null;e.scrollIntoView({block:'center'});const r=(e.type==='radio'||e.type==='checkbox'?e.parentElement:e).getBoundingClientRect();return[r.left+r.width/2,r.top+r.height/2]})()`); if (!r) throw new Error('not there: ' + s); return r };
  const click = async s => { await b.mouse(...(Array.isArray(s) ? s : await at(s))); await settle() }, type = async s => { await b.insert(s); await settle() };
  const open = async (q = '?fresh', address = base) => { await b.goto(address + q); await until('document.documentElement?.dataset.ready==="1"||(typeof live!=="undefined"&&live.old)', 20000 * slow); await settle(); await sleep(150) };
  const drop = async (files, s = '.top h1') => { await b.drop(files, s, at, w, h); await sleep(250); await until('!busy&&!again&&!document.querySelector("#toast").textContent.includes("…")'); await sleep(150) };
  const shot = (n, full) => b.shot(path.resolve(root, n), full);
  return run({ ...b, until, settle, at, click, type, open, drop, shot, sleep });
}, { w, h, scale, mobile, dark, motion });
