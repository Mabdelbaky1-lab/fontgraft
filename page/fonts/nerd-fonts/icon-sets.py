#!/usr/bin/env python3
"""python3 -I page/fonts/nerd-fonts/icon-sets.py      makes icon-sets.txt: the licence text of Symbols Nerd Font Mono, one part for each icon set.
A part begins with a line that also a program can read:   ==== Codicons 0.0.45 ==== EA60-EC84 ====
So the engine can leave out the parts of sets that a mix does not use. "all" belongs to every mix. Text before the first part belongs to every mix too."""
import hashlib, json, os, re
here = os.path.dirname(os.path.abspath(__file__)) + "/"; fonts = os.path.dirname(here[:-1]) + "/"
START = 'The icons come from several sets. Each part below belongs to one of them: who made it, under which licence, and the full text.\nMany icons show marks of companies. The licences cover the drawings, not the marks.\n'
def head(s): return f"==== {s['name']} {s['version']} ==== {s['chars']} ===="
def words(b): return b.decode('utf-8-sig').replace('\r\n', '\n').strip('\n')
def make(L, get):
    """get(path) -> bytes, or None when the file is not here"""
    out = START
    for s in L['icon_sets']:
        t = get(s['text'])
        out += f"\n{head(s)}\n" + (f"Made by: {s['owner']}\n" if s['owner'] else '') + f"Licence: {s['licence']}" + ''.join(f', with Reserved Font Name "{r}"' for r in s.get('reserved', [])) + f"\nFrom: {s['home']}\nChanged: size and position of the icons.\n\n"
        out += words(t) + '\n' if t is not None else f"THE FULL TEXT IS NOT HERE YET ({s['text'].split('/')[-1]}). Do not pass a font with these icons on before it is.\n"
        if 'also' in s: out += '\n' + words(get(s['also']['text'])) + '\n'  # the makers only give the address of this licence, and it wants its full text to go along
    return out
def get(p): return open(fonts + p, 'rb').read() if os.path.exists(fonts + p) else None
def write():
    """Writes the text, and its size and checksum into fonts.json."""
    old = open(fonts + 'fonts.json', encoding='utf-8').read(); b = make(json.loads(old), get).encode(); open(here + 'icon-sets.txt', 'wb').write(b)
    new, n = re.subn(r'(\{"id": "Nerd", .*"bytes": )\d+(, "sha256": ")[0-9a-f]*', lambda m: f'{m[1]}{len(b)}{m[2]}{hashlib.sha256(b).hexdigest()}', old)
    if n != 1: raise SystemExit('the line of the licence "Nerd" in fonts.json was not found')
    open(fonts + 'fonts.json', 'w', encoding='utf-8').write(new); return b.decode()
if __name__ == '__main__':
    t = write(); print('icon-sets.txt:', t.count('\n==== '), 'parts,', t.count('THE FULL TEXT IS NOT HERE YET'), 'without their text')
