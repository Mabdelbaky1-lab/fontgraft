// The icon drawings (24 x 24, strokes and fills) as lists of plain commands: M, L, C, Z with absolute numbers.
import { readFileSync } from 'node:fs';
const ICONS = new Function(readFileSync(new URL('drawings.js', import.meta.url), 'utf8') + ';return ICONS')();
function arc(x1, y1, rx, ry, phi, fa, fs, x2, y2) {
  const c = Math.cos(phi), s = Math.sin(phi), dx = (x1 - x2) / 2, dy = (y1 - y2) / 2, xp = c * dx + s * dy, yp = -s * dx + c * dy;
  const l = xp * xp / (rx * rx) + yp * yp / (ry * ry); if (l > 1) { rx *= Math.sqrt(l); ry *= Math.sqrt(l) }
  const q = Math.max(0, (rx * rx * ry * ry - rx * rx * yp * yp - ry * ry * xp * xp) / (rx * rx * yp * yp + ry * ry * xp * xp)), k = (fa === fs ? -1 : 1) * Math.sqrt(q), cxp = k * rx * yp / ry, cyp = -k * ry * xp / rx;
  const cx = c * cxp - s * cyp + (x1 + x2) / 2, cy = s * cxp + c * cyp + (y1 + y2) / 2, a = Math.atan2((yp - cyp) / ry, (xp - cxp) / rx); let d = Math.atan2((-yp - cyp) / ry, (-xp - cxp) / rx) - a;
  if (fs && d < 0) d += 2 * Math.PI; if (!fs && d > 0) d -= 2 * Math.PI;
  const n = Math.ceil(Math.abs(d) / (Math.PI / 2) - 1e-6), out = [], st = d / n, t = 4 / 3 * Math.tan(st / 4), P = (u, v) => [cx + rx * u * c - ry * v * s, cy + rx * u * s + ry * v * c];
  for (let i = 0; i < n; i++) { const u = a + i * st, w = u + st, [cu, su, cw, sw] = [Math.cos(u), Math.sin(u), Math.cos(w), Math.sin(w)]; out.push(['C', ...P(cu - t * su, su + t * cu), ...P(cw + t * sw, sw - t * cw), ...P(cw, sw)]) }
  return out;
}
function plain(d) {
  const tok = d.match(/[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)/g) || [], out = []; let i = 0, c = '', x = 0, y = 0, sx = 0, sy = 0; const n = () => +tok[i++];
  while (i < tok.length) {
    if (/[a-zA-Z]/.test(tok[i])) c = tok[i++]; const r = c === c.toLowerCase(), ax = r ? x : 0, ay = r ? y : 0;
    switch (c.toUpperCase()) {
      case 'M': x = ax + n(); y = ay + n(); sx = x; sy = y; out.push(['M', x, y]); c = r ? 'l' : 'L'; break;
      case 'L': x = ax + n(); y = ay + n(); out.push(['L', x, y]); break;
      case 'H': x = ax + n(); out.push(['L', x, y]); break;
      case 'V': y = ay + n(); out.push(['L', x, y]); break;
      case 'C': { const p = [ax + n(), ay + n(), ax + n(), ay + n(), ax + n(), ay + n()]; out.push(['C', ...p]);[x, y] = p.slice(4); break }
      case 'S': { const l = out.at(-1), c1 = l?.[0] === 'C' ? [2 * x - l[3], 2 * y - l[4]] : [x, y], p = [...c1, ax + n(), ay + n(), ax + n(), ay + n()]; out.push(['C', ...p]);[x, y] = p.slice(4); break }
      case 'A': { const rx = n(), ry = n(), ph = n() * Math.PI / 180, fl = tok[i++], fs = tok[i++], x2 = ax + n(), y2 = ay + n(); out.push(...arc(x, y, rx, ry, ph, +fl, +fs, x2, y2)); x = x2; y = y2; break }
      case 'Z': out.push(['Z']); x = sx; y = sy; break;
      default: throw new Error('command ' + c + ' in ' + d);
    }
  } return out;
}
console.log(JSON.stringify(Object.entries(ICONS).filter(([k]) => k !== 'e0a0').map(([k, [s, f]]) => ({ code: k, stroke: plain(s), fill: plain(f) }))));
