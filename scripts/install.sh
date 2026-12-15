#!/bin/sh
# Install tsurugi: build from source (default), or copy a prebuilt binary you point at.
#
#   ./scripts/install.sh                        build --release -p tsurugi, install to ~/.local/bin
#   ./scripts/install.sh --dir DIR              install into DIR instead of ~/.local/bin
#   ./scripts/install.sh --no-modify-path       do not touch shell startup files
#   TSURUGI_BIN=/path/to/tsurugi ./scripts/install.sh   copy this binary instead of building
#   TSURUGI_TARBALL=/path/to/tsurugi-*.tar.gz ./scripts/install.sh  extract the tsurugi binary from it
set -eu

dir="${TSURUGI_INSTALL_DIR:-$HOME/.local/bin}"
no_modify_path=0
while [ $# -gt 0 ]; do
  case "$1" in
    --dir) dir="$2"; shift 2 ;;
    --no-modify-path) no_modify_path=1; shift ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

root="$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)"
tmp=""
cleanup() { [ -n "$tmp" ] && rm -rf "$tmp"; }
trap cleanup EXIT INT TERM

if [ -n "${TSURUGI_BIN:-}" ]; then
  bin="$TSURUGI_BIN"
elif [ -n "${TSURUGI_TARBALL:-}" ]; then
  tmp="$(mktemp -d)"
  tar -xzf "$TSURUGI_TARBALL" -C "$tmp"
  bin="$(find "$tmp" -type f -name tsurugi | head -n 1)"
  [ -n "$bin" ] || { echo "no tsurugi binary inside $TSURUGI_TARBALL" >&2; exit 1; }
else
  command -v cargo >/dev/null 2>&1 || { echo "cargo not found: install Rust 1.88+ from https://rustup.rs" >&2; exit 1; }
  (cd "$root" && cargo build --release -p tsurugi)
  bin="$root/target/release/tsurugi"
fi

mkdir -p "$dir"
cp "$bin" "$dir/tsurugi"
chmod +x "$dir/tsurugi"

case ":$PATH:" in
  *":$dir:"*) ;;
  *)
    if [ "$no_modify_path" -eq 0 ]; then
      for rc in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
        if [ -f "$rc" ] && ! grep -qF "$dir" "$rc" 2>/dev/null; then
          printf '\nexport PATH="%s:$PATH" # tsurugi\n' "$dir" >> "$rc"
          echo "added $dir to PATH in $rc"
        fi
      done
    fi
    ;;
esac

echo "installed: $dir/tsurugi"
"$dir/tsurugi" --version
