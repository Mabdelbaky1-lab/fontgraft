// The same hands as tests/chrome.mjs, through Playwright: for Firefox, WebKit, Chromium and Edge. LIVE=1: the real address in the real network. PLAYWRIGHT and CHANNEL are only for trying it on one computer.
import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { answer, base, fileOf, root, sleep } from './site.mjs';
const pw = createRequire(process.env.PLAYWRIGHT || root + '/tests/github/package.json')('playwright'), kind = process.env.BROWSER;
export async function start(run, { w, h, scale, dark, motion }) {
  const tmp = root + '/.tmp'; fs.mkdirSync(tmp, { recursive: true }); const down = fs.mkdtempSync(tmp + '/down-'), log = [], net = [], ours = [], got = [];
  const b = await (kind === 'msedge' ? pw.chromium : pw[kind]).launch({ channel: kind === 'msedge' ? 'msedge' : process.env.CHANNEL });
  try {
    const c = await b.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: scale, colorScheme: dark ? 'dark' : 'light', reducedMotion: motion ? 'no-preference' : 'reduce', acceptDownloads: true, locale: 'en-US' }), page = await c.newPage();
    await c.route(/^https?:/, r => { const u = r.request().url(), a = answer(u); if (!u.startsWith(base)) { net.push(u); return r.abort() } ours.push(u); if (process.env.LIVE) return r.continue(); return r.fulfill({ status: a.status, contentType: a.type, body: a.body }) });
    // Firefox speaks about its own work, and about what is wrong inside of the invented fonts that somebody "drops". Neither is said about our page.
    const own = t => kind === 'firefox' && (/microtasks on this page was reordered/.test(t) || /downloadable font: .*font-family: "Own\d+"/.test(t));
    page.on('console', m => own(m.text()) || log.push('LOG ' + m.text())); page.on('pageerror', e => log.push('EXC ' + e.stack)); page.on('download', d => got.push(d));
    const js = e => page.evaluate(e), key = (k, shift) => page.keyboard.press((shift ? 'Shift+' : '') + (k === ' ' ? 'Space' : k));
    const drop = async (files, s, at) => { // a browser takes no files from a test by itself, so the page gets the same three events that a hand makes
      const F = files.map(f => [path.basename(f), fs.readFileSync(f).toString('base64')]);
      await page.evaluate(F => { const d = window.testDrop = new DataTransfer(); for (const [n, b] of F) d.items.add(new File([Uint8Array.from(atob(b), c => c.charCodeAt(0))], n)); document.body.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: d })) }, F); await sleep(60);
      await page.evaluate(([x, y]) => { for (const k of ['dragover', 'drop']) document.elementFromPoint(x, y).dispatchEvent(new DragEvent(k, { bubbles: true, cancelable: true, dataTransfer: window.testDrop })); delete window.testDrop }, await at(s)) };
    const downloaded = async ext => { for (let i = 0; i < 400; i++) { const d = got.findLast(d => d.suggestedFilename().endsWith(ext)); if (d) { const f = path.join(down, d.suggestedFilename()); await d.saveAs(f); return f } await sleep(50) } throw new Error('no download ' + ext) };
    return await run({ js, mouse: (x, y) => page.mouse.click(x, y), key, insert: s => page.keyboard.insertText(s), goto: u => page.goto(u, { waitUntil: 'commit' }), drop, choose: (s, files) => page.setInputFiles(s, files), shot: (file, full) => page.screenshot({ path: file, fullPage: !!full }), size: (width, height) => page.setViewportSize({ width, height }), media: (dark, motion) => page.emulateMedia({ colorScheme: dark ? 'dark' : 'light', reducedMotion: motion ? 'no-preference' : 'reduce' }), downloaded, log, net, ours });
  } finally { await b.close(); fs.rmSync(down, { recursive: true, force: true, maxRetries: 5 }) }
}
