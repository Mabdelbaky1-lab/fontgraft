# The test letters once more as OTF (cubic curves, subprograms, hints), and as a variable font with two weights. Then: is the engine's result the same shape as the TTF?
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sfnt import *; here = os.path.dirname(os.path.abspath(__file__))+'/../families/fonts/'
def num(v):
    v = round(v)
    if -107 <= v <= 107: return bytes([v+139])
    if 108 <= v <= 1131: v -= 108; return bytes([247+(v >> 8), v & 255])
    if -1131 <= v <= -108: v = -v-108; return bytes([251+(v >> 8), v & 255])
    return P('>Bh', 28, v)
def index(items):
    if not items: return P('>H', 0)
    o, off = P('>HB', len(items), 4), 1
    for i in items+[b'']: o += P('>I', off); off += len(i)
    return o+b''.join(items)
def curves(line):
    n = len(line); i = next((k for k in range(n) if line[k][2]), None)
    pts = line[i:]+line[:i] if i is not None else [((line[0][0]+line[-1][0])/2, (line[0][1]+line[-1][1])/2, 1)]+line
    pts = pts+[pts[0]]; out, c = [pts[0]], None
    for p in pts[1:]:
        if p[2]: out.append(('c', c, p) if c else ('l', p)); c = None
        else:
            if c: m = ((c[0]+p[0])/2, (c[1]+p[1])/2, 1); out.append(('c', c, m))
            c = p
    return out
def charstring(lines, w, k):
    cs = num(w-500)+num(0)+num(50)+b'\x12'+num(10)+num(40)+b'\x13\xc0'  # width, a hstemhm, a vertical hint and a hintmask
    x = y = 0
    for l in lines:
        if len(l) < 2: continue
        c = curves([(round(a), round(b), o) for a, b, o in l])[:]; s = c[0]; cs += num(s[0]-x)+num(s[1]-y)+b'\x15'; x, y = round(s[0]), round(s[1])
        for q in c[1:]:
            e = q[-1]; ex, ey = round(e[0]), round(e[1])
            if q[0] == 'l':
                if ey == y: cs += num(ex-x)+b'\x06'
                elif ex == x: cs += num(ey-y)+b'\x07'
                else: cs += num(ex-x)+num(ey-y)+b'\x05'
            else:
                a = (round(x+(q[1][0]-x)*2/3), round(y+(q[1][1]-y)*2/3)); b = (round(e[0]+(q[1][0]-e[0])*2/3), round(e[1]+(q[1][1]-e[1])*2/3))
                cs += num(a[0]-x)+num(a[1]-y)+num(b[0]-a[0])+num(b[1]-a[1])+num(ex-b[0])+num(ey-b[1])+b'\x08'
            x, y = ex, ey
    return cs+(num(0-107)+b'\x0a' if k % 2 else b'\x0e')  # every second one ends in a subprogram
def otf(src, dst, name):
    T = tables(open(here+src, 'rb').read()); w = widths(T); n = len(w); cs = index([charstring(glyph(T, g), w[g], g) for g in range(n)]); subrs = index([b'\x0e'])
    fixed = lambda v: P('>Bi', 29, v)
    head = b'\1\0\4\4'+index([name.encode()]); private = num(500)+b'\x14'+num(0)+b'\x15'; private += fixed(len(private)+6)+b'\x13'
    def top(a, b): return index([fixed(a)+b'\x11'+fixed(len(private))+fixed(b)+b'\x12'])
    strings = index([])+index([]); at = len(head)+len(top(0, 0))+len(strings); cff = head+top(at, at+len(cs))+strings+cs+private+subrs
    for k in ('glyf', 'loca'): T.pop(k)
    T['CFF '] = cff; T['maxp'] = P('>IH', 0x5000, n); open(here+dst, 'wb').write(pack(T, b'OTTO')); print(dst, len(cff))
def variable(a, b, dst):
    """wght 400 to 700: the points of the bold font as changes. Only glyphs with the same points take part."""
    A, B = tables(open(here+a, 'rb').read()), tables(open(here+b, 'rb').read()); n = len(widths(A)); data, off = b'', [0]; same = 0
    for g in range(n):
        p, q = [x for l in glyph(A, g) for x in l], [x for l in glyph(B, g) for x in l] if g < len(widths(B)) else None
        if p and q and len(p) == len(q) and [x[2] for x in p] == [x[2] for x in q] and struct.unpack_from('>h', A['glyf'], struct.unpack_from('>I', A['loca'], 4*g)[0])[0] >= 0:
            same += 1; body = b''
            for i in (0, 1):
                d = [round(y[i])-round(x[i]) for x, y in zip(p, q)]+[0]*4
                for k in range(0, len(d), 64): part = d[k:k+64]; body += bytes([0x40 | len(part)-1])+b''.join(P('>h', v) for v in part)
            body = b'\0'+body; data += P('>HHHHh', 1, 10, len(body), 0xA000, 16384)+body; data += b'\0'*(-len(data) % 4)
        off.append(len(data))
    A['gvar'] = P('>HHHHIHHI', 1, 0, 1, 0, 20+4*(n+1), n, 1, 20+4*(n+1))+b''.join(P('>I', x) for x in off)+data
    A['fvar'] = P('>HHHHHHHH', 1, 0, 16, 2, 1, 20, 2, 8)+b'wght'+P('>iiiHH', 400 << 16, 400 << 16, 700 << 16, 0, 256)+P('>HHi', 2, 0, 400 << 16)+P('>HHi', 2, 0, 700 << 16)
    open(here+dst, 'wb').write(pack(A)); print(dst, same, 'of', n, 'glyphs change')
otf('test-letters-regular.ttf', 'test-letters.otf', 'ProofLettersOTF')
variable('test-letters-regular.ttf', 'test-letters-bold.ttf', 'test-letters-variable.ttf')
