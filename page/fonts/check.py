#!/usr/bin/env python3
"""Compares everything that belongs to others with the list fonts.json.
python3 -I page/fonts/check.py              every file: checksum, licence, address, the name inside the font, the icon sets, files that nobody listed
python3 -I page/fonts/check.py page         the built page (dist/): only listed fonts, and every licence text unchanged
python3 -I page/fonts/check.py downloads    small mixes with the command line program: licences/ holds exactly the texts of what was used
python3 -I page/fonts/check.py public       what is still missing before anything may go public. Red on purpose until then
Ends with 0: good.  1: red."""
import base64, glob, hashlib, json, os, re, shutil, subprocess, sys, zlib
here = os.path.dirname(os.path.abspath(__file__)) + '/'; top = os.path.dirname(os.path.dirname(here[:-1])) + '/'
sys.path[:0] = [top + 'engine/tools', here + 'nerd-fonts']; sys.dont_write_bytecode = True
from sfnt import R, cmap, tables
import importlib; sets = importlib.import_module('icon-sets')
L = json.load(open(here + 'fonts.json', encoding='utf-8')); bad = []; know = []
FILES, ALSO, LIC, SETS, MISS = L['files'], L['also_served'], {l['id']: l for l in L['licences']}, L['icon_sets'], L['missing']
MORE = [s['also'] for s in SETS if 'also' in s]  # a licence text that a set only names by its address
def data(p): return open(p, 'rb').read()
def sha(b): return hashlib.sha256(b).hexdigest()
def blob(b): return hashlib.sha1(b'blob %d\0' % len(b) + b).hexdigest()  # the checksum that Git and the GitHub interface use
def path(f): return here + f['file']
def text(l): return data(here + LIC[l]['file']).decode('utf-8')
def codes(s): return {c for r in s.split(',') for a, z in [(r.split('-') * 2)[:2]] for c in range(int(a, 16), int(z, 16) + 1)}
def names(T):
    r = R(T['name']); st = r.u16(4); out = {}
    for i in range(r.u16(2)):
        o = 6 + 12 * i
        if r.u16(o) == 3: a = st + r.u16(o + 10); out.setdefault(r.u16(o + 6), r.d[a:a + r.u16(o + 8)].decode('utf-16-be'))
    return out
COMMON = set('the all and com org www copyright project authors author reserved font name with rights https http github inc corp systems incorporated trademark mono code sans'.split())
def telling(s): return {w for w in re.findall(r'[a-z]{3,}', s.lower())} - COMMON

