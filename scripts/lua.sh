#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
mkdir -p target/artifacts
stage=$(mktemp -d "$root/target/lua.XXXXXXXX")
git -C .deps/spore archive "$(cat upstream.rev)" | tar -xf - -C "$stage"
cd "$stage"
# Keep the pinned dynamic loader and Lua error conversion. All registration
# checks now belong to the parent. The only created Cell is group output 0.
file=contracts/spore_extension_lua/src/entry.rs
sed -i '/^fn process_creation/,$d' "$file"
sed -i -e 's/load_cell_data(index, Output)/load_cell_data(index, GroupOutput)/' \
  -e '/^use spore_utils::/d' -e '/^use .*::packed::Script;/d' \
  -e 's/{CellDep, GroupInput, GroupOutput, Output}/GroupOutput/' \
  -e 's/{load_cell_data, load_cell_type, QueryIter}/load_cell_data/' \
  -e 's/{format, vec, vec::Vec}/{vec, vec::Vec}/' -e '/^const SPORE_EXT_/d' "$file"
# Keep the dynamic loader storage in the caller and the instance memory
# in the execution scope until the last Lua function has returned.
sed -i -e 's/pub fn new()/pub fn new(context: \&mut CKBDLContext<[u8; 270 * 1024]>)/' \
  -e '/let mut context = unsafe/d' \
  -e 's/fn create_lua_instance(\&self)/fn create_lua_instance(\&self, lua_mem: \&mut [u8])/' \
  -e '/let mut lua_mem = vec!/d' \
  -e 's/let instance = self.create_lua_instance()?/let mut lua_mem = vec![0u8; 500 * 1024];\n        let instance = self.create_lua_instance(\&mut lua_mem)?/' "$file"
cat >>"$file" <<'RS'
pub fn main(_argv: &[Arg]) -> Result<(), WrappedError> {
    let mut context = unsafe { CKBDLContext::<[u8; 270 * 1024]>::new() };
    CKBLuaLib::new(&mut context)?.evaluate_lua_script(0, Some("local spore_ext_mode = 0\n".to_owned()))
}
RS
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export TARGET_CC="$root/scripts/riscv-clang" TARGET_AR=llvm-ar
export CARGO_TARGET_DIR="$root/target/lua-build"
cargo +1.74.0 build --locked --release --target riscv64imac-unknown-none-elf -p spore_extension_lua
cp "$CARGO_TARGET_DIR/riscv64imac-unknown-none-elf/release/spore_extension_lua" "$root/target/artifacts/evaluate.elf"
