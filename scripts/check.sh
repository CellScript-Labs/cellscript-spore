#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/reference.sh
cargo run --locked
cargo run --locked --example cellc -- gen-builder --metadata target/artifacts/native.elf.meta.json --target typescript -o target/native-sdk
node scripts/sdk.mjs
cargo test --locked --tests -- --test-threads=1
cargo test --locked --manifest-path node/Cargo.toml
