#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
#
# SPDX-License-Identifier: MIT

# Which lines of the core its own tests run, and which the CLI's add (cargo-llvm-cov). A report to
# read, never a gate: a number to reach gets reached, with tests that assert nothing.
#
#   scripts/coverage.sh            # a table, the files with the most unreached lines first
#   scripts/coverage.sh --html     # and target/coverage/html/index.html, line by line
#
# Needs cargo-llvm-cov and `rustup component add llvm-tools-preview`.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/coverage

cargo llvm-cov --no-report --locked -p quill-core -p quill-cli > target/coverage/tests.log 2>&1 || {
    tail -n 40 target/coverage/tests.log >&2
    exit 1
}
[ "${1:-}" != --html ] || cargo llvm-cov report --html --output-dir target/coverage
cargo llvm-cov report --json --summary-only | python3 -c '
import json, pathlib, sys

files = []
for file in json.load(sys.stdin)["data"][0]["files"]:
    path = pathlib.Path(file["filename"]).relative_to(pathlib.Path.cwd())
    lines = file["summary"]["lines"]
    files.append((lines["count"] - lines["covered"], lines["count"], path))
missed, count = sum(f[0] for f in files), sum(f[1] for f in files)
print(f"**{100 * (count - missed) / count:.1f} %** of {count} lines are run by a test.\n")
print("| File | Not run | Lines |\n|---|---:|---:|")
for missed, count, path in sorted(files, reverse=True):
    if missed:
        print(f"| `{path}` | {missed} | {count} |")
'
