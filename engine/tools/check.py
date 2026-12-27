# Independent checker: reads finished fonts table by table and compares the styles of one family.   check.py FONT... [--from SOURCE...]
import sys, os, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sfnt import *
def names(T):
    r = R(T['name']); st = r.u16(4); out = {}
    last = None
    for i in range(r.u16(2)):
        p, e, l, n, ln, o = struct.unpack_from('>6H', r.d, 6+12*i); key = (p, e, l, n)
        need(last is None or key > last, 'name order'); last = key; need(st+o+ln <= len(r.d), 'name length'); out[l, n] = r.d[st+o:st+o+ln].decode('utf-16-be')
    return out
class Layout:
    def __init__(s, T, k, n):
        s.r, s.n, s.k = R(T[k]), n, k; r = s.r; need(r.u32(0) in (0x10000,), k+' version'); s.look = []; s.sizes = []
        S, F, L = r.u16(4), r.u16(6), r.u16(8); s.nl = r.u16(L); s.nf = r.u16(F); last = ''
        for i in range(s.nf):
            t = r.tag(F+2+6*i); need(t >= last, k+' feature order'); last = t; o = F+r.u16(F+6+6*i); need(r.u16(o) == 0, 'params')
            for j in range(r.u16(o+2)): need(r.u16(o+4+2*j) < s.nl, k+' feature lookup')
        last = ''; s.scripts = {}
        for i in range(r.u16(S)):
            t = r.tag(S+2+6*i); need(t > last, k+' script order'); last = t; o = S+r.u16(S+6+6*i)
            ls = ([o+r.u16(o)] if r.u16(o) else [])+[o+r.u16(o+8+6*j) for j in range(r.u16(o+2))]
            for l in ls:
                need(r.u16(l+2) == 0xFFFF or r.u16(l+2) < s.nf, 'required'); fs = [r.u16(l+6+2*j) for j in range(r.u16(l+4))]; need(all(f < s.nf for f in fs), k+' lang feature')
                s.scripts.setdefault(t, [r.tag(F+2+6*f) for f in fs])
        ext = 7 if k == 'GSUB' else 9
        for i in range(s.nl):
            o = L+r.u16(L+2+2*i); kind, flag, m = r.u16(o), r.u16(o+2), r.u16(o+4); kinds = set()
            for j in range(m):
                p = o+r.u16(o+6+2*j); kk = kind
                if kind == ext: need(r.u16(p) == 1, 'ext'); kk = r.u16(p+2); p += r.u32(p+4)
                kinds.add(kk); s.sub(kk, p)
            need(len(kinds) < 2, 'mixed kinds')
    def cov(s, o):
        r = s.r; f, n = r.u16(o), r.u16(o+2); v = []
        if f == 1: v = [r.u16(o+4+2*i) for i in range(n)]
        else:
            need(f == 2, 'coverage format')
            for i in range(n): a, b, c = r.u16(o+4+6*i), r.u16(o+6+6*i), r.u16(o+8+6*i); need(a <= b and c == len(v), 'coverage range'); v += range(a, b+1)
        need(all(x < y for x, y in zip(v, v[1:])), 'coverage order'); need(not v or v[-1] < s.n, 'coverage glyph'); return v
    def cls(s, o):
        r = s.r; f = r.u16(o); last = -1
        if f == 1: need(r.u16(o+2)+r.u16(o+4) <= s.n, 'class glyph'); return
        need(f == 2, 'class format')
        for i in range(r.u16(o+2)): a, b = r.u16(o+4+6*i), r.u16(o+6+6*i); need(last < a <= b < s.n, 'class range'); last = b
    def gl(s, o, n):
        v = [s.r.u16(o+2*i) for i in range(n)]; need(all(g < s.n for g in v), 'glyph number'); return v
    def acts(s, o, n, k):
        for i in range(n): need(s.r.u16(o+4*i) < k and s.r.u16(o+4*i+2) < s.nl, 'act')
    def rules(s, o, chain, glyphs):
        r = s.r
        for i in range(r.u16(o)):
            p = o+r.u16(o+2+2*i)
            if chain:
                for less in (0, 1, 0):
                    n = r.u16(p)-less; need(n >= 0, 'rule'); glyphs and s.gl(p+2, n); p += 2+2*n
                    if less: k = n+1
                s.acts(p+2, r.u16(p), k)
            else: k, m = r.u16(p), r.u16(p+2); glyphs and s.gl(p+4, k-1); s.acts(p+4+2*(k-1), m, k)
    def ctx(s, o, chain):
        r = s.r; f = r.u16(o)
        if f == 3:
            p = o+2; ns = []
            if chain:
                for _ in range(3):
                    n = r.u16(p); ns.append(n); [need(s.cov(o+r.u16(p+2+2*i)), 'empty coverage') for i in range(n)]; p += 2+2*n
                need(ns[1] > 0, 'no input'); s.acts(p+2, r.u16(p), ns[1])
            else: n, m = r.u16(p), r.u16(p+2); [s.cov(o+r.u16(p+4+2*i)) for i in range(n)]; s.acts(p+4+2*n, m, n)
            return
        c = s.cov(o+r.u16(o+2)); p = o+4
        if f == 2:
            for _ in range(3 if chain else 1): r.u16(p) and s.cls(o+r.u16(p)); p += 2
        else: need(f == 1 and r.u16(p) == len(c), 'context count')
        for i in range(r.u16(p)): q = r.u16(p+2+2*i); q and s.rules(o+q, chain, f == 1)
    def anchor(s, o): need(s.r.u16(o) in (1, 2, 3), 'anchor'); s.r.i16(o+4)
    def sub(s, k, o):
        r = s.r; at = lambda q: o+r.u16(q); f = r.u16(o); gs = s.k == 'GSUB'
        if (gs and k in (5, 6)) or (not gs and k in (7, 8)): return s.ctx(o, k in (6, 8))
        c = s.cov(at(o+2)); need(c or k in (1,), 'empty lookup')
        if gs:
            if k == 1:
                if f == 1: need(all(((g+r.u16(o+4)) & 65535) < s.n for g in c), 'delta')
                else: need(r.u16(o+4) == len(c), 'single count'); s.gl(o+6, len(c))
            elif k in (2, 3): need(r.u16(o+4) == len(c), 'count'); [s.gl(at(o+6+2*i)+2, r.u16(at(o+6+2*i))) for i in range(len(c))]
            elif k == 4:
                need(r.u16(o+4) == len(c), 'liga count')
                for i in range(len(c)):
                    q = at(o+6+2*i)
                    for j in range(r.u16(q)): l = q+r.u16(q+2+2*j); s.gl(l, 1); need(r.u16(l+2) > 0, 'liga'); s.gl(l+4, r.u16(l+2)-1)
            elif k == 8: pass
            else: raise Bad('GSUB kind %d' % k)
        elif k in (4, 5, 6):
            b = s.cov(at(o+4)); n = r.u16(o+6); m, q = at(o+8), at(o+10); need(r.u16(m) == len(c) and r.u16(q) == len(b), 'mark count')
            for i in range(len(c)): need(r.u16(m+2+4*i) < n, 'mark class'); s.anchor(m+r.u16(m+4+4*i))
            for i in range(len(b)):
                if k == 5: l = q+r.u16(q+2+2*i); rows, base = r.u16(l), l; st = l+2
                else: rows, base, st = 1, q, q+2+2*n*i
                for x in range(rows*n): a = r.u16(st+2*x); a and s.anchor(base+a)
        else: need(k in (1, 2, 3), 'GPOS kind %d' % k)
