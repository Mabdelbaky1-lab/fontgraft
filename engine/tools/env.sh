# Read by the other scripts: where Rust and Node are. A file local.sh in the project (not in Git) can set PATH, NODE and HEAVY for one computer.
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"; export PATH="$PATH:$HOME/.cargo/bin" LC_ALL=en_US.UTF-8
[ -f "$root/local.sh" ] && . "$root/local.sh"
NODE="${NODE:-node}"; H="$root/engine/tools/h.sh"; T="$root/engine/target"
# tool NAME: makes one of the small helpers in engine/tools when it is missing or older than its source
tool() {
  local out="$T/tools/$1" src="$root/engine/tools/$1.${2:-swift}"; mkdir -p "$T/tools"
  [ "$out" -nt "$src" ] || "$H" swiftc -O "$src" -o "$out" || exit 1
}
