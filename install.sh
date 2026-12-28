#!/usr/bin/env bash
set -euo pipefail

REPO_URL="https://github.com/vinh-not-real/dotCub-CubeScript-.git"
INSTALL_DIR="$HOME/.local/share/dotcub"
BIN_NAME="dotcub"

if [ -n "${PREFIX:-}" ] && [ -d "$PREFIX/bin" ]; then
    # Termux (Android)
    DEST_BIN="$PREFIX/bin/$BIN_NAME"
elif [ "$(id -u)" -eq 0 ] && [ -d "/usr/local/bin" ]; then
    # Linux / macOS chạy bằng root
    DEST_BIN="/usr/local/bin/$BIN_NAME"
else
    # Linux / macOS user thường
    mkdir -p "$HOME/.local/bin"
    DEST_BIN="$HOME/.local/bin/$BIN_NAME"
fi

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    echo "Error: cargo/rustc not found. Run: pkg install -y rust" >&2
    exit 1
fi

if ! command -v git >/dev/null 2>&1; then
    echo "Error: git not found. Run: pkg install -y git" >&2
    exit 1
fi

mkdir -p "$(dirname "$INSTALL_DIR")"

if [ -d "$INSTALL_DIR/.git" ]; then
    echo "Updating dotcub..."
    git -C "$INSTALL_DIR" pull --ff-only
else
    echo "Cloning dotcub..."
    git clone --depth 1 "$REPO_URL" "$INSTALL_DIR"
fi

echo "Building $BIN_NAME (release)..."
cargo build --release --manifest-path "$INSTALL_DIR/Cargo.toml"

SRC_BIN="$INSTALL_DIR/target/release/$BIN_NAME"
ln -sf "$SRC_BIN" "$DEST_BIN"

echo "Installed to $DEST_BIN"
echo "Run now: $BIN_NAME <path/to/file.cub>"
