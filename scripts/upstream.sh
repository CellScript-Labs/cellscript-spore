#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/reference.sh
cargo run --locked

# The two Lua fixtures now separate registration from interpretation.
# Only deployment choices change. Preserve all upstream assertions.
stage=$(mktemp -d "$root/target/bench.XXXXXXXX")
git -C .deps/spore archive "$(cat upstream.rev)" | tar -xf - -C "$stage"
cd "$stage"
mkdir -p build/{release,debug}
cp "$root"/.deps/spore/build/release/{spore,cluster,cluster_agent,cluster_proxy,spore_extension_lua,libckblua.so} build/release/
cp build/release/libckblua.so build/debug/
for n in spore cluster cluster_proxy cluster_agent; do
  cp "$root/target/artifacts/$n.elf" "build/debug/$n"
done
cp "$root/target/artifacts/extension.elf" build/debug/spore_extension_lua
cp "$root/target/artifacts/evaluate.elf" build/debug/evaluate
cp build/release/spore_extension_lua build/debug/runtime
cd tests
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/benches"}
replay() {
  CAPSULE_TEST_ENV="$1" cargo +1.97.1 test --locked --lib -- --test-threads=1 | tee "$root/target/$2.log"
  grep -Fq 'test result: ok. 49 passed; 0 failed; 1 ignored;' "$root/target/$2.log"
}
replay release upstream
sed -i '/let (_, lua_lib_dep)/a\    let (_, evaluator) = build_spore_contract_materials(\&mut context, "evaluate");
  s/vec!\[lua_lib_dep, spore_extension_script_dep\]/vec![lua_lib_dep, spore_extension_script_dep, evaluator]/' src/tests/mutant.rs
sed -i 's/let (lua_extension_out_point, lua_extension_script_dep) =/let (lua_extension_out_point, _) =/
  /let mutant_celldep =/i\    let (_, lua_extension_script_dep) = build_spore_contract_materials(context, "runtime");' src/utils/mod.rs
replay debug replaced
