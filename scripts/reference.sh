#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/zig.sh
cd .deps/spore
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export TARGET_CC="$root/scripts/riscv-clang" TARGET_AR=llvm-ar
export CARGO_TARGET_DIR="$PWD/target/reference-zig-0.14.1"
mkdir -p build/release
for name in spore_extension_lua cluster cluster_proxy cluster_agent spore; do
  cargo +1.74.0 build --locked --release --target riscv64imac-unknown-none-elf -p "$name" || exit 1
  cp "$CARGO_TARGET_DIR/riscv64imac-unknown-none-elf/release/$name" build/release/
  sha256sum "build/release/$name"
done
sha256sum -c "$root/scripts/upstream.sha256"
mkdir -p "$root/target"
cp build/release/spore "$root/target/upstream.elf"
"$root/scripts/lua.sh"
