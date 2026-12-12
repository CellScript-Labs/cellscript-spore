#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/reference.sh
cargo run --locked
cd .deps/spore/tests
unset CARGO_TARGET_DIR
# Use the original loader and test tree. Only the debug Spore program changes.
mkdir -p ../build/debug
cp ../build/release/{cluster,cluster_proxy,cluster_agent,spore_extension_lua} ../build/debug/
cp "$root/target/artifacts/spore.elf" ../build/debug/spore
CAPSULE_TEST_ENV=release cargo +1.97.1 test --locked --lib -- --test-threads=1 | tee "$root/target/upstream.log"
grep -Fq "test result: ok. 49 passed; 0 failed; 1 ignored;" "$root/target/upstream.log"
CAPSULE_TEST_ENV=debug cargo +1.97.1 test --locked --lib tests::spore:: -- --test-threads=1 | tee "$root/target/replaced.log"
grep -Fq "test result: ok. 28 passed; 0 failed; 0 ignored;" "$root/target/replaced.log"
