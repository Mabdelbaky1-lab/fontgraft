// After publishing: does the public address hold exactly the files that were tested?     node tests/public.mjs       (the only check that uses the network)
import fs from 'node:fs'; import { base, dist, sleep } from './site.mjs';
const files = fs.readdirSync(dist, { recursive: true, withFileTypes: true }).filter(e => e.isFile()).map(e => (e.parentPath + '/' + e.name).slice(dist.length + 1).replaceAll('\\', '/')), stamp = fs.readFileSync(dist + '/version.txt', 'utf8');
const get = async f => { try { const r = await fetch(base + f + '?' + Date.now(), { cache: 'no-store' }); return r.ok ? Buffer.from(await r.arrayBuffer()) : null } catch { return null } };
let there = false; for (let i = 0; i < 40 && !there; i++) { there = String(await get('version.txt')) === stamp; if (!there) await sleep(10000) } // GitHub needs a moment to spread a new version
if (!there) { console.log('BAD  the new version is not at', base); process.exit(1) }
let bad = 0; for (const f of ['', ...files]) { const b = await get(f); if (!b?.equals(fs.readFileSync(dist + '/' + (f || 'index.html')))) { bad++; console.log('BAD ', f || 'the address itself', b ? 'is not the file that was tested' : 'does not answer') } }
console.log(`${files.length} files at ${base}: ${bad ? bad + ' are wrong' : 'the same as the tested ones'} (${stamp.trim()})`); process.exit(bad ? 1 : 0);
