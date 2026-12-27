#!/usr/bin/env python3
"""python3 -I engine/tools/fixed.py [--write]     Do the five fixed recipes still give the same bytes?
Needs engine/target/release/fontgraft. The checksums stand in engine/families/checksums.txt. When the engine changes a font on purpose: look at the
new families (families.sh), run this with --write, and say in the commit what is different. Every machine has to give the same bytes."""
import hashlib, os, shutil, subprocess, sys, tempfile
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'; prog = here + 'target/release/fontgraft' + ('.exe' if os.name == 'nt' else '')
lines = []; bad = 0; out = tempfile.mkdtemp()
for n in ('full', 'otf', 'real', 'styles', 'variable'):
    r = subprocess.run([prog, 'make', f'{here}families/{n}.json', f'{out}/{n}'], capture_output=True)
    if r.returncode: print('BAD ', n, 'was not made:', (r.stdout + r.stderr)[:300]); bad += 1; continue
    for d, _, fs in os.walk(f'{out}/{n}'):
        for f in fs:
            if f.endswith('.zip'): continue
            p = os.path.join(d, f); lines.append(hashlib.sha256(open(p, 'rb').read()).hexdigest() + '  ' + os.path.relpath(p, out).replace(os.sep, '/'))
shutil.rmtree(out); lines.sort(key=lambda l: l[66:]); path = here + 'families/checksums.txt'
if '--write' in sys.argv and not bad: open(path, 'w').write('\n'.join(lines) + '\n'); print('written:', len(lines), 'checksums'); sys.exit(0)
old = open(path).read().split('\n')[:-1] if os.path.exists(path) else []
for l in sorted(set(old) ^ set(lines), key=lambda l: l[66:]): print('BAD ', 'was' if l in old else 'now', l[:12], l[66:]); bad += 1
print('fixed recipes:', f'{bad} faults' if bad else f'good, {len(lines)} files have the same bytes'); sys.exit(1 if bad else 0)
