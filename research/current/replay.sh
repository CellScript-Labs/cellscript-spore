#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
current=$root/research/current
mkdir -p target
work=$(mktemp -d "$root/target/repin.XXXXXXXX")
echo "Isolated replay in $work"
compiler=${CELLSCRIPT_REPO:-"$work/compiler.git"}
if [[ -z ${CELLSCRIPT_REPO:-} ]]; then
  git init -q --bare "$compiler"
  git -C "$compiler" fetch --no-tags --depth=1 https://github.com/CellScript-Labs/CellScript.git "$(cat "$current/compiler.rev")"
fi
compiler=$(realpath "$compiler")
baseline=$(cat "$current/translation.rev")
git cat-file -e "$baseline^{commit}" || { echo 'Use a full Git clone.' >&2; exit 1; }
mkdir "$work/project"
git archive "$baseline" | tar -xf - -C "$work/project"
cd "$work/project"
ln -s "$root/.deps" .deps
mkdir -p "$root/.deps"
lab=research/mixed-bundle
unset CARGO_TARGET_DIR
if [[ -z ${CKB_SDK_REPO:-} ]]; then
  git init -q --bare "$work/sdk.git"
  git -C "$work/sdk.git" fetch --no-tags --depth=1 https://github.com/nervosnetwork/ckb-sdk-rust.git "$(cat "$lab/sdk.rev")"
  CKB_SDK_REPO="$work/sdk.git"
fi
mkdir -p target/artifacts
./scripts/prepare.sh --node
./scripts/reference.sh
host=$PWD/target/current-host
export SDK_CLI="$host/debug/examples/cellc"
cp "$current/compiler.rev" "$lab/"
"$lab/prepare.sh" "$compiler" "$CKB_SDK_REPO"
cargo run --locked
cp "$current/mixed.json" "$lab/"
# Bind the compiled entry to the new signed deployment in this temporary checkout.
sed -i 's/0x2aa1c12d2510e82f6f0c49758fc9805ec0ee1a213c9b8c8d63cda7d7b18445ec/0x7fbfd5a2981f026684a17d8fb0a13fc2dae848f4502ed8b59c33cbe2a0a19178/' "$lab/src/main.rs"
CARGO_TARGET_DIR="$host" cargo build --locked --manifest-path "$lab/Cargo.toml" --bins --examples
"$host/debug/spore-mixed-bundle"
cmp "$current/evidence.json" target/mixed-review/evidence.json
node "$lab/check.mjs"
unset SPORE_RECEIPTS
cargo test --locked --test replay mixed::development -- --ignored --test-threads=1 | tee target/receipt.log
grep -Fq 'test result: ok. 2 passed;' target/receipt.log
for file in groups cases; do
  cmp "$current/$file.json" "target/mixed-review/$file.json"
done
node "$current/compare.mjs" target/mixed-review
