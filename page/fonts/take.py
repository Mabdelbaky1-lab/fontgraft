#!/usr/bin/env python3
"""python3 -I page/fonts/take.py FOLDER      takes the files of the list "missing" out of FOLDER and puts them in their places.
A file is known by its Git checksum, never by its name. A font that "replaces" a stand-in gets the place of the stand-in in "files", and the
text of the icon sets is made anew. What was put in its place leaves the list "missing". Can be run again when more files are there."""
import hashlib, importlib, json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__)) + '/'; sys.path.insert(0, here + 'nerd-fonts'); sys.dont_write_bytecode = True
if len(sys.argv) != 2 or not os.path.isdir(sys.argv[1]): raise SystemExit(__doc__)
lines = open(here + 'fonts.json', encoding='utf-8').read().split('\n'); L = json.loads('\n'.join(lines))
found = {}
for d, _, fs in os.walk(sys.argv[1]):
    for f in fs:
        p = os.path.join(d, f)
        if os.path.getsize(p) < 3e6: b = open(p, 'rb').read(); found[hashlib.sha1(b'blob %d\0' % len(b) + b).hexdigest()] = b
row = lambda start: next(i for i, l in enumerate(lines) if l.startswith(start))
def put(i, x): lines[i] = '    ' + json.dumps(x, ensure_ascii=False) + (',' if lines[i].endswith(',') else '')
for m in L['missing']:
    b = found.get(m['git_blob_sha1'])
    if b is None: print('not there:', m['file']); continue
    if len(b) != m['bytes']: raise SystemExit(m['file'] + ': the checksum fits and the size does not. Look at the list')
    os.makedirs(os.path.dirname(here + m['file']), exist_ok=True); open(here + m['file'], 'wb').write(b); print('put in its place:', m['file'])
    name = os.path.basename(m['file']); same = os.path.dirname(m['file']); sums = {'bytes': len(b), 'sha256': hashlib.sha256(b).hexdigest()}
    if name.endswith('.ttf'):
        like = next(f for f in L['files'] if f['id'] == m.get('replaces')) if m.get('replaces') else next(f for f in L['files'] if m['from'].startswith(f['address'].rsplit('/', 1)[0]))
        new = {'id': name[:-4], 'family': like['family'], 'file': m['file'], 'original': True, 'licence': like['licence'], 'home': like['home'], 'address': m['from'], **sums}
        if m.get('replaces'): put(row(f'    {{"id": "{m["replaces"]}",'), new)
        else:  # a style that had no stand-in: behind the last font of its family
            i = max(i for i, l in enumerate(lines) if l.startswith('    {"id": ') and f'"family": "{like["family"]}"' in l); lines.insert(i + 1, lines[i]); put(i + 1, new); lines[i] = lines[i].rstrip(',') + ','
    elif same != 'nerd-fonts/licences':  # the licence of a font: it takes the place of the text that was here
        l = next(l for l in L['licences'] if os.path.dirname(l['file']) == same); os.remove(here + l['file'])
        put(row(f'    {{"id": "{l["id"]}", "file": '), {'id': l['id'], 'file': m['file'], 'licence': l['licence'], 'address': m['from'], **sums})
    i = row(f'    {{"file": "{m["file"]}",')
    if not lines[i].endswith(','): lines[i - 1] = lines[i - 1].rstrip(',')
    del lines[i]
out = '\n'.join(lines); json.loads(out); open(here + 'fonts.json', 'w', encoding='utf-8').write(out)
sets = importlib.import_module('icon-sets'); print('icon sets without their text:', sets.write().count('THE FULL TEXT IS NOT HERE YET'))
print('Now: python3 -I page/fonts/check.py, and change the names in page/app.js that it finds. THIRD-PARTY.md names the licence files too.')
