# Reads and writes font tables with plain Python 3.9. Written apart from the engine, so that the same mistake is not made twice.
import struct
class Bad(Exception): pass
def need(ok, what):
    if not ok: raise Bad(what)
class R:
    def __init__(s, d): s.d = d
    def u8(s, o): return s.d[o]
    def u16(s, o): return struct.unpack_from('>H', s.d, o)[0]
    def i16(s, o): return struct.unpack_from('>h', s.d, o)[0]
    def u32(s, o): return struct.unpack_from('>I', s.d, o)[0]
    def tag(s, o): return s.d[o:o+4].decode('latin1')
    def at(s, o): return R(s.d[o:])
def tables(d, index=0):
    r = R(d); b = r.u32(12+4*index) if d[:4] == b'ttcf' else 0
    return {r.tag(b+12+16*i): d[r.u32(b+20+16*i):r.u32(b+20+16*i)+r.u32(b+24+16*i)] for i in range(r.u16(b+4))}
def glyph(T, g, deep=0):
    """points as lists of (x, y, on) for each line"""
    head, loca, glyf = R(T['head']), R(T['loca']), T['glyf']
    o = (lambda i: loca.u32(4*i)) if head.u16(50) else (lambda i: 2*loca.u16(2*i))
    need(deep < 9, 'deep composite'); d = R(glyf[o(g):o(g+1)])
    if len(d.d) < 10: return []
    n = d.i16(0)
    if n < 0:
        out, p = [], 10
        while True:
            f, k = d.u16(p), d.u16(p+2); p += 4
            if f & 1: dx, dy = d.i16(p), d.i16(p+2); p += 4
            else: dx, dy = struct.unpack_from('>bb', d.d, p); p += 2
            need(f & 2, 'points'); a = [1, 0, 0, 1]; z = lambda q: d.i16(q)/16384
            if f & 8: a = [z(p), 0, 0, z(p)]; p += 2
            elif f & 64: a = [z(p), 0, 0, z(p+2)]; p += 4
            elif f & 128: a = [z(p), z(p+2), z(p+4), z(p+6)]; p += 8
            for l in glyph(T, k, deep+1): out.append([(a[0]*x+a[2]*y+dx, a[1]*x+a[3]*y+dy, on) for x, y, on in l])
            if not f & 32: return out
    ends = [d.u16(10+2*i) for i in range(n)]; p = 12+2*n+d.u16(10+2*n); np = ends[-1]+1 if n else 0
    fl = []
    while len(fl) < np:
        f = d.u8(p); p += 1; fl.append(f); need(not f & 0x80, 'reserved flag')
        if f & 8: fl += [f]*d.u8(p); p += 1
    need(len(fl) == np, 'flags')
    def axis(short, same):
        nonlocal p; v, out = 0, []
        for f in fl:
            if f & short: v += d.u8(p) if f & same else -d.u8(p); p += 1
            elif not f & same: v += d.i16(p); p += 2
            out.append(v)
        return out
    x, y = axis(2, 16), axis(4, 32); need(p <= len(d.d), 'glyph too short')
    out, a = [], 0
    for e in ends: need(e >= a-1, 'ends'); out.append([(x[i], y[i], fl[i] & 1) for i in range(a, e+1)]); a = e+1
    return out
def cmap(T):
    r = R(T['cmap']); best = {}
    for i in range(r.u16(2)):
        s = r.at(r.u32(8+8*i))
        if s.u16(0) == 12:
            for k in range(s.u32(12)):
                a, b, g = struct.unpack_from('>III', s.d, 16+12*k)
                for c in range(a, b+1): best[c] = g+c-a
        elif s.u16(0) == 4:
            n = s.u16(6)//2
            for k in range(n):
                e, a, d, ro = s.u16(14+2*k), s.u16(16+2*(n+k)), s.u16(16+2*(2*n+k)), s.u16(16+2*(3*n+k))
                for c in range(a, e+1):
                    g = (c+d) & 65535 if not ro else s.u16(16+2*(3*n+k)+ro+2*(c-a))
                    if ro and g: g = (g+d) & 65535
                    if g and c != 65535: best.setdefault(c, g)
    return best
def widths(T):
    n, m = R(T['maxp']).u16(4), R(T['hhea']).u16(34); h = R(T['hmtx'])
    return [h.u16(4*min(i, m-1)) for i in range(n)]
