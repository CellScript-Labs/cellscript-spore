#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
: "${CELLC:?use the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
stage=$(mktemp -d "${TMPDIR:-/tmp}/spore-selectors.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
cd "$stage"
mkdir selector control arithmetic mixed

# Keep the historical examples intact. Only the action spelling has changed.
awk '
  /^```cell$/ { ++n; code=1; next }
  /^```$/ { code=0 }
  code {
    sub(/^public action/, "pub action")
    print > (n == 1 ? "selector/probe.cell" : "control/probe.cell")
  }
  END { if (n != 2) exit 1 }
' "$repo/docs/ISSUE_SOURCE_EVIDENCE.md"

compile() {
    "$CELLC" "$1/probe.cell" --entry-action verify --target riscv64-elf \
        --target-profile ckb --artifact-assurance independent -o "$1/probe.elf"
}
for variant in selector control; do
    compile "$variant"
    "$CELLC" verify-artifact "$variant/probe.elf" --verify-sources --artifact-assurance independent
done
sha256sum -c "$lab/programs.sha256"
test "$(wc -c <selector/probe.elf)" -eq 1760
test "$(wc -c <control/probe.elf)" -eq 1872

sed 's/cell_data_u8(loc, 0)/cell_data_u8(loc + 1, 0)/' selector/probe.cell >arithmetic/probe.cell
sed 's/source::group_output(0)/42/' selector/probe.cell >mixed/probe.cell
reject() {
    if compile "$1" >"$1/diagnostic" 2>&1; then
        echo "Unexpected success for $1" >&2
        exit 1
    fi
    test ! -e "$1/probe.elf"
    grep -F 'error[E1016]' "$1/diagnostic"
    grep -F "probe.cell:$2" "$1/diagnostic"
    grep -Fq 'source::group_input(index)' "$1/diagnostic"
}
reject arithmetic 4:30
reject mixed 3:18

# Use the recorded expectations in a disposable tree. Preserve the v16 baseline.
mkdir -p research/authoring-v16
cp -R "$repo/research/authoring-v16/"{source,verify.mjs} research/authoring-v16/
cp "$repo/research/source-coordinate/entries.json" research/authoring-v16/
ARTIFACT_DIR="$stage/entries" node research/authoring-v16/verify.mjs
