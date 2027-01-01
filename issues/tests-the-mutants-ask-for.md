<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# The core's tests notice what the mutants change

## Problem

`scripts/mutants.sh all` changes the core one expression at a time, 605 changes. In the first twelfth,
tried on 2027-01-01, 18 of 51 went unnoticed, nearly all in `core/src/command.rs`: the palette's ranking
(`score`), and the labels, summaries and menus of the command table. 95 % of the lines are run by a test
(`scripts/coverage.sh`), so the gap is what the tests assert.

The first whole report (run 53133118402) lists 121 unnoticed changes.

## To do

- [ ] `score`: that a prefix beats a word start beats a scattered match, with the numbers that decide it.
- [ ] The command table: no label or summary is empty, and each command's menu.
- [ ] The rest of the first weekly report (`.github/workflows/reports.yml`).
- [ ] After a month: has anyone read the report? If not, it goes.
