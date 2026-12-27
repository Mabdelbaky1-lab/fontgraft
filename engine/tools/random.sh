#!/bin/bash
# random.sh DAMAGED_COUNT MIX_COUNT SEED [FONT...]    damaged fonts and random mixes. Nothing may stop, and check.py reads the kept results.
# Before a release: random.sh 60000 8000 SEED (some minutes; do it in parts). Without fonts: those of the project.
. "$(dirname "$0")/env.sh"; cd "$root/engine"; d=$1; m=$2; s=$3; shift 3; O="$T/random"; rm -rf "$O"; mkdir -p "$O"; R=target/strict/examples/random
[ $# -gt 0 ] || set -- families/fonts/*.ttf families/fonts/*.otf ../page/fonts/*/*.ttf
"$H" cargo build --offline --profile strict --example random || exit 1
[ "$m" -gt 0 ] && "$H" $R mixes "$m" "$s" "$O" 12 "$@" 2>&1 | cut -c1-400 | tail -12
[ "$d" -gt 0 ] && "$H" $R damaged "$d" "$s" "$O" 25 "$@" 2>&1 | cut -c1-500 | tail -30
"$H" python3 -I tools/check.py "$O"/mix-*.ttf > "$T/random.txt" 2>&1
echo "checker: $(grep -a -c '^ok  mix' "$T/random.txt") good, $(grep -a -c '^BAD mix' "$T/random.txt") bad"; grep -a '^BAD mix' "$T/random.txt" | head -8
