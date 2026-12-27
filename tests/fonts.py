#!/usr/bin/env python3
"""python3 -I tests/fonts.py          every font has the checksum of page/fonts/fonts.json, and its licence text is there
python3 -I tests/fonts.py public   what is still missing before anything may go public. Red on purpose until then."""
import hashlib, json, os, re, sys
top = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'; here = top + 'page/fonts/'
L = json.load(open(here + 'fonts.json', encoding='utf-8')); bad = []
def data(p): return open(p, 'rb').read()
def blob(b): return hashlib.sha1(b'blob %d\0' % len(b) + b).hexdigest()  # the checksum that Git and the GitHub interface use
if sys.argv[1:] == ['public']:
    for f in L['files']:
        if 'stand_in' in f: bad.append(f"{f['id']}: only a stand-in is here. Its maker reserves the name, so the page needs the original file")
    for m in L['missing']:
        p = here + m['file']
        if not os.path.exists(p): bad.append(f"page/fonts/{m['file']}: missing ({m['why']}, {m['bytes']:,} bytes, {m['from']})"); continue
        b = data(p)
        if len(b) != m['bytes'] or 'git_blob_sha1' in m and blob(b) != m['git_blob_sha1']: bad.append(f"page/fonts/{m['file']}: not the file that the list names")
    if not re.search(r'^MODULE=real$', open(top + 'engine/web/build.sh').read(), re.M): bad.append("engine/web/build.sh: the module still has 64-bit memory (MODULE=trial). Older browsers cannot run it")
    changed = [f['id'] for f in L['files'] if not f['original'] and 'stand_in' not in f]
    if changed: print('to know: unpacked from web fonts, allowed because no name of theirs is reserved, but not the makers\' files:', ', '.join(changed))
else:
    names = {f['id'] for f in L['files']}
    if len(names) != len(L['files']): bad.append('an id stands there twice')
    for f in L['files']:
        p = here + f['file'] if 'file' in f else top + 'stand-in/' + f['stand_in']
        if not os.path.exists(p): bad.append(f"{f['id']}: the file is not here"); continue
        if hashlib.sha256(data(p)).hexdigest() != f['sha256'] or len(data(p)) != f['bytes']: bad.append(f"{f['id']}: another checksum or size")
        if 'file' in f and not any(l['file'].split('/')[0] == f['file'].split('/')[0] for l in L['licences']): bad.append(f"{f['id']}: no licence text beside it")
    for l in L['licences']:
        if not os.path.exists(here + l['file']) or len(data(here + l['file'])) < 500: bad.append(f"licence {l['id']}: not here")
    listed = {f['file'] for f in L['files'] if 'file' in f}
    for d, _, fs in os.walk(here):
        for n in fs:
            r = os.path.relpath(d + '/' + n, here)
            if n.endswith(('.ttf', '.otf')) and r not in listed and r not in {m['file'] for m in L['missing']}: bad.append(f'{r}: not in fonts.json')
for b in bad: print('BAD ', b)
print('fonts:', f'{len(bad)} things missing for the public' if sys.argv[1:] and bad else f'{len(bad)} faults' if bad else 'good'); sys.exit(1 if bad else 0)
