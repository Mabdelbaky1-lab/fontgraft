#!/bin/bash
# ONLY FOR TRYING, until Rust's part for the web is installed.   build-trial.sh OUT.wasm
# This Mac's compiler makes bitcode for itself, a small tool (tools/retarget.c) turns it into WebAssembly with 64-bit memory,
# Apple's clang and the linker of the Rust toolchain do the rest. This file, tools/retarget.c, tools/base.c and web/src/bare.rs go when the switch in build.sh stands on "real".
set -euo pipefail
. "$(dirname "$0")/../tools/env.sh"; cd "$root/engine"; O="$T/trial"; mkdir -p "$O" "$T/tools"
X=room,font_is_in,ask,answer,answer_bytes,file,file_bytes,memory_is_full
TC="$(rustc --print sysroot)"; LD="$TC/lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/wasm-ld"
[ "$T/tools/retarget" -nt tools/retarget.c ] || clang -O2 tools/retarget.c -o "$T/tools/retarget" -L"$TC/lib" -lLLVM -Wl,-rpath,"$TC/lib"
rm -rf "$O/cargo/release/deps" "$O/cargo/release/.fingerprint" # else an old piece of bitcode could be taken
CARGO_TARGET_DIR="$O/cargo" RUSTFLAGS="-C no-vectorize-loops -C no-vectorize-slp -C save-temps=yes" "$H" cargo rustc --release --offline -p fontgraft-web --features bare --crate-type staticlib
bc=$(find "$O/cargo" -name "*fontgraft_web*.lto.after-restriction.bc" | head -1)
"$H" "$T/tools/retarget" "$bc" "$O/engine.o" "$X"
clang --target=wasm64-unknown-unknown -O2 -mbulk-memory -fno-builtin -nostdlib -c -o "$O/base.o" tools/base.c
"$LD" -mwasm64 --no-entry $(for e in ${X//,/ }; do echo --export=$e; done) --gc-sections -O2 --strip-all -z stack-size=1048576 -o "$1" "$O/engine.o" "$O/base.o"
rm -rf "$O/cargo/release/deps"; ls -l "$1" | awk '{print "module:", $5, "bytes, trial"}'
