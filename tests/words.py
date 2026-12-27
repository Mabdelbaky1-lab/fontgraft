#!/usr/bin/env python3
"""python3 -I tests/words.py     The words of the page and of the project.
  page/texts.csv     English: joined signs, not the word of the font trade; no exclamation marks. Arabic: Arabic signs of punctuation, digits 0 to 9
  README, README.ar  say the same: as many headings, points and links, the same commands, the same programs and dates. Every link and picture is there
  everywhere         one general line about AI in each README and nowhere else, no folder of a real computer, no address of a person"""
import csv, os, re, subprocess, sys
top = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); bad = []
def read(p): return open(os.path.join(top, p), encoding='utf-8').read()

for r in csv.DictReader(open(top + '/page/texts.csv', encoding='utf-8')):
    k, en, ar = r['key'], r['en'], r['ar']; say = lambda what: bad.append(f'texts.csv {k}: {what}')
    if re.search(r'\bligature|\bsorry\b|\boops\b|\bplease\b|!', en, re.I): say('a word or sign that we do not use (English)')
    if '"' in en or '"' in ar: say('straight quotation marks; use “ ” and ” “')
    if re.search('[\u0660-\u0669\u06f0-\u06f9]', ar): say('digits other than 0 to 9 (Arabic)')
    if re.search('[\u0600-\u06ff][ ]?[,;?]', ar): say('Latin comma or question mark after an Arabic word')
    if re.search(' [،؛؟.:]', ar) or '  ' in ar or '  ' in en: say('a space too many')
    if '!' in ar or re.search('[\u0643\u0649]\u200c|\u0640', ar): say('a sign that we do not use (Arabic)')
    if en.rstrip()[-1:] in '.:?' and ar.rstrip('\u200e\u200f ')[-1:] not in '.:؟' and not ar.endswith(('fc-cache -f', 'notes.md')): say('the English is a sentence with an end, the Arabic is not')
    if k != 'top.lang' and not k.startswith('get.path') and not re.search('[\u0600-\u06ff]', ar): say('no Arabic in the Arabic text')

def parts(t):
    code = re.findall(r'```sh\n(.*?)```', t, re.S)
    return {'headings': len(re.findall(r'^#+ ', t, re.M)), 'points': len(re.findall(r'^- ', t, re.M)), 'pictures': len(re.findall(r'<img|!\[', t)),
            'commands': [re.sub(r'\s*#.*', '', l) for c in code for l in c.splitlines() if l.strip()],
            'programs': sorted({w for w in ('Windows Terminal', 'Ghostty', 'Zed', 'Alacritty', 'GNOME Terminal', 'VS Code', 'iTerm2', 'Rust', 'Node', 'Python 3', 'Chrome', 'Edge', 'Firefox', 'Safari', 'MIT', 'RECIPE.json', 'JetBrains Mono', 'Fira Code', 'Kawkab Mono', 'Nerd Fonts') if w in t}),
            'links': sorted(set(x for x in links(t) if x not in ('README.md', 'README.ar.md') and not x.startswith('docs/pictures/'))), 'numbers': sorted(set(re.findall(r'\d[\d,.]*\d', re.sub(r'<[^>]*>|```.*?```', '', t, flags=re.S))))}
def links(t): return re.findall(r'\]\(([^)\s]+)\)', t) + re.findall(r'(?:href|src|srcset)="([^"]+)"', t)
A, B = parts(read('README.md')), parts(read('README.ar.md'))
for k in A:
    if A[k] != B[k]: bad.append(f'README and README.ar have different {k}: {A[k]} and {B[k]}')
for d in ('README.md', 'README.ar.md', 'THIRD-PARTY.md', 'docs/FILM.md', 'engine/ENGINE.md'):
    for l in links(read(d)):
        if not re.match(r'https?:|#|mailto:', l) and not os.path.exists(os.path.join(top, os.path.dirname(d), l.split('#')[0])): bad.append(f'{d}: {l} is not there')
for d, line in (('README.md', 'AI tools helped in the process.'), ('README.ar.md', 'استُعين بأدوات الذكاء الاصطناعي أثناء العمل.')):
    if read(d).count(line) != 1: bad.append(f'{d}: the one line about AI is not there once')

files = subprocess.run(['git', '-C', top, 'ls-files', '-co', '--exclude-standard'], stdout=subprocess.PIPE, check=True).stdout.decode().splitlines()
folder, ai = re.compile('/' + r'Users/(?!sara\b)|/' + 'home/[a-z]|[A-Z]:' + r'\\Users', re.I), re.compile(r'\bA' + r'I\b|artificial ' + 'intelligence|الذكاء ' + 'الاصطناعي')
for f in files:
    p = os.path.join(top, f)
    if not os.path.isfile(p) or f.startswith('page/fonts/') or f == 'tests/words.py': continue
    b = open(p, 'rb').read()
    if b'\0' in b[:4000]: continue
    t = b.decode('utf-8', 'replace')
    if folder.search(t): bad.append(f'{f}: names a folder of a real computer: {folder.search(t).group()}')
    n = len(ai.findall(t))
    if n and (f not in ('README.md', 'README.ar.md') or n > 1): bad.append(f'{f}: says something about AI outside the one line')
for b in bad: print('BAD ', b)
print('words:', f'{len(bad)} faults' if bad else 'good'); sys.exit(1 if bad else 0)
