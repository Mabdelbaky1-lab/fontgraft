#!/bin/bash
# Makes the module of the engine for the page: engine/target/web/engine.wasm, and engine.js (the module, the worker and startEngine in one script).
# 32-bit memory, for every browser of today. Needs once: rustup target add wasm32-unknown-unknown.   Nothing is done when no source is newer.
set -euo pipefail
. "$(dirname "$0")/../tools/env.sh"; cd "$root/engine"; out="$T/web"; mkdir -p "$out"
if [ -f "$out/engine.js" ] && [ -z "$(find core/src core/Cargo.toml web Cargo.toml Cargo.lock -type f -newer "$out/engine.js" | head -1)" ]; then echo "module: nothing new"; exit 0; fi
"$H" cargo build --release --offline --target wasm32-unknown-unknown -p fontgraft-web; cp "$T/wasm32-unknown-unknown/release/fontgraft_web.wasm" "$out/engine.wasm"
"$NODE" web/bundle.mjs "$out/engine.wasm" "$out/engine.js"
