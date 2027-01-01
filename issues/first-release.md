<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# The first release is out

## Problem

`.github/workflows/release.yml` came over from another project and has released nothing here. Its
scripts have tests; the workflow itself can only be tried by running it.

## To do

- [ ] A dry run passes (Actions → Release, `dry_run`).
- [ ] The owner sets the `PUSH_TOKEN` Dependabot secret (`doc/ci.md`, "The one secret"), without which
      Dependabot's pull requests wait for a person.
- [ ] The owner turns on private vulnerability reporting (Settings ▸ Advanced Security), or the link in
      `SECURITY.md` leads nowhere.
- [ ] The owner decides whether a template wants releases of its own, and runs the real one.
- [ ] Each package installed once by a person: the `.deb`, the `.rpm`, the `.dmg`, the `.exe`.
