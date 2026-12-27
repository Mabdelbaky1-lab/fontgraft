#!/bin/bash
# Builds the page into dist/index.html: one file that opens from the disk, without a server and without the internet.
#   the module of the engine (engine/web/build.sh), the words (page/texts.py), then the page (page/build.mjs)
set -euo pipefail
. "$(dirname "$0")/engine/tools/env.sh"; cd "$root"
engine/web/build.sh
/usr/bin/env python3 -I page/texts.py
"$NODE" page/build.mjs
