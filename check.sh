#!/bin/bash
# All checks:   ./check.sh          One of them:   ./check.sh fonts|words|rust|families|page|hands|safari|public          One part of the page:   ./check.sh page rights
#   fonts     every font has its checksum, its licence text and its address
#   words     the texts of the page in both languages, the README in both languages, all links
#   rust      the tests of the engine: the licence reader first
#   families  finished families: an own checker, CoreText glyph by glyph, page and command line give the same bytes (CoreText only on a Mac). A small download with every font of the page holds exactly the licence texts of its parts
#   page      builds the page and uses it in Chrome like a person   (parts: first names files rights back sends download phone looks steps disk slider)
#   hands     the page with the keyboard alone, and what a screen reader hears
#   safari    the page in the engine of this Mac's Safari (only on a Mac): both languages, computer and phone, one mix and one dropped font. Chrome has to give the same bytes
#   public    what is still missing before anything may go public. Red on purpose until then
# Ends with 0: all good.  1: something is broken.  3: all good, only "public" is still red.
# On GitHub the same checks run in Firefox, WebKit, Chromium and Edge too: .github/workflows/check-and-publish.yml, tests/browser.mjs
set -uo pipefail
. "$(dirname "$0")/engine/tools/env.sh"; cd "$root"; mkdir -p .tmp
fonts() { python3 -I page/fonts/check.py; }
words() { python3 -I page/texts.py && python3 -I tests/words.py; }
rust() { (cd engine && "$H" cargo test --offline); }
families() { engine/tools/families.sh && python3 -I page/fonts/check.py downloads; }
page() { ./build.sh && python3 -I page/fonts/check.py page && python3 -I tests/files.py && "$H" "$NODE" tests/page.mjs "$@"; }
hands() { [ -d dist ] || ./build.sh || return 1; "$H" "$NODE" tests/hands.mjs "$@"; }
safari() {
  [ "$(uname)" = Darwin ] || { echo "only on a Mac"; return 0; }
  mkdir -p "$T/tools"; [ "$T/tools/webkit" -nt tests/webkit.swift ] || "$H" swiftc -O tests/webkit.swift -o "$T/tools/webkit" || return 1
  [ -f .tmp/files/Halberd-1.0.zip ] || python3 -I tests/files.py; [ -f dist/fontgraft.html ] || ./build.sh || return 1
  "$H" "$T/tools/webkit" dist/fontgraft.html .tmp/safari > .tmp/safari.txt; cat .tmp/safari.txt
  for x in '^ready: 1 ' '"fault":""' '"closed":false' '^joined signs drawn: \(true\|1\)' '^joined on the Arabic page: true' '^send: refused' '^link: fira,slash,plex,false jb,dot,none,true 1.32' '^own mix again: fira,slash,plex,false $' '^own .zip: Halberd Mono ' '^mix.zip: Orchard Mono is ready | [1-9]' '^dropped.zip: Orchard Mono is ready | [1-9]'; do grep -q "$x" .tmp/safari.txt || { echo "BAD  $x"; return 1; }; done
  # less than 0: this Mac always shows a scroll bar beside the page. More than 0 would be something that hangs over the edge.
  [ "$(grep -c '^start .*: 1 | .* | sideways \(0\|-[0-9]*\) | fault  | ' .tmp/safari.txt)" = 4 ] || { echo "BAD  one of the four start pages"; return 1; }
  BROWSER=chrome "$H" "$NODE" tests/same-zip.mjs .tmp/safari
}
public() { python3 -I page/fonts/check.py public; }
if [ $# -gt 0 ]; then "$@"; exit $?; fi
broken=0; say=""
for c in fonts words rust families page hands safari; do echo "=== $c"; if "$c"; then say="$say$c good, "; else say="$say$c BROKEN, "; broken=1; fi; done
echo "=== public"; if public; then say="${say}ready for the public"; open=0; else say="${say}NOT ready for the public"; open=3; fi
echo "=== $say"; [ $broken = 0 ] && exit $open; exit 1
