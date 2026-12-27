# Made the fonts in families/fonts (only needed again when they must change; reads two files of stand-in/): letters of a free font (OFL) pressed into cells, invented names, and joined signs built like those of the known coding fonts.
import sys, os, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sfnt import *
here = os.path.dirname(os.path.abspath(__file__))+'/../families/fonts/'
OWNERS = []
def source(name):
    T = tables(open(here+'../../../stand-in/'+name, 'rb').read()); n = R(T['name'])
    for i in range(n.u16(2)):
        p, e, l, k, ln, o = struct.unpack_from('>6H', n.d, 6+12*i)
        if k == 0 and p == 3: OWNERS[:] = [n.d[n.u16(4)+o:n.u16(4)+o+ln].decode('utf-16-be')]  # the letters are theirs, so their line stays
    m, w = cmap(T), widths(T)
    return {c: (glyph(T, g), w[g]) for c, g in m.items()}
def cell(src, upem, w, bold=0):
    k = upem/1000; out = {}
    for c, (l, a) in src.items():
        if not (32 <= c < 0x180 or 0x2010 <= c < 0x2230): continue
        xs = [p[0] for q in l for p in q]
        if not xs: out[c] = []; continue
        ink = max(xs)-min(xs); s = min(1, w/k*.86/ink); mid = (max(xs)+min(xs))/2
        out[c] = [[((x-mid)*s*k+w/2, y*k, on) for x, y, on in q] for q in l]
    return out
# --- building blocks of the layout tables
def cov(gs): gs = sorted(set(gs)); return P('>HH', 1, len(gs))+b''.join(P('>H', g) for g in gs)
def block(head, parts):  # head: list of ints (written) or ('o', i): distance to part i
    size = 2*len(head); at, off = [], size
    for p in parts: at.append(off); off += len(p)
    return b''.join(P('>H', at[h[1]] if isinstance(h, tuple) else h) for h in head)+b''.join(parts)
def single(m): ks = sorted(m); return block([2, ('o', 0), len(ks)]+[m[k] for k in ks], [cov(ks)])
def alternate(m): ks = sorted(m); return block([1, ('o', 0), len(ks)]+[('o', i+1) for i in range(len(ks))], [cov(ks)]+[P('>H', len(m[k]))+b''.join(P('>H', g) for g in m[k]) for k in ks])
def liga(m):  # first -> [(rest, lig)]
    ks = sorted(m); sets = [block([len(m[k])]+[('o', i) for i in range(len(m[k]))], [P('>HH', lig, len(r)+1)+b''.join(P('>H', g) for g in r) for r, lig in m[k]]) for k in ks]
    return block([1, ('o', 0), len(ks)]+[('o', i+1) for i in range(len(ks))], [cov(ks)]+sets)
def chain3(back, inp, ahead, acts):
    h, parts = [3], []
    for row in (back, inp, ahead):
        h.append(len(row))
        for g in row: h.append(('o', len(parts))); parts.append(cov(g))
    return block(h+[len(acts)]+[x for a in acts for x in a], parts)
def classdef(m): ks = sorted(m); return P('>HH', 2, len(ks))+b''.join(P('>HHH', k, k, m[k]) for k in ks)
def chain2(cover, cb, ci, ca, sets):  # sets: class -> [(back, rest, ahead, acts)]
    n = max(ci.values())+1; parts = [cov(cover), classdef(cb), classdef(ci), classdef(ca)]; h = [2, ('o', 0), ('o', 1), ('o', 2), ('o', 3), n]
    for k in range(n):
        if not sets.get(k): h.append(0); continue
        rs = []
        for b, i, a, acts in sets[k]: rs.append(b''.join(P('>H', x) for x in [len(b), *b, len(i)+1, *i, len(a), *a, len(acts), *[y for z in acts for y in z]]))
        h.append(('o', len(parts))); parts.append(block([len(rs)]+[('o', i) for i in range(len(rs))], rs))
    return block(h, parts)