def check(path):
    d = open(path, 'rb').read(); r = R(d); n = r.u16(4); need(d[:4] == b'\0\1\0\0', 'magic'); last = ''; end = 12+16*n
    for i in range(n):
        o = 12+16*i; t = r.tag(o); need(t > last, 'table order'); last = t; c, a, l = r.u32(o+4), r.u32(o+8), r.u32(o+12); need(a % 4 == 0 and a == end, 'table place '+t); end = a+(l+3)//4*4
        b = d[a:a+l]+b'\0'*(-l % 4)
        if t == 'head': b = b[:8]+b'\0'*4+b[12:]
        need(sum(struct.unpack('>%dI' % (len(b)//4), b)) & 0xffffffff == c, 'checksum '+t)
    need(end == len(d), 'length'); need(sum(struct.unpack('>%dI' % (len(d)//4), d)) & 0xffffffff == 0xB1B0AFBA, 'whole checksum')
    T = tables(d); ng = R(T['maxp']).u16(4); need(len(T['maxp']) == 32, 'maxp'); need(not set(T) & {'DSIG', 'fvar', 'gvar', 'CFF ', 'kern', 'HVAR', 'STAT'}, 'left over table')
    h = R(T['head']); em = h.u16(18); need(h.u32(12) == 0x5F0F3CF5 and h.u16(50) == 1, 'head'); need(len(T['loca']) == 4*ng+4, 'loca'); lo = struct.unpack('>%dI' % (ng+1), T['loca'])
    need(all(a <= b for a, b in zip(lo, lo[1:])) and lo[-1] <= len(T['glyf']), 'loca order'); w = widths(T); hh = R(T['hhea']); nl = hh.u16(34); hm = R(T['hmtx']); need(len(T['hmtx']) == 4*nl+2*(ng-nl), 'hmtx')
    mp, mc = R(T['maxp']).u16(6), R(T['maxp']).u16(8); box = [9999, 9999, -9999, -9999]; ink = {}; mins = [9999, 9999, -99999]
    for g in range(ng):
        if lo[g] == lo[g+1]: continue
        x = R(T['glyf'][lo[g]:lo[g+1]]); q = glyph(T, g); pts = [p for l in q for p in l]
        b = [x.i16(2+2*i) for i in range(4)]; lsb = hm.i16(4*g+2) if g < nl else hm.i16(4*nl+2*(g-nl))
        if pts:
            m = [min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)]
            if x.i16(0) >= 0: need(b == m, 'box of glyph %d' % g); need(len(pts) <= mp and len(q) <= mc, 'maxp %d' % g)
            ink[g] = b; box = [min(box[0], b[0]), min(box[1], b[1]), max(box[2], b[2]), max(box[3], b[3])]
            mins = [min(mins[0], lsb), min(mins[1], w[g]-lsb-(b[2]-b[0])), max(mins[2], lsb+b[2]-b[0])]
    need([h.i16(36+2*i) for i in range(4)] == box, 'head box'); need([hh.i16(12), hh.i16(14), hh.i16(16)] == mins and hh.u16(10) == max(w), 'hhea edges')
    cm = R(T['cmap']); subs = {}
    for i in range(cm.u16(2)): subs[cm.u16(4+8*i), cm.u16(6+8*i)] = cm.u32(8+8*i)
    need(sorted(subs) == [(0, 3), (0, 4), (3, 1), (3, 10)], 'cmap kinds'); one = lambda o: cmap({'cmap': P('>HHHHI', 0, 1, 3, 1, 12)+T['cmap'][o:]}); m4, m12 = one(subs[3, 1]), one(subs[3, 10])
    need({c: g for c, g in m12.items() if c < 0xFFFF} == m4, 'cmap 4 and 12 differ'); need(max(m12.values()) < ng, 'cmap glyph')
    cell = w[m12[0x4D]]; need(all(w[m12[c]] == cell for c in range(0x20, 0x7F)), 'letters not equal'); bad = [c for c, g in m12.items() if w[g] % cell]; need(not bad, 'width of U+%04X' % (bad+[0])[0]); need(all(x % cell == 0 for x in w), 'width of a glyph without character: %s' % [g for g in range(ng) if w[g] % cell][:5])
    o = R(T['OS/2']); need(o.u16(0) == 4 and len(T['OS/2']) == 96, 'OS/2'); need(o.i16(2) == cell and T['OS/2'][35] == 9 and R(T['post']).u32(12) == 1, 'fixed flags')
    a, de = hh.i16(4), hh.i16(6); need((o.i16(68), o.i16(70), o.i16(72), o.u16(74), -o.u16(76), hh.i16(8)) == (a, de, 0, a, de, 0) and o.u16(62) & 0x80, 'line height'); N = names(T); need(o.u16(62) & 0x40 == 0 or not o.u16(62) & 0x21, 'style bits')
    bold, ital = bool(h.u16(44) & 1), bool(h.u16(44) & 2); need((bool(o.u16(62) & 32), bool(o.u16(62) & 1)) == (bold, ital) and o.u16(4) == (700 if bold else 400), 'bold / italic'); need((R(T['post']).i16(4) < 0) == ital, 'slope')
    st = {(0, 0): 'Regular', (1, 0): 'Bold', (0, 1): 'Italic', (1, 1): 'Bold Italic'}[bold, ital]; need(N[0x409, 2] == st, 'name 2'); need(len(N[0x409, 1]) < 32 and all(33 <= ord(c) < 127 and c not in '[](){}<>/%' for c in N[0x409, 6]) and len(N[0x409, 6]) < 64, 'name 6')
    out = []
    for k in ('GSUB', 'GPOS'):
        if k in T: L = Layout(T, k, ng); out.append('%s %d lookups %s' % (k, L.nl, '/'.join(s.strip()+':'+'+'.join(dict.fromkeys(f)) for s, f in L.scripts.items())))
    if 'GDEF' in T: G = object.__new__(Layout); G.r, G.n = R(T['GDEF']), ng; G.r.u16(4) and G.cls(G.r.u16(4)); G.r.u16(10) and G.cls(G.r.u16(10))
    # Icons stay in their line; drawn lines reach the edges.
    for c, g in m12.items():
        if '/mix-' not in path and (0xE0A0 <= c < 0xF900 or c >= 0xF0000) and g in ink and ink[g][0] < -.12*cell-2: raise Bad('icon U+%04X starts outside' % c)
        if '/mix-' not in path and c == 0x2500: need(ink[g][0] <= 0 and ink[g][2] >= cell, 'line gap')
        if '/mix-' not in path and c == 0x2502: need(ink[g][1] <= de and ink[g][3] >= a, 'line gap')
    return dict(path=path, st=st, N=N, em=em, ratio=(round(cell/em, 4), round(a/em, 3), round(de/em, 3)), chars=set(m12), wide={c: round(w[g]/cell) for c, g in m12.items()}, glyphs=ng, out=out)
if __name__ == '__main__':
    a = sys.argv[1:]; src = a[a.index('--from')+1:] if '--from' in a else []; a = a[:len(a)-len(src)-1] if src else a; fs = []; fail = 0
    for p in a:
        try: f = check(p); fs.append(f); print('ok ', os.path.basename(p), f['st'], f['glyphs'], 'glyphs', len(f['chars']), 'characters', f['ratio'], *f['out'])
        except Exception as e: fail = 1; print('BAD', os.path.basename(p), type(e).__name__, e)
    if len(fs) > 1 and not fail:
        try:
            need(len({f['ratio'] for f in fs}) == 1, 'cells or lines differ'); need(len({f['N'][0x409, 1] for f in fs}) == 1, 'family'); need(len({f['st'] for f in fs}) == len(fs), 'styles'); need(len({f['N'][0x409, 6] for f in fs}) == len(fs) and len({f['N'][0x409, 4] for f in fs}) == len(fs), 'names')
            need(all(f['chars'] == fs[0]['chars'] for f in fs), 'characters differ between styles')
            need(all(f['wide'] == fs[0]['wide'] for f in fs), 'widths differ between styles')
            print('ok  one family of', len(fs))
        except Bad as e: fail = 1; print('BAD family', e)
    for s in src:
        S = names_of = tables(open(s, 'rb').read()); r = R(S['name']); st = r.u16(4)
        for i in range(r.u16(2)):
            p, e, l, n, ln, o = struct.unpack_from('>6H', r.d, 6+12*i)
            if p == 3 and l == 0x409 and n in (0, 7, 13):
                t = r.d[st+o:st+o+ln].decode('utf-16-be').strip()
                for f in fs:
                    if t not in f['N'].get((0x409, n), ''): fail = 1; print('BAD', os.path.basename(f['path']), 'lost name', n, 'of', os.path.basename(s))
    if src and not fail: print('ok  all copyright, trademark and licence lines are kept')
    sys.exit(fail)
