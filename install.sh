#!/usr/bin/env bash
set -euo pipefail

REPO_URL="https://github.com/vinh-not-real/dotCub-CubeScript-.git"
INSTALL_DIR="$HOME/.local/share/dotcub"
BIN_NAME="dotcub"
DEST_BIN="/usr/local/bin/$BIN_NAME"

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    echo "Error: cargo/rustc not found. Install Rust first (https://rustup.rs)." >&2
    exit 1
fi

if ! command -v git >/dev/null 2>&1; then
    echo "Error: git not found." >&2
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

if [ "$(id -u)" -eq 0 ]; then
    ln -sf "$SRC_BIN" "$DEST_BIN"
    echo "Installed to $DEST_BIN"
else
    mkdir -p "$HOME/.local/bin"
    ln -sf "$SRC_BIN" "$HOME/.local/bin/$BIN_NAME"
    echo "Installed to $HOME/.local/bin/$BIN_NAME"
    echo "Make sure $HOME/.local/bin is in your PATH."
fi