def gsub(lookups, features, scripts=('DFLT', 'latn'), ext=()):
    ll = []
    for i, (kind, flag, subs) in enumerate(lookups):
        if i in ext:
            # behind an "extension", as large fonts do
            subs = [P('>HHI', 1, kind, 8)+s for s in subs]; kind = 7
        ll.append(block([kind, flag, len(subs)]+[('o', k) for k in range(len(subs))], subs))
    L = block([len(ll)]+[('o', i) for i in range(len(ll))], ll); fs = sorted(features, key=lambda f: f[0])
    off, F, body = 2+6*len(fs), P('>H', len(fs)), b''
    for t, v in fs: F += t.encode()+P('>H', off+len(body)); body += P('>HH', 0, len(v))+b''.join(P('>H', x) for x in v)
    F += body; lang = P('>HHH', 0, 0xFFFF, len(fs))+b''.join(P('>H', i) for i in range(len(fs)))
    S = P('>H', len(scripts)); o = 2+6*len(scripts)
    for i, t in enumerate(sorted(scripts)): S += t.encode()+P('>H', o+i*(4+len(lang)))
    S += (P('>HH', 4, 0)+lang)*len(scripts)
    return P('>IHHH', 0x10000, 10, 10+len(S), 10+len(S)+len(F))+S+F+L
def box(x0, y0, x1, y1): return [(x0, y0, 1), (x0, y1, 1), (x1, y1, 1), (x1, y0, 1)]
def arrow(w, u, n, dash=1, last=True):
    # an arrow over n cells that ends in the last (or starts in the first) cell
    a, z = (-(n-1)*w, w) if last else (0, n*w); y = u*.3; t = u*.04; g = u*.075
    ls = [box(a+.08*w, y+g-t, z-.35*w, y+g+t), box(a+.08*w, y-g-t, z-.35*w, y-g+t)] if dash == 2 else [box(a+.08*w, y-t, z-.2*w, y+t)]
    return ls+[[(z-.55*w, y+u*.21, 1), (z-.45*w, y+u*.27, 1), (z-.06*w, y, 1), (z-.45*w, y-u*.27, 1), (z-.55*w, y-u*.21, 1), (z-.24*w, y, 1)]]
OFL = 'This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a FAQ at: https://openfontlicense.org'
class F:
    def __init__(s, src, upem, w): s.u, s.w = upem, w; s.g = [[box(50, 0, w-50, upem*.7)]]; s.a = [w]; s.m = {}; s.n = {}; [s.put(chr(c), l, c=c) for c, l in sorted(src.items())]
    def put(s, name, lines, adv=None, c=None):
        s.n[name] = len(s.g); s.g.append(lines); s.a.append(s.w if adv is None else adv)
        if c is not None: s.m[c] = s.n[name]
        return s.n[name]
def letters(src, name, bold, W=600):
    """like the best known one: each sign becomes empty (SPC), the last one gets the drawing; rules by coverage, exceptions first"""
    f = F(src, 1000, W); n = f.n; spc = f.put('SPC', []); D = {}
    for w in ['->', '=>', '-->', '!=', '==', '===', '!==', '<=', '>=', '|>', '::', '&&']:
        k = len(w); u = 1000
        if w in ('->', '-->', '=>', '|>'): l = arrow(600, u, k, 2 if '=' in w else 1)
        else:
            l = [box(-(k-1)*600+60+i*130, 80, -(k-1)*600+140+i*130, 520) for i in range(k)]+[box(-(k-1)*600+60, 330, 540, 400), box(-(k-1)*600+60, 180, 540, 250)]
        D[w] = f.put(w+'.liga', l)
    z = n['0']; slash = f.put('zero.slash', composite([(z, 0, 0), (n['/'], 0, 0)]))
    aalt = f.put('a.alt', [[(x, y*.8, on) for x, y, on in l] for l in f.g[n['a']]]); g1 = f.put('g.1', f.g[n['q']]); g2 = f.put('g.2', f.g[n['9']])
    aring = f.m.get(0xE5)
    if aring: f.g[aring] = composite([(n['a'], 0, 0), (n['.'], 0, 600)])
    look = []; calt = []
    singles = {}
    def one(a, b):
        if (a, b) not in singles: singles[a, b] = len(look); look.append((1, 0, [single({a: b})]))
        return singles[a, b]
    for w in sorted(D, key=len, reverse=True):
        g = [n[c] for c in w]; subs = [chain3([[g[0]]], [[g[0]]], [[x] for x in g[1:]], []), chain3([], [[g[0]]], [[x] for x in g[1:]]+[[g[-1]]], [])]
        k = len(g)
        subs.append(chain3([[spc]]*(k-1), [[g[-1]]], [], [(0, one(g[-1], D[w]))]))
        for i in range(k-2, -1, -1): subs.append(chain3([[spc]]*i, [[g[i]]], [[x] for x in g[i+1:]], [(0, one(g[i], spc))]))
        calt.append(len(look)); look.append((6, 0, subs))
    s1 = len(look); look.append((1, 0, [single({n['a']: aalt})])); s2 = len(look); look.append((1, 0, [single({z: slash})])); s3 = len(look); look.append((3, 0, [alternate({n['g']: [g1, g2]})]))
    G = gsub(look, [('calt', calt), ('ss01', [s1]), ('zero', [s2]), ('cv01', [s3])], ext=(calt[0], s1))
    N = {0: OWNERS[0]+'\nCopyright 2026 The Proof Letters Authors', 1: name, 2: 'Bold' if bold else 'Regular', 4: name, 5: 'Version 1.0', 6: name.replace(' ', ''), 7: name+' is a trademark of nobody.', 13: OFL, 14: 'https://openfontlicense.org'}
    return build(1000, f.g, f.a, f.m, N, {'GSUB': G}, bold=bold)
