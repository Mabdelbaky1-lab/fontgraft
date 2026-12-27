// The public address, answered from the folder dist/: the tests open the page where people will open it, with its real rule, and nothing goes to the network.
import fs from 'node:fs'; import path from 'node:path'; import zlib from 'node:zlib'; import { fileURLToPath, pathToFileURL } from 'node:url';
export const root = path.dirname(path.dirname(fileURLToPath(import.meta.url))), dist = path.resolve(process.env.DIST || root + '/dist'), base = 'https://mabdelbaky1-lab.github.io/fontgraft/';
const one = dist + '/fontgraft.html'; // the page as ONE file, for use without the internet
export const steps = fs.existsSync(one), disk = pathToFileURL(steps ? one : dist + '/index.html').href;
const TYPE = { html: 'text/html; charset=utf-8', js: 'text/javascript; charset=utf-8', css: 'text/css; charset=utf-8', svg: 'image/svg+xml', png: 'image/png', txt: 'text/plain; charset=utf-8', json: 'application/json', ttf: 'font/ttf', woff2: 'font/woff2' };
export const sleep = ms => new Promise(r => setTimeout(r, ms));
// The file behind an address, or null when the address is not ours or there is no such file
export function fileOf(url) {
  const u = new URL(url); if (u.origin + u.pathname.slice(0, 11) !== base) return null; const p = path.resolve(dist, decodeURIComponent(u.pathname.slice(11)) || 'index.html');
  return p.startsWith(dist + path.sep) && fs.existsSync(p) && fs.statSync(p).isFile() ? p : null;
}
export const answer = url => { const p = fileOf(url); return p ? { status: 200, type: TYPE[p.split('.').pop()] || 'application/octet-stream', body: fs.readFileSync(p) } : { status: 404, type: TYPE.txt, body: Buffer.from('not here') } };
export const packed = url => { const p = fileOf(url); return p ? zlib.gzipSync(fs.readFileSync(p), { level: 9 }).length : 0 };
// What is inside a .zip: { name: bytes }. Written here so that the checks need no other program, also on Windows
export function unzip(file) {
  const b = fs.readFileSync(file), out = {}; let e = b.length - 22; while (b.readUInt32LE(e) !== 0x06054b50) e--;
  for (let i = 0, o = b.readUInt32LE(e + 16); i < b.readUInt16LE(e + 10); i++) {
    const how = b.readUInt16LE(o + 10), size = b.readUInt32LE(o + 20), l = b.readUInt16LE(o + 28), at = b.readUInt32LE(o + 42), name = b.toString('utf8', o + 46, o + 46 + l), from = at + 30 + b.readUInt16LE(at + 26) + b.readUInt16LE(at + 28), d = b.subarray(from, from + size);
    if (!name.endsWith('/')) out[name] = how ? zlib.inflateRawSync(d) : d; o += 46 + l + b.readUInt16LE(o + 30) + b.readUInt16LE(o + 32);
  } return out;
}
