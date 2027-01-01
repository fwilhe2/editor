<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# The window shells read their command line with one parser

## Problem

`ui_gtk/src/args.rs`, `ui_win32/src/args.rs` and `ui_mac/src/args.rs` hold the same parser three
times (`.claude/skills/audit-code/scripts/shared_lines.py` lists it first): the document, `--render-to`,
`--size`, `--dark`, `--version`. An option added to one is missing from the others, against rule 2 of
`doc/simplicity.md`.

## Proposal

One `RenderArgs` parser in the core, with the picture's extension and the defaults as its arguments. The
Mac's `--info-plist` stays the Mac's. **To decide:** whether a command line is the core's business, or
wants a small crate beside it that the three shells share.

## To do

- [ ] The decision.
- [ ] The parser with its tests, the three copies deleted in the same commit.
