#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the compiler checkout containing compiler.rev}")
sdk=$(realpath "${2:?provide the CKB SDK checkout containing research/mixed-bundle/sdk.rev}")
: "${CELLC:?use the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
(cd "$lab" && sha256sum --check receipts.sha256)
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/coordinate-sdk.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
git apply --unidiff-zero --whitespace=error-all "$lab/sdk.patch"
cp "$lab/compiler.rev" research/mixed-bundle/
cp "$lab/mixed.json" research/mixed-bundle/
cp "$lab/entries.json" research/authoring-v16/
research/mixed-bundle/prepare.sh "$compiler" "$sdk"
export SDK_CLI="$CELLC" ARTIFACT_DIR="$stage/target/compiled"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/coordinate-cargo"}
node research/authoring-v16/verify.mjs
mkdir -p target/artifacts
cp "$ARTIFACT_DIR/src_native.cell-apply_spore.elf.meta.json" target/artifacts/native.elf.meta.json
cp research/authoring-v16/source/src/native.cell src/native.cell
cargo run --locked --manifest-path research/mixed-bundle/Cargo.toml
cmp target/mixed-review/receipt.elf "$ARTIFACT_DIR/src_native.cell-apply_spore.elf"
node "$lab/binding.mjs"
node research/mixed-bundle/check.mjs
cmp target/mixed-review/evidence.json "$lab/sdk.json"
