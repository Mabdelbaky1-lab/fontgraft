#!/bin/bash
# All checks:   ./check.sh          One of them:   ./check.sh fonts|rust|families|page|safari|public          One part of the page:   ./check.sh page rights
#   fonts     every font has its checksum and its licence text
#   rust      the tests of the engine: the licence reader first
#   families  finished families: an own checker, CoreText glyph by glyph, page and command line give the same bytes (only on a Mac)
#   page      builds the page and uses it in Chrome like a person   (parts: first names files rights sends download phone slider)
#   safari    the page in the engine of this Mac's Safari (only on a Mac)
#   public    what is still missing before anything may go public. Red on purpose until then
# Ends with 0: all good.  1: something is broken.  3: all good, only "public" is still red.
set -uo pipefail
. "$(dirname "$0")/engine/tools/env.sh"; cd "$root"; mkdir -p .tmp
fonts() { python3 -I tests/fonts.py; }
rust() { (cd engine && "$H" cargo test --offline); }
families() { engine/tools/families.sh; }
page() { ./build.sh && python3 -I tests/files.py && "$H" "$NODE" tests/page.mjs "$@"; }
safari() {
  [ "$(uname)" = Darwin ] || { echo "only on a Mac"; return 0; }
  mkdir -p "$T/tools"; [ "$T/tools/webkit" -nt tests/webkit.swift ] || "$H" swiftc -O tests/webkit.swift -o "$T/tools/webkit" || return 1
  [ -f .tmp/files/Halberd-1.0.zip ] || python3 -I tests/files.py; [ -f dist/index.html ] || ./build.sh || return 1
  "$H" "$T/tools/webkit" dist/index.html .tmp/safari.png > .tmp/safari.txt; cat .tmp/safari.txt
  for x in '^ready: 1 ' '"fault":""' '"closed":false' '^joined signs drawn: \(true\|1\)' '^send: refused' '^own .zip: Halberd Mono ' '| download: [1-9]'; do grep -q "$x" .tmp/safari.txt || { echo "BAD  $x"; return 1; }; done
}
public() { python3 -I tests/fonts.py public; }
if [ $# -gt 0 ]; then "$@"; exit $?; fi
broken=0; say=""
for c in fonts rust families page safari; do echo "=== $c"; if "$c"; then say="$say$c good, "; else say="$say$c BROKEN, "; broken=1; fi; done
echo "=== public"; if public; then say="${say}ready for the public"; open=0; else say="${say}NOT ready for the public"; open=3; fi
echo "=== $say"; [ $broken = 0 ] && exit $open; exit 1