def joins(src, name):
    """like the second one: 2000 units, arrows of any length from pieces (rules by class), ligatures of real kind, rules for letters that must stay behind"""
    f = F(src, 2000, 1200); n = f.n; lig = f.put('LIG', []); t = 80; y = 600
    bar = lambda a, b: [box(a, y+150-t, b, y+150+t), box(a, y-150-t, b, y-150+t)]
    st, mi, en = f.put('eq.start', bar(100, 1220)), f.put('eq.mid', bar(-20, 1220)), f.put('eq.end', bar(-20, 1100))
    head = f.put('gt.end', bar(-20, 700)+[[(500, 1050, 1), (650, 1150, 1), (1100, 600, 1), (650, 50, 1), (500, 150, 1), (880, 600, 1)]])
    ne = f.put('!=.liga', [box(-1050, 450, 1050, 550), box(-1050, 850, 1050, 950), [(-250, 200, 1), (100, 1300, 1), (250, 1300, 1), (-100, 200, 1)]])
    www = f.put('www.liga', [box(-2300, 0, 1100, 1000)]); fi = f.put('fi.liga', [box(50, 0, 1150, 1400)]); x = f.put('x.mul', [box(300, 300, 900, 900)])
    tri = f.put('||>.liga', [box(200, -100, 400, 1500), box(700, -100, 900, 1500)]+[[(q+2400, r, o) for q, r, o in l] for l in arrow(1200, 2000, 1)], adv=3600)
    col = f.put('colon.up', [[(q, r+140, o) for q, r, o in l] for l in f.g[n[':']]])
    E, GT, LT = n['='], n['>'], n['<']; look = [
      (1, 0, [single({E: st})]), (1, 0, [single({E: mi})]), (1, 0, [single({E: en})]), (1, 0, [single({GT: head})]), (1, 0, [single({n['!']: lig})]), (1, 0, [single({E: ne})]),
      (1, 0, [single({n['w']: lig})]), (1, 0, [single({n['w']: www})]), (1, 0, [single({n[':']: col})]), (1, 0, [single({n['x']: x})])]
    # != but not in !==
    look.append((6, 0, [chain3([[n['!']]], [[n['!']]], [[E]], []), chain3([], [[n['!']]], [[E], [E]], []), chain3([], [[n['!']], [E]], [], [(0, 4), (1, 5)])]))
    # rows of = with an optional head, by class: 1 '=', 2 '>', 3 pieces that are done
    cb = {st: 3, mi: 3}; ci = {E: 1, GT: 2}; ca = {E: 1, GT: 2}
    look.append((6, 0, [chain2([E, GT], cb, ci, ca, {1: [([3], [], [1], [(0, 1)]), ([3], [], [2], [(0, 1)]), ([3], [], [], [(0, 2)]), ([], [], [1], [(0, 0)]), ([], [], [2], [(0, 0)])], 2: [([3], [], [], [(0, 3)])]})]))
    look.append((6, 0, [chain3([], [[n['w']], [n['w']], [n['w']]], [], [(0, 6), (1, 6), (2, 7)])]))
    look.append((6, 0, [chain3([[n[str(i)] for i in range(10)]], [[n[':']]], [[n[str(i)] for i in range(10)]], [(0, 8)]), chain3([[n['0']]], [[n['x']]], [[n[c] for c in '0123456789ABCDEF']], [(0, 9)])]))
    look.append((4, 0, [liga({n['|']: [([n['|'], GT], tri)], n['f']: [([n['i']], fi)]})]))
    G = gsub(look, [('calt', [10, 11, 12, 13]), ('liga', [14])], ext=(11,))
    N = {0: OWNERS[0]+'\nCopyright 2026 The Proof Joins Authors, with Reserved Font Name "Joins"', 1: name, 2: 'Regular', 4: name, 5: 'Version 2.0', 6: name.replace(' ', ''), 13: OFL}
    return build(2000, f.g, f.a, f.m, N, {'GSUB': G}, asc=1.0, desc=.3)
