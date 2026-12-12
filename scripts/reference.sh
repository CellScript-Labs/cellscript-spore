#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
cd .deps/spore
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export TARGET_CC=clang TARGET_AR=llvm-ar CFLAGS_riscv64imac_unknown_none_elf='-Wno-unknown-warning-option -Wno-unused-command-line-argument --target=riscv64-unknown-none-elf -march=rv64imac -mabi=lp64'
unset CARGO_TARGET_DIR
mkdir -p build/release
for name in spore_extension_lua cluster cluster_proxy cluster_agent spore; do
  cargo +1.74.0 build --locked --release --target riscv64imac-unknown-none-elf -p "$name" || exit 1
  cp "target/riscv64imac-unknown-none-elf/release/$name" build/release/
  sha256sum "build/release/$name"
done
mkdir -p "$root/target"
cp build/release/spore "$root/target/upstream.elf"