def files():
    ids = [f['id'] for f in FILES + ALSO]
    for i in {i for i in ids if ids.count(i) > 1}: bad.append(f'{i}: stands there twice')
    for f in FILES + ALSO:
        n, p = f['id'], path(f)
        if not f.get('made_by'):
            for k in ('home', 'address'):
                if not str(f.get(k, '')).startswith('https://'): bad.append(f'{n}: no {k}')
        if f['original'] == ('changed' in f): bad.append(f'{n}: "changed" must say what was done to a file that is not the original, and only there')
        if f.get('licence') not in LIC: bad.append(f'{n}: no licence'); continue
        if not os.path.exists(p): bad.append(f'{n}: the file is not here'); continue
        b = data(p)
        if len(b) != f['bytes'] or sha(b) != f['sha256']: bad.append(f'{n}: another checksum or size than in the list')
        if p.endswith('.woff2'): continue
        N = names(tables(b))
        if not (N.get(16) or N[1]).startswith(f['family']): bad.append(f'{n}: the font calls itself "{N[1]}", the list says "{f["family"]}"')
        if not telling(N.get(0, '')) & telling(text(f['licence'])[:600]): bad.append(f'{n}: its licence text names another owner than the font')
        words = {w for r in L['reserved'] if re.search(r['family'], f['family'], re.I) for w in r['words']}
        for w in re.findall(r'Reserved Font Names? ["\'“](.+?)["\'”]', text(f['licence'])):
            if w not in words: bad.append(f'{n}: its licence reserves "{w}", the list "reserved" does not know it')
    for l in LIC.values():
        p = here + l['file']
        if not os.path.exists(p): bad.append(f"licence {l['id']}: not here"); continue
        b = data(p)
        if len(b) != l['bytes'] or sha(b) != l['sha256']: bad.append(f"licence {l['id']}: another checksum or size than in the list")
        if not l.get('licence') or not (l.get('made_by') or l.get('address', '').startswith('https://')): bad.append(f"licence {l['id']}: no name or no address")
        if not any(f.get('licence') == l['id'] for f in FILES + ALSO): bad.append(f"licence {l['id']}: no font uses it")
    # The icon sets: every icon belongs to a set, every set has its text or stands in the list of what is missing.
    for f in FILES:
        if f['licence'] != 'Nerd' or not os.path.exists(path(f)): continue
        have = set(cmap(tables(data(path(f))))); listed = set()
        for s in SETS:
            if s['chars'] == 'all': continue
            c = codes(s['chars']); listed |= c
            if not c & have: bad.append(f"icon set {s['name']}: the font has none of its characters")
        if have - listed: bad.append('icons that belong to no set: ' + ' '.join('%X' % c for c in sorted(have - listed)[:20]))
    for s in SETS:
        if not s['home'].startswith('https://') or not s['licence']: bad.append(f"icon set {s['name']}: no licence or address")
        if os.path.exists(here + s['text']) and (blob(data(here + s['text'])) != s['git_blob_sha1'] or len(data(here + s['text'])) != s['bytes']): bad.append(f"icon set {s['name']}: its text has another checksum or size than in the list")
        if not os.path.exists(here + s['text']) and s['text'] not in [m['file'] for m in MISS]: bad.append(f"icon set {s['name']}: its text is neither here nor in the list of what is missing")
    for s in MORE:
        if blob(data(here + s['text'])) != s['git_blob_sha1'] or len(data(here + s['text'])) != s['bytes']: bad.append(f"{s['text']}: another checksum or size than in the list")
    if data(here + LIC['Nerd']['file']) != sets.make(L, sets.get).encode(): bad.append('icon-sets.txt is old: python3 -I page/fonts/nerd-fonts/icon-sets.py')
    # Nothing lies here that the list does not know.
    known = {os.path.normpath(here + x) for x in [f['file'] for f in FILES + ALSO] + [l['file'] for l in LIC.values()] + [s['text'] for s in SETS + MORE] + [m['file'] for m in MISS]}
    for d in (here, top + 'icons/'):
        for r, _, fs in os.walk(d):
            for x in fs:
                p = os.path.join(r, x)
                if re.search(r'\.(ttf|otf|ttc|woff2?|txt|md)$|LICEN[CS]E', x, re.I) and os.path.normpath(p) not in known: bad.append(os.path.relpath(p, top) + ': not in fonts.json')
    # The page asks for its fonts and licences by these names.
    app = data(top + 'page/app.js').decode()
    for a, l in re.findall(r"part\('[^']+', '[^']*', \[([^\]]+)\], '([\w-]+)'", app):
        for i in re.findall(r"'([\w-]+)'", a):
            f = next((f for f in FILES + ALSO if f['id'] == i), None)
            if not f: bad.append(f'page/app.js asks for the font {i}, fonts.json does not have it')
            elif f['licence'] != l: bad.append(f'page/app.js takes the licence {l} for {i}, fonts.json says {f["licence"]}')

def page():
    fs = [p for p in glob.glob(top + 'dist/**/*', recursive=True) if os.path.isfile(p)]; found = {}
    if not fs: bad.append('dist/ is empty: ./build.sh'); return
    good = {f['sha256']: f['id'] for f in FILES + ALSO}; font = (b'\0\1\0\0', b'OTTO', b'ttcf', b'true', b'wOFF', b'wOF2')
    for p in fs:
        b = data(p); n = os.path.relpath(p, top)
        if b[:4] in font: found.setdefault(sha(b), n); continue
        if not p.endswith(('.html', '.js', '.css', '.txt', '.md', '.json')): continue
        t = b.decode('utf-8')
        for m in re.finditer(r'[A-Za-z0-9+/]{1000,}={0,2}', t):
            x = base64.b64decode(m[0] + '=' * (-len(m[0]) % 4))
            try: x = zlib.decompress(x)  # build.mjs packs every font before it becomes text
            except zlib.error: pass
            if x[:4] in font: found.setdefault(sha(x), n)
    for h, n in found.items():
        if h not in good: bad.append(f'{n}: a font whose checksum is not in fonts.json')
    for h, i in good.items():
        if h not in found: bad.append(f'dist/: the font {i} is not there')
    # Both pages, the one file and the one with parts, hold every licence text to the letter, also its line ends.
    one = {m[1]: m[2] for m in re.finditer(r'id="l-([\w-]+)">(".*?")</script>', data(top + 'dist/fontgraft.html').decode())}
    for l in LIC:
        web = data(top + f'dist/parts/l-{l}.js').decode() if os.path.exists(top + f'dist/parts/l-{l}.js') else ''
        if l not in one or json.loads(one[l]) != text(l): bad.append(f'dist/fontgraft.html: the licence text {l} is not there, or was changed')
        if not web.startswith(f'given("l-{l}",') or json.loads(web[len(f'given("l-{l}",'):-1]) != text(l): bad.append(f'dist/parts/l-{l}.js: the licence text is not there, or was changed')
    print(f'dist/: {len(fs)} files, {len(found)} fonts, {len(LIC)} licence texts')

