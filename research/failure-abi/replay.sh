#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
compiler=$(realpath "${1:?supply a local CellScript compiler checkout}")
test -f "$compiler/crates/cellscript-artifact-checker/Cargo.toml"
base=$(cat "$lab/baseline.rev")
git cat-file -e "$base^{commit}"
if [[ ! -f target/upstream.elf ]]; then
    ./scripts/reference.sh
fi
test "$(git -C .deps/spore rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/spore status --porcelain)"
printf 'Compiler %s, baseline %s\n' "$(git -C "$compiler" rev-parse HEAD)" "$base"
mkdir -p target
trial=$(mktemp -d "$root/target/failure-abi.XXXXXXXX")
printf 'Trial %s\n' "$trial"
git archive "$base" | tar -x -C "$trial"
cd "$trial"
git init --quiet
git apply --unidiff-zero --check "$lab/harness.patch"
git apply --unidiff-zero "$lab/harness.patch"
cp -R "$lab/source/." .
mkdir -p .deps target docs/failure-abi
ln -s "$compiler" .deps/cellscript
ln -s "$root/.deps/spore" .deps/spore
cp "$root/target/upstream.elf" target/
cp "$lab"/candidate/*.json docs/failure-abi/
cargo run --locked
cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
for report in transfers lifecycle; do
    cmp "target/$report.json" "$lab/candidate/$report.json"
done
# Leave the upstream checkout and release binaries untouched.
upstream="$trial/target/upstream-tests"
mkdir -p "$upstream/build"
git -C .deps/spore archive HEAD | tar -x -C "$upstream"
cp -R .deps/spore/build/release "$upstream/build/release"
cp -R .deps/spore/build/release "$upstream/build/debug"
cp target/artifacts/spore.elf "$upstream/build/debug/spore"
cd "$upstream/tests"
for mode in release debug; do
    CAPSULE_TEST_ENV=$mode cargo +1.97.1 test --locked --lib tests::spore:: -- --test-threads=1 | tee "$trial/target/$mode.log"
    grep -Fq 'test result: ok. 28 passed; 0 failed;' "$trial/target/$mode.log"
done