def icons(name, count):
    import math, random
    rnd = random.Random(7); g = [[box(50, 0, 950, 700)]]; m = {}; a = [1024]
    codes = [*range(0xE0A0, 0xE0A3), *range(0xE0B0, 0xE0D5), *range(0xE200, 0xE2AA), *range(0xEA60, 0xEC1F), *range(0xEE00, 0xEE0C), *range(0xF000, 0xF2FF), *range(0xF0001, 0xF1AF0)][:count]
    for c in codes:
        w, h = rnd.randint(300, 1500), rnd.randint(300, 1300); k = rnd.randint(3, 12); x0 = rnd.randint(-80, 100); y0 = rnd.randint(-300, 100)
        out = [(x0+w/2+w/2*math.cos(-2*math.pi*i/(2*k))*(1 if i % 2 else .55), y0+h/2+h/2*math.sin(-2*math.pi*i/(2*k))*(1 if i % 2 else .55), 1) for i in range(2*k)]
        hole = [(x0+w/2+w*.12*math.cos(2*math.pi*i/8), y0+h/2+h*.12*math.sin(2*math.pi*i/8), i % 2) for i in range(8)]
        m[c] = len(g); g.append([out, hole]); a.append(1024)
    return build(1024, g, a, m, {0: 'Copyright 2026 The Proof Icons Authors', 1: name, 2: 'Regular', 4: name, 5: 'Version 3', 6: name.replace(' ', ''), 13: 'MIT License: Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files.'})
def many(name, count):
    # as many signs as a Chinese and Japanese font has, about as many points each
    import math, random
    rnd = random.Random(3); g = [[box(50, 0, 950, 700)]]; m = {}
    for c in range(0x3400, 0x3400+count):
        l = []
        for k in range(6):
            x, y, w, h = rnd.randint(30, 700), rnd.randint(-80, 700), rnd.randint(40, 270), rnd.randint(40, 160)
            l.append([(x+w/2+w/2*math.cos(-2*math.pi*i/16), y+h/2+h/2*math.sin(-2*math.pi*i/16), i % 2) for i in range(16)])
        m[c] = len(g); g.append(l)
    return build(1000, g, [1000]*len(g), m, {0: 'Copyright 2026 The Proof Many Authors', 1: name, 2: 'Regular', 4: name, 5: 'Version 1', 6: name.replace(' ', ''), 13: OFL})
if __name__ == '__main__':
    r, b = source('IBMPlexSans-Regular-Latin1.ttf'), source('IBMPlexSans-SemiBold-Latin1.ttf'); w = lambda n, d: (open(here+n, 'wb').write(d), print(n, len(d)))
    L = bytearray(letters(cell(r, 1000, 600), 'Proof Letters', False)); T = tables(bytes(L)); q = 4*cmap(T)[0x71]+2; H = bytearray(T['hmtx']); struct.pack_into('>h', H, q, struct.unpack_from('>h', H, q)[0]+25); T['hmtx'] = bytes(H)  # one letter whose place is only right with the table of widths
    w('test-letters-regular.ttf', pack(T)); w('test-narrow.ttf', letters(cell(r, 1000, 520), 'Proof Narrow', False, 520)); w('test-letters-bold.ttf', letters(cell(b, 1000, 600), 'Proof Letters', True))
    w('test-joins.ttf', joins(cell(r, 2000, 1200), 'Proof Joins')); w('test-icons.ttf', icons('Proof Icons', 3000))
    if 'many' in sys.argv: w('large-many.ttf', many('Proof Many', 27000))