def downloads():
    prog, out = top + 'engine/target/release/fontgraft', top + '.tmp/licences/'
    if not os.path.exists(prog): bad.append('engine/target/release/fontgraft is not here: cd engine && tools/h.sh cargo build --release --offline'); return
    shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
    by = lambda fam: [f for f in FILES + ALSO if f['family'] == fam and not path(f).endswith('.woff2') and os.path.exists(path(f))]
    base = by('JetBrains Mono')[:2]; icons = 'E000-F8FF,F0000-10FFFD,23FB-23FE,2B58,2665,26A1,2630'
    mixes = [(fam, by(fam), {}) for fam in dict.fromkeys(f['family'] for f in FILES)] + [('Fontgraft Icons', by('Fontgraft Icons'), {}), ('only Codicons', by('Symbols Nerd Font Mono'), {'chars': 'EA60-EC84'}), ('only Weather and Pomicons', by('Symbols Nerd Font Mono'), {'chars': 'E000-E00A,E300-E3E3'})]
    for name, fs, o in mixes:
        letters = tables(data(path(fs[0]))); fam = fs[0]['family']; used = fs if fam in ('JetBrains Mono', 'Fira Code', 'Source Code Pro') else base + fs; at = [used.index(f) + 1 for f in fs]
        r = {'fonts': [{'file': path(f), 'licence': here + LIC[f['licence']]['file']} for f in used], 'name': 'Harbour Test', 'letters': {'font': [1, 2]}, 'joined': {'from': 'none'}, 'draw': ['lines']}
        chars = o.get('chars', icons)
        if used is fs: pass
        elif 'Icon' in fam or 'Symbols' in fam: r['groups'] = [{'font': at[0], 'icons': 'mono', 'chars': chars}]
        else: r['arabic'] = {'font': at}
        if used is fs: r['letters']['font'] = at
        d = out + re.sub(r'\W+', '-', name); json.dump(r, open(d + '.json', 'w')); a = subprocess.run([prog, 'make', d + '.json', d], capture_output=True, text=True)
        if a.returncode: bad.append(f'{name}: no mix was made: {a.stdout[:300]}{a.stderr[:300]}'); continue
        want = {}
        for f in used:
            t = text(f['licence'])
            if f['licence'] == 'Nerd':
                have = set(cmap(tables(data(path(f))))) & codes(chars); no = [s for s in SETS if s['chars'] != 'all' and not codes(s['chars']) & have]
                want[t] = [s['name'] for s in no]
            else: want[t] = []
        got = {x: data(d + '/licences/' + x).decode() for x in sorted(os.listdir(d + '/licences'))}; list_ = data(d + '/WHAT-IS-INSIDE.txt').decode()
        for t, no in want.items():
            same = [x for x, g in got.items() if g == t]
            if not no and not same: bad.append(f'{name}: a licence text is missing in the download, or was changed: {t.strip().splitlines()[0][:80]}')
            if no and same: bad.append(f'{name}: {same[0]} also holds the texts of {len(no)} sets that were not used')
            if no and not same:
                part = next((g for g in got.values() if '\n==== ' in g), '')
                for s in SETS:
                    b = t[t.index(sets.head(s)):].split('\n==== ', 1)[0].strip()
                    if (b in part) == (s['name'] in no): bad.append(f"{name}: the part {s['name']} " + ('is there and was not used' if s['name'] in no else 'is missing or was changed'))
            if len(same) > 1: bad.append(f'{name}: the same licence text {len(same)} times')
        for x, g in got.items():
            if g not in want and '\n==== ' not in g: bad.append(f'{name}: {x} belongs to nothing in this mix')
            if 'licences/' + x not in list_: bad.append(f'{name}: WHAT-IS-INSIDE.txt does not name {x}')
        for f in used:
            if f['id'] not in list_: bad.append(f"{name}: WHAT-IS-INSIDE.txt does not name {f['id']}")
    print(f'downloads: {len(mixes)} mixes made and compared')

def public():
    for m in MISS:
        p = here + m['file']
        if not os.path.exists(p): bad.append(f"page/fonts/{m['file']}: missing ({m['why']}; {m['bytes']:,} bytes, {m['from']})"); continue
        if len(data(p)) != m['bytes'] or blob(data(p)) != m['git_blob_sha1']: bad.append(f"page/fonts/{m['file']}: not the file that the list names")
    if 'THE FULL TEXT IS NOT HERE YET' in text('Nerd'): bad.append('icon-sets.txt: parts without their full text')
    c = [f['id'] for f in FILES if 'changed' in f]
    if c: know.append("unpacked from web fonts, allowed because their licence does not reserve the name they carry, but not the makers' files: " + ', '.join(c))

what = sys.argv[1] if len(sys.argv) > 1 else 'files'
if what not in ('files', 'page', 'downloads', 'public'): raise SystemExit(__doc__)
globals()[what]()
for k in know: print('to know:', k)
for b in bad: print('BAD ', b)
print('fonts:', f'{len(bad)} things missing for the public' if what == 'public' and bad else f'{len(bad)} faults' if bad else 'good'); sys.exit(1 if bad else 0)
