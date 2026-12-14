#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Preserve the source, signed deployment and harness of the published Recipe study.
set -euo pipefail
cd "$(dirname "$0")/../.."
repo=$PWD
compiler=$(realpath "${1:?provide the compiler checkout}")
sdk=$(realpath "${2:?provide the SDK checkout}")
mkdir -p target
work=$(mktemp -d "$repo/target/recipe.XXXXXXXX")
git archive "$(cat research/mixed-bundle/translation.rev)" | tar -x -C "$work"
cd "$work"
"$repo/scripts/study-deps.sh" "$repo"
./scripts/reference.sh
./research/mixed-bundle/replay.sh "$compiler" "$sdk"
