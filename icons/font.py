"""outlines.json -> fontgraft-icons.ttf.  Own drawings, MIT."""
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here + '/../engine/tools')
from sfnt import build
box = [(80, 0, 1), (80, 700, 1), (520, 700, 1), (520, 0, 1)]
glyphs, adv, cm = [[box]], [1000], {}
def area(l): return sum(l[i-1][0]*l[i][1]-l[i][0]*l[i-1][1] for i in range(len(l)))
for i in json.load(open(sys.argv[1])):
    lines = []
    for l in i['lines']:
        p = [(round(x*1000/24), round(800-y*1000/24), int(on)) for x, y, on in l]
        q = [v for k, v in enumerate(p) if v != p[k-1]]
        if len(q) > 2: lines.append(q)
    # the outer line runs clockwise, holes the other way: the largest line of a drawing is always an outer one
    if lines and area(max(lines, key=lambda l: abs(area(l)))) > 0: lines = [l[::-1] for l in lines]
    cm[int(i['code'], 16)] = len(glyphs); glyphs.append(lines); adv.append(1000)
MIT = open(here + '/LICENSE.txt').read()
names = {0: 'Copyright 2026 The Fontgraft project', 1: 'Fontgraft Icons', 2: 'Regular', 3: '1.0;FontgraftIcons', 4: 'Fontgraft Icons', 5: 'Version 1.0', 6: 'FontgraftIcons', 13: 'MIT License. ' + ' '.join(MIT.split('\n\n')[2].split())}
open(sys.argv[2], 'wb').write(build(1000, glyphs, adv, cm, names, asc=.95, desc=.25)); print(len(cm), 'icons')
