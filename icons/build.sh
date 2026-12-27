#!/bin/bash
# Our own icons: drawings.js (24 x 24, strokes and fills) -> fontgraft-icons.ttf. Only needed when a drawing changes, only on a Mac.
. "$(dirname "$0")/../engine/tools/env.sh"; cd "$root/icons"; mkdir -p "$T/tools"
[ "$T/tools/outline" -nt outline.swift ] || "$H" swiftc -O outline.swift -o "$T/tools/outline" || exit 1
"$NODE" paths.mjs > "$T/tools/paths.json" && "$T/tools/outline" "$T/tools/paths.json" 2.2 > "$T/tools/outlines.json" && python3 -I font.py "$T/tools/outlines.json" fontgraft-icons.ttf
