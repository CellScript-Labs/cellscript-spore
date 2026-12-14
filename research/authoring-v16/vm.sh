#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=${SOURCE_REPO:-$(cd "$lab/../.." && pwd)}
: "${OLD_CELLC:?supply the absolute path to the v14 compiler}"
: "${CELLC:?supply the absolute path to the v16 compiler}"
stage=$(mktemp -d "${TMPDIR:-/tmp}/vm-authoring.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
git apply --unidiff-zero --whitespace=error-all "$lab/comparison.patch"
"$repo/scripts/study-deps.sh" "$repo"
mkdir -p target/artifacts
reference=${REFERENCE_DIR:-"$repo/target/reference"}
if [[ -d "$reference" ]]; then ln -s "$reference" target/reference; fi
export ARTIFACT_DIR="$stage/target/current"
node "$lab/verify.mjs"
export OLD_ARTIFACT="$stage/target/control.elf"
export NEW_ARTIFACT="$ARTIFACT_DIR/src_spore.cell-verify.elf"
"$OLD_CELLC" ./src/spore.cell --entry-action verify --target riscv64-elf --target-profile ckb -o "$OLD_ARTIFACT"
echo "6e2a5bfc3320addcd606d9cfeacf0accba9dd31d3077c89271689d087f43a6a2  $OLD_ARTIFACT" | sha256sum --check
cargo test --locked --test replay -- authoring_pair --nocapture
cmp "$lab/vm.json" target/authoring.json
