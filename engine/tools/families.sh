#!/bin/bash
# Finished families and three judges:   families.sh [RECIPE.json ...]      (all recipes of engine/families and tests/real when none is named)
#   check.py, written apart from the engine: every table, checksum, box, rule, width, name. An italic from another font may have fewer characters: that is said, not a fault
#   CoreText (only on a Mac): width, corners and area of every glyph
#   same.js: the module of the page makes the same files as the command line, byte for byte
# Then fixed.py: the five recipes of engine/families still give the bytes of families/checksums.txt. And try.mjs: size, times and 1,000 damaged fonts in the module
. "$(dirname "$0")/env.sh"; cd "$root/engine"; O="$T/families"; mkdir -p "$O"; bad=0
if [ $# -gt 0 ]; then L=("$@"); else L=(families/*.json ../tests/real/*.json); fi
"$H" cargo build --release --offline --examples || exit 1; "$H" cargo build --release --offline || exit 1; web/build.sh || exit 1
made=(); mac=; [ "$(uname)" = Darwin ] && { tool coretext; mac=1; }
for r in "${L[@]}"; do
  n=$(basename "$r" .json); rm -rf "$O/$n"; echo "== $n"
  target/release/fontgraft make "$r" "$O/$n" > "$O/$n.txt" || { echo "BAD  $n was not made: $(head -c 400 "$O/$n.txt")"; bad=1; continue; }; made+=("$r")
  "$H" python3 -I tools/check.py "$O/$n"/*.ttf > "$O/$n.check.txt"; sed 's/^BAD family characters differ between styles$/note: the italic has fewer characters than the upright/' "$O/$n.check.txt" | cut -c1-110
  grep '^BAD' "$O/$n.check.txt" | grep -qv '^BAD family characters differ between styles$' && bad=1
  [ -n "$mac" ] && for f in "$O/$n"/*.ttf; do target/release/examples/dump "$f" 0 > "$O/n.txt" && a=$("$T/tools/coretext" "$f" 0 "$O/n.txt"); case "$a" in ok*) echo "ok  CoreText $(basename "$f")";; *) echo "BAD CoreText $(basename "$f") ${a:0:300}"; bad=1;; esac; done
done; rm -f "$O/n.txt"
"$NODE" web/same.js target/web/engine.wasm "$O" "${made[@]}" || bad=1
[ $# -gt 0 ] || python3 -I tools/fixed.py || bad=1
[ $# -gt 0 ] || "$H" "$NODE" web/try.mjs 1000 || bad=1
exit $bad
