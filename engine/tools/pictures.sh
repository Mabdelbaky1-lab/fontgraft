#!/bin/bash
# Pictures of a finished family, drawn by CoreText:   pictures.sh FOLDER NAME OUT      (engine/target/families/full PalmMono /some/where/full)
. "$(dirname "$0")/env.sh"; tool draw; d="$T/tools"
L4="$(python3 -c 'print("\u250c\u2500\u252c\u2500\u2510\u2554\u2550\u2566\u2557\u256d\u2500\u256e \u2588\u2593\u2592\u2591 \u2840\u28e4\u28f6\u28ff \ue0b0\ue0b2\ue0b4\ue0b6\ue0b1 \uf001\uf002\uf015 \ue0a0\ue0a2")')"
L5="$(python3 -c 'print("\u251c\u2500\u253c\u2500\u2524\u2560\u2550\u256c\u2563\u2570\u2500\u256f \u2502\u2551\u2503")')"
for s in Regular Bold Italic BoldItalic; do "$d/draw" "$1/$2-$s.ttf" "$3-$s.png" 44 '0123 abcg if (a != b) => c == d === ===> || &&' 'rtl:مرحبا بالعالم سلام لا إله الأحد ٠١٢٣' 'rtl:الكتابُ مُفيدٌ جِدًّا، شمس ضوء صباح ههه' "$L4" "$L5"; done
