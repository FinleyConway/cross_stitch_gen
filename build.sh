#!/usr/bin/env bash
set -euo pipefail

# project files to copy the build directory
EXTRA_FILES=(dmc_threads, readme.md)

# handle program args
usage() { echo "Usage: $0 <release|debug> <mac|linux|windows> <bin-name>" >&2; exit 1; }
[[ $# -eq 3 ]] || usage
MODE=$1
PLATFORM=$2
BIN_NAME=$3

# get the build type
case "$MODE" in
    release) FLAGS=(--release) ;;
    debug)   FLAGS=() ;;
    *)       usage ;;
esac

# build from the directory of this script
cd "$(dirname "${BASH_SOURCE[0]}")"

# get the compiler toolchain for the platform target
case "$PLATFORM" in
    mac)     TARGET=aarch64-apple-darwin;     EXT= ;;
    linux)   TARGET=x86_64-unknown-linux-gnu; EXT= ;;
    windows) TARGET=x86_64-pc-windows-gnu;   EXT=.exe ;;
    *)       usage ;;
esac

cargo build ${FLAGS[@]+"${FLAGS[@]}"} --target "$TARGET" --target-dir target --bin "$BIN_NAME"

BUILD_DIR="target/$TARGET/$MODE"
OUT="out/$PLATFORM/$MODE"
rm -rf "$OUT" # start clean so stale files aren't there

mkdir -p "$OUT"
mkdir -p "$OUT/in_images"
cp "target/$TARGET/$MODE/$BIN_NAME$EXT" "$OUT/"

for item in "${EXTRA_FILES[@]}"; do
    if [[ -e $item ]]; then
        cp -R "$item" "$OUT/"
    else
        echo "warning: '$item' not found, skipping" >&2
    fi
done

echo "Done: $OUT"
