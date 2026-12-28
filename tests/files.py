"""Makes the files that the page test drops: fonts with invented names and licences, damaged ones, .zip and .woff.
The letters come from fonts of the project that reserve no name (JetBrains Mono without its joined signs, Reem Kufi). Everything lies in .tmp/files and is never part of the project."""
import os, sys, struct, zlib, zipfile
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here+'/../engine/tools'); places = [here+'/../'+d+'/' for d in ('engine/families/fonts', 'page/fonts/jetbrains-mono', 'page/fonts/reem-kufi')]
from sfnt import tables, R
out = here+'/../.tmp/files/'; os.makedirs(out, exist_ok=True); rd = lambda n: open(next((d+n for d in places if os.path.exists(d+n)), n), 'rb').read(); OFL = rd('OFL.txt').decode()
def write(T):
    n = len(T); k = 0
    while 2 << k <= n: k += 1
    h = struct.pack('>IHHHH', 0x4F54544F if 'CFF ' in T else 0x10000, n, 16 << k, k, n*16-(16 << k)); at = 12+16*n; body = b''
    for t in sorted(T): d = T[t]; p = d+b'\0'*(-len(d) % 4); h += t.encode()+struct.pack('>III', sum(struct.unpack('>%dI' % (len(p)//4), p)) & 0xFFFFFFFF, at+len(body), len(d)); body += p
    return h+body
def named(data, family, style='Regular', licence='', copyright='Copyright 2026 The Halberd people', fstype=0, weight=None):
    T = tables(data); st = rec = b''; N = {0: copyright, 1: family, 2: style, 4: family+' '+style, 5: 'Version 1.0', 6: family.replace(' ', '')+'-'+style, 13: licence}
    N = {k: v for k, v in N.items() if v}
    for i, s in sorted(N.items()): u = s.encode('utf-16-be'); rec += struct.pack('>6H', 3, 1, 0x409, i, len(u), len(st)); st += u
    T['name'] = struct.pack('>HHH', 0, len(N), 6+len(rec))+rec+st; o = bytearray(T['OS/2']); struct.pack_into('>H', o, 8, fstype)
    if weight: struct.pack_into('>H', o, 4, weight)
    T['OS/2'] = bytes(o); T.pop('DSIG', None); return write(T)
def woff(data):
    T = tables(data); n = len(T); at = 44+20*n; h = b''; body = b''
    for t in sorted(T): d = T[t]; z = zlib.compress(d); z = z if len(z) < len(d) else d; h += t.encode()+struct.pack('>IIII', at+len(body), len(z), len(d), 0); body += z+b'\0'*(-len(z) % 4)
    return struct.pack('>4sIIHHIHHIIIII', b'wOFF', 0x10000, at+len(body), n, 0, 12+16*n+sum(len(d)+3 & ~3 for d in T.values()), 1, 0, 0, 0, 0, 0, 0)+h+body
def put(n, d): open(out+n, 'wb').write(d)
ofl = 'This Font Software is licensed under the SIL Open Font License, Version 1.1.'; plain = lambda n: write({t: d for t, d in tables(rd(n)).items() if t != 'GSUB'}); reg, bold, it, arabic = [plain('JetBrainsMono-%s.ttf' % s) for s in ('Regular', 'Bold', 'Italic')]+[rd('reem-kufi-arabic.ttf')]
put('HalberdMono-Regular.ttf', named(reg, 'Halberd Mono', licence=ofl, copyright='Copyright 2026 The Halberd people, with Reserved Font Name "Halberd".')); put('HalberdMono-Bold.ttf', named(bold, 'Halberd Mono', 'Bold', ofl, weight=700))
put('ShopMono.ttf', named(reg, 'Shop Mono', licence='You may not modify, adapt or translate this font.')); put('QuietMono.ttf', named(reg, 'Quiet Mono')); put('UbuntuKind.ttf', named(arabic, 'Lantern Kufi', licence='Licensed under the Ubuntu Font Licence, Version 1.0'))
put('ShopArabic.ttf', named(arabic, 'Shop Arabic', licence='You may not modify this font.')); put('LanternSans.ttf', named(arabic, 'Lantern Sans', licence=ofl))
put('Halberd.woff', woff(open(out+'HalberdMono-Regular.ttf', 'rb').read())); put('short.ttf', reg[:60000]); put('holiday.jpg', b'\xff\xd8\xff\xe0'+os.urandom(5000)); put('web.woff2', open(here+'/../page/fonts/alyamama/alyamama-latin.woff2', 'rb').read()); put('OFL.txt', OFL.encode())
for n in ['test-letters-regular.ttf', 'test-letters-bold.ttf', 'test-letters.otf', 'test-letters-variable.ttf', 'test-icons.ttf', 'test-joins.ttf', 'aref-ruqaa-arabic.ttf']: put(n, rd(n))
with zipfile.ZipFile(out+'Halberd-1.0.zip', 'w', zipfile.ZIP_DEFLATED) as z:
    for s, d, w in [('Thin', reg, 100), ('Light', reg, 300), ('Regular', reg, 400), ('Medium', reg, 500), ('SemiBold', bold, 600), ('Bold', bold, 700), ('ExtraBold', bold, 800), ('Italic', it, 400), ('BoldItalic', it, 700)]: z.writestr('fonts/ttf/HalberdMono-%s.ttf' % s, named(d, 'Halberd Mono', s, ofl, weight=w))
    z.writestr('fonts/ttf/HalberdMonoNL-Regular.ttf', named(reg, 'Halberd Mono NL', licence=ofl)); z.writestr('fonts/variable/HalberdMono[wght].ttf', rd('test-letters-variable.ttf')); z.writestr('fonts/webfonts/HalberdMono-Regular.woff2', b'wOF2'); z.writestr('__MACOSX/fonts/ttf/._HalberdMono-Regular.ttf', b'xx')
    z.writestr('OFL.txt', 'Copyright 2026 The Halberd people, with Reserved Font Name "Halberd"\n\n'+OFL.split('\n\n', 2)[2])
with zipfile.ZipFile(out+'pictures.zip', 'w') as z: z.writestr('a.txt', 'nothing')
def ttc(fonts):
    h = struct.pack('>4sII', b'ttcf', 0x10000, len(fonts)); at = 12+4*len(fonts); body = b''; o = []
    for f in fonts:
        o.append(at+len(body)); n = struct.unpack_from('>H', f, 4)[0]; b = bytearray(f+b'\0'*(-len(f) % 4))
        for i in range(n): struct.pack_into('>I', b, 20+16*i, struct.unpack_from('>I', b, 20+16*i)[0]+o[-1])
        body += b
    return h+b''.join(struct.pack('>I', x) for x in o)+body
put('Halberd.ttc', ttc([open(out+'HalberdMono-%s.ttf' % s, 'rb').read() for s in ('Regular', 'Bold')]))
put('Hidden.ttc', ttc([open(out+'HalberdMono-Regular.ttf', 'rb').read(), named(rd('test-icons.ttf'), '.Halberd Signs', licence=ofl)])); put('ShopVariable.ttf', named(rd('test-letters-variable.ttf'), 'Shop Flex', licence='You may not modify this font.'))
put('OFL-Quiet.txt', ('Copyright 2026 The Halberd people\n\n'+OFL.split('\n\n', 2)[2]).encode())
put('SubmitMono.ttf', named(reg, 'Submit Mono', licence='All rights reserved. To use this font you must submit license requests to the Halberd people.')); put('TrialMono.ttf', named(reg, 'Trial Mono', licence='Trial version. Unlike fonts under the SIL Open Font License, this font must be bought.'))
# A free text beside the font, and the papers of a shop beside both. And the same family as an unpacked folder: Safari unpacks what it loads.
own = 'Copyright 2026 The Dune Mono Project Authors\n\n'+OFL.split('\n\n', 2)[2]
with zipfile.ZipFile(out+'Dune-shop.zip', 'w', zipfile.ZIP_DEFLATED) as z: z.writestr('Dune/DuneMono-Regular.ttf', named(reg, 'Dune Mono')); z.writestr('Dune/OFL.txt', own); z.writestr('Dune/Dune EULA.pdf', b'%PDF-1.4')
for d in ('ttf', 'web'): os.makedirs(out+'Dune/'+d, exist_ok=True)
for n, d in [('ttf/DuneMono-Regular.ttf', named(reg, 'Dune Mono')), ('ttf/DuneMono-Light.ttf', named(reg, 'Dune Mono', 'Light', weight=300)), ('ttf/DuneMono-Bold.ttf', named(bold, 'Dune Mono', 'Bold', weight=700)), ('web/DuneMono-Regular.woff2', b'wOF2'), ('OFL.txt', own.encode()), ('.DS_Store', b'x')]: put('Dune/'+n, d)
put('QuietArabic.ttf', named(arabic, 'Quiet Kufi')); put('ButMono.ttf', named(reg, 'But Mono', licence=ofl+' Commercial use requires a paid agreement with the Halberd people.')); put('OwnWords.ttf', named(reg, 'Own Words', licence='You are free to use this font in any project. Please ask before you touch the letters.'))
print(len(os.listdir(out)), 'files')
