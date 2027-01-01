#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
#
# SPDX-License-Identifier: MIT

# Change the core one expression at a time and list the changes no test noticed (cargo-mutants). A
# report to read, never a gate: each line wants a test, or a reason why none can see it.
#
#   scripts/mutants.sh                # the lines not committed yet
#   scripts/mutants.sh HEAD~3         # the lines changed since then
#   scripts/mutants.sh all            # the whole core
#
# What follows goes to cargo mutants (`-j 4`, `--list`). Results are in target/mutants.out.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/mutants.tmp
# Each job builds in a copy of the tree: not in a /tmp that may live in memory.
export TMPDIR="${TMPDIR:-$PWD/target/mutants.tmp}"

base="${1:-HEAD}"
shift || true
what=()
if [ "$base" != all ]; then
    git diff --default-prefix "$base" -- 'core/src/*.rs' > target/mutants.diff
    if [ ! -s target/mutants.diff ]; then
        echo "mutants: the core has not changed since $base" >&2
        exit 0
    fi
    what=(--in-diff target/mutants.diff)
fi
# Only the library's own tests see these: an example is a shell, and the licence list is generated.
status=0
cargo mutants -p quill-core --exclude core/src/third_party/data.rs "${what[@]}" \
    --output target "$@" || status=$?
# 2: some were missed; 3: some timed out. Both are the report.
case "$status" in
    0 | 2 | 3) ;;
    *) exit "$status" ;;
esac
