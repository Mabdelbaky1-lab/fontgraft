#!/usr/bin/python3 -I
"""texts.csv -> texts.js. Stops when a text is missing, when a {hole} differs between the languages, or when a key is there twice.
Also lists the keys that the page uses but the table does not have, and the other way round."""
import csv, json, re, sys, pathlib
here = pathlib.Path(__file__).resolve().parent
rows = list(csv.DictReader(open(here/'texts.csv', encoding='utf-8')))
bad, seen = [], {}
for r in rows:
    k = r['key']
    if k in seen: bad.append(f'{k}: twice')
    if None in r or None in r.values(): bad.append(f'{k}: wrong number of columns'); continue
    seen[k] = r
    if not r['en'].strip() or not r['ar'].strip() or not r['where'].strip(): bad.append(f'{k}: empty')
    if sorted(re.findall(r'\{\w+\}', r['en'])) != sorted(re.findall(r'\{\w+\}', r['ar'])): bad.append(f'{k}: holes differ')
page = (here/'index.html').read_text() + (here/'app.js').read_text() if (here/'app.js').exists() else ''
used = set(re.findall(r'data-t(?:-\w+)?="([\w.]+)"', page)) | set(re.findall(r"\bt\('([\w.]+)'", page))
dyn = set(re.findall(r"t\('([\w.]+\.)'\s*\+", page))
bad += [f'{k}: used, not in the table' for k in sorted(used - set(seen)) if not k.endswith('.')]
for k in seen:
    if page and k not in used and f"'{k}'" not in page and not any(k.startswith(d) for d in dyn): print('not used on the page:', k)
if bad: sys.exit('\n'.join(bad))
out = {l: {k: r[l] for k, r in seen.items()} for l in ('en', 'ar')}
(here/'texts.js').write_text('// made by page/texts.py from texts.csv: change the table, not this file\nconst TEXTS = ' + json.dumps(out, ensure_ascii=False, indent=0) + ';\n', encoding='utf-8')
print(len(seen), 'texts in two languages')
