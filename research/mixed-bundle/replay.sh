#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=research/mixed-bundle
"$lab/prepare.sh" "$@"
public_target=$(realpath -m "${CARGO_TARGET_DIR:-$PWD/target}")
export CARGO_TARGET_DIR=$(realpath -m "${BUNDLE_TARGET_DIR:-$PWD/target/mixed-cargo}")
[[ "$public_target" != "$CARGO_TARGET_DIR" ]] || { echo "Use distinct compiler build directories" >&2; exit 1; }
export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"
cargo build --locked --manifest-path "$lab/Cargo.toml" --example cellc
cargo run --locked --manifest-path "$lab/Cargo.toml"
cmp "$lab/evidence.json" target/mixed-review/evidence.json
node "$lab/check.mjs"
export CARGO_TARGET_DIR="$public_target"
unset SPORE_RECEIPTS
cargo test --locked --test replay mixed::development -- --ignored --test-threads=1 | tee target/mixed-review/replay.log
grep -Fq 'test result: ok. 2 passed;' target/mixed-review/replay.log
for file in groups cases; do
    cmp "$lab/$file.json" "target/mixed-review/$file.json"
done
echo "Both admissions reproduced the signed transfer and burn and rejected the misplaced entry."