# ---- writing, for the test fonts
P = struct.pack
def enc(lines):
    if not lines: return b''
    pts = [p for l in lines for p in l]; xs = [round(p[0]) for p in pts]; ys = [round(p[1]) for p in pts]
    o = P('>hhhhh', len(lines), min(xs), min(ys), max(xs), max(ys)); e = -1
    for l in lines: e += len(l); o += P('>H', e)
    o += P('>H', 0)+bytes(int(bool(p[2])) for p in pts); px = 0
    for x in xs: o += P('>h', x-px); px = x
    px = 0
    for y in ys: o += P('>h', y-px); px = y
    return o+b'\0'*(-len(o) % 4)
def composite(parts):
    o = P('>hhhhh', -1, 0, -200, 600, 800)
    for i, (g, dx, dy) in enumerate(parts): o += P('>HHhh', 3 | (32 if i+1 < len(parts) else 0), g, dx, dy)
    return o+b'\0'*(-len(o) % 4)
def build(upem, glyphs, adv, cm, names, extra={}, asc=.95, desc=.25, bold=False, italic=False, fstype=0):
    glyf, loca = b'', []
    for g in glyphs: loca.append(len(glyf)); glyf += g if isinstance(g, bytes) else enc(g)
    loca.append(len(glyf)); n = len(glyphs)
    segs = []
    for c, g in sorted(cm.items()):
        if segs and segs[-1][1] == c-1 and segs[-1][2]+c-segs[-1][0] == g: segs[-1][1] = c
        else: segs.append([c, c, g])
    c12 = P('>HHIII', 12, 0, 16+12*len(segs), 0, len(segs))+b''.join(P('>III', *s) for s in segs)
    st, rec = b'', b''
    for i, s in sorted(names.items()): u = s.encode('utf-16-be'); rec += P('>6H', 3, 1, 0x409, i, len(u), len(st)); st += u
    A, D = round(asc*upem), round(desc*upem)
    T = {'glyf': glyf, 'loca': b''.join(P('>I', x) for x in loca), 'cmap': P('>HHHHI', 0, 1, 3, 10, 12)+c12,
      'hmtx': b''.join(P('>Hh', a, struct.unpack_from('>h', glyf, loca[i]+2)[0] if loca[i+1] > loca[i] else 0) for i, a in enumerate(adv)), 'maxp': P('>IH', 0x10000, n)+P('>13H', 400, 40, 400, 40, 2, 0, 0, 0, 0, 64, 0, 8, 4),
      'head': P('>IIIIHHQQhhhhHHhhh', 0x10000, 0x10000, 0, 0x5F0F3CF5, 3, upem, 0, 0, 0, -D, upem, A, bold | italic << 1, 8, 2, 1, 0),
      'hhea': P('>IhhhH3h3h4hhH', 0x10000, A, -D, 0, max(adv), 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, n),
      'OS/2': P('>HhHHH11h', 4, adv[1], 700 if bold else 400, 5, fstype, *[50]*11)+bytes([2, 0, 5, 9, 0, 0, 0, 0, 0, 0])+P('>4I', 1, 0, 0, 0)+b'TEST'+P('>HHHhhhHHIIhhHHH', 0x40, 32, 0xFFFF, A, -D, 0, A, D, 1, 0, 500, 700, 0, 32, 3),
      'post': P('>IIhhIIIII', 0x30000, 0, -100, 50, 1, 0, 0, 0, 0), 'name': P('>HHH', 0, len(names), 6+12*len(names))+rec+st}
    T.update(extra); return pack(T)
def pack(T, magic=b'\0\1\0\0'):
    n = len(T); off = 12+16*n; d = b''; body = b''; hp = 0
    s = lambda b: sum(struct.unpack('>%dI' % ((len(b)+3)//4), b+b'\0'*(-len(b) % 4))) & 0xffffffff
    for k in sorted(T):
        if k == 'head': hp = off
        d += k.encode()+P('>III', s(T[k]), off, len(T[k])); body += T[k]+b'\0'*(-len(T[k]) % 4); off = 12+16*n+len(body)
    lg = n.bit_length()-1; f = bytearray(magic+P('>4H', n, 16 << lg, lg, n*16-(16 << lg))+d+body)
    if hp: struct.pack_into('>I', f, hp+8, (0xB1B0AFBA-s(bytes(f))) & 0xffffffff)
    return bytes(f)
