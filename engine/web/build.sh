#!/bin/bash
# Makes the module of the engine for the page: engine/target/web/engine.js (the module, the worker and startEngine in one script).
# Nothing is done when no source is newer.
#
# THE ONE SWITCH.  real: 32-bit memory, for every browser of today, needs "rustup target add wasm32-unknown-unknown" once.
#                  trial: 64-bit memory, made by a detour (build-trial.sh, only on a Mac), for new browsers only, NOT for the public.
MODULE=trial
set -euo pipefail
. "$(dirname "$0")/../tools/env.sh"; cd "$root/engine"; out="$T/web"; mkdir -p "$out"
if [ -f "$out/engine.js" ] && [ "$(cat "$out/kind" 2>/dev/null)" = "$MODULE" ] && [ -z "$(find core/src web cli/../Cargo.toml Cargo.lock core/Cargo.toml tools/base.c tools/retarget.c -type f -newer "$out/engine.js" | head -1)" ]; then echo "module: nothing new ($MODULE)"; exit 0; fi
rm -f "$out/kind"
case $MODULE in
  real) "$H" cargo build --release --offline --target wasm32-unknown-unknown -p fontgraft-web; cp "$T/wasm32-unknown-unknown/release/fontgraft_web.wasm" "$out/engine.wasm" ;;
  trial) web/build-trial.sh "$out/engine.wasm"
    if rustup target list --installed 2>/dev/null | grep -q wasm32-unknown-unknown; then echo "NOTE: Rust's part for the web is installed. Set MODULE=real in engine/web/build.sh."; fi ;;
esac
"$NODE" web/bundle.mjs "$out/engine.wasm" "$out/engine.js"; echo "$MODULE" > "$out/kind"
