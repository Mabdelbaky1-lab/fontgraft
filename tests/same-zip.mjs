// Chrome gives the same downloads as Safari's engine, byte for byte.   node tests/same-zip.mjs FOLDER     after tests/webkit.swift, which wrote mix.zip and dropped.zip there
import { browser, root } from './browser.mjs'; import { createHash } from 'node:crypto'; import { readFileSync } from 'node:fs';
const sum = f => createHash('sha256').update(readFileSync(f)).digest('hex'); let bad = 0;
await browser(async p => {
  for (const n of ['mix.zip', 'dropped.zip']) {
    await p.open('?fresh&lang=en'); await p.click('input[name=letters][value=fira]'); if (n === 'dropped.zip') await p.drop([root + '/.tmp/files/Halberd-1.0.zip']);
    await p.click('#get'); const f = await p.downloaded('.zip'); await p.sleep(300); const chrome = sum(f), safari = sum(process.argv[2] + '/' + n); (await import('node:fs')).rmSync(f);
    if (chrome === safari) console.log(`ok   ${n}: Safari's engine and Chrome give the same bytes  ${chrome.slice(0, 16)}`); else { bad++; console.log(`BAD  ${n}: Safari's engine ${safari.slice(0, 16)}, Chrome ${chrome.slice(0, 16)}`) }
  }
});
process.exit(bad ? 1 : 0);
