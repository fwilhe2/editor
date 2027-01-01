---
name: audit-pins
description: Audit every pinned or held-back dependency, tool version and image, and the Dependabot configuration, so nothing stays old by inertia. Lifts a pin whose reason no longer holds when the gates pass, and reports the rest with what each waits for. Use when the user asks about pinned, outdated or stuck dependencies, or before a release.
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Audit the pins

Dependabot moves what it is allowed to. A pin is outside its reach, was right when it was made, and
nobody is told when its reason clears.

1. **Find them**:

   ```sh
   grep -rn '"=[0-9]\|version = "=' --include=Cargo.toml . | grep -v '^./target'
   grep -n 'ignore' -A6 .github/dependabot.yml deny.toml
   grep -rnE 'tool: |_VERSION: |npm install|cargo install' .github scripts ui_web/*.sh
   grep -rnE 'runs-on: .*[0-9]|os: \[' .github/workflows
   cat rust-toolchain.toml
   cargo update --workspace --dry-run --verbose 2>&1 | grep -i available
   ```

2. **For each**: the reason (the comment beside it, or `git log -S'<the line>'`; none is a finding),
   what has to happen for it to go, and whether it has (`cargo info <crate>`, `gh release list -R
   <owner>/<repo>`).
3. **Lift** what has cleared, one at a time: bump it, drop its ignore rule, run `scripts/check.sh`,
   commit the regenerated licence list with it. Needs more than a mechanical change, or changes what
   somebody sees: report it and leave the pin.
4. **Dependabot**: every manifest has an ecosystem entry; a pull request open for two weeks, or red, is
   a finding with why.

Report one table: pin, held at, newest, waits for, done.
